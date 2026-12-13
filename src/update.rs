mod cargo;
mod replacement;

use replacement::Target;
use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

use clap::Args as ClapArgs;

use crate::{
    Result, install,
    locking::{self, LockedRoot},
    source::SourceRepository,
};

#[derive(ClapArgs)]
pub struct UpdateArgs {
    /// clean-skillcraft source checkout.
    #[arg(long, value_name = "DIR")]
    source: Option<PathBuf>,
    /// Pull the source repository with git pull --ff-only before updating.
    #[arg(long)]
    pull: bool,
    /// Cargo installation root (defaults to the running CLI's Cargo root).
    #[arg(long, value_name = "DIR")]
    root: Option<PathBuf>,
    /// Target skill directories (replaces default global and project-local roots).
    #[arg(long = "skills-dir", value_name = "DIR")]
    skills_dirs: Vec<PathBuf>,
}

const PROGRAM: &str = env!("CARGO_PKG_NAME");
pub fn run(args: UpdateArgs) -> Result<()> {
    let source = SourceRepository::preflight(args.source.as_deref())?;
    let targets = args.targets()?;
    let locked = locking::lock(installation_root(args.root.as_deref())?)?;
    update_cli(&args.refresh_source(source)?, &locked, targets)
}

impl UpdateArgs {
    fn targets(&self) -> Result<SkillTargets<'_>> {
        if self.skills_dirs.is_empty() {
            return global_roots().map(SkillTargets::Discover);
        }
        Ok(SkillTargets::Explicit(&self.skills_dirs))
    }

    fn refresh_source(&self, source: SourceRepository) -> Result<SourceRepository> {
        writeln!(io::stdout().lock(), "Kaynak: {}", source.path().display())?;
        let source = self.pull_if_requested(source)?;
        cargo::validate_package(source.path())?;
        Ok(source)
    }

    fn pull_if_requested(&self, source: SourceRepository) -> Result<SourceRepository> {
        if !self.pull {
            return Ok(source);
        }
        pull(source.path())
    }
}

enum SkillTargets<'a> {
    Explicit(&'a [PathBuf]),
    Discover(Vec<PathBuf>),
}

fn update_cli(
    source: &SourceRepository,
    root: &LockedRoot,
    targets: SkillTargets<'_>,
) -> Result<()> {
    let catalog = install::Catalog::load(source)?;
    let plan = targets.plan(&catalog)?;
    let built = build_verified(source, &catalog)?;
    publish(Binary { source: source.path(), root }, plan, built)
}

impl SkillTargets<'_> {
    fn plan(self, catalog: &install::Catalog) -> Result<install::Plan> {
        match self {
            Self::Explicit(roots) => catalog.plan(roots, install::Mode::Install),
            Self::Discover(roots) => discover(catalog, roots),
        }
    }
}

fn pull(source: &Path) -> Result<SourceRepository> {
    let mut git = Command::new("git");
    checked(git.current_dir(source).args(["pull", "--ff-only"]))?;
    SourceRepository::preflight(Some(source))
}

struct Binary<'a> {
    source: &'a Path,
    root: &'a LockedRoot,
}

enum Status {
    Current(Vec<u8>),
    Updated(Vec<u8>),
}

fn build_verified(source: &SourceRepository, catalog: &install::Catalog) -> Result<Vec<u8>> {
    let built = cargo::build(source.path())?;
    let check = |path: &Path| check_generated(path, source.path());
    let verified = verify_build(&built, check)?;
    catalog.verify_snapshot(source).map(|()| verified)
}

fn verify_build(built: &Path, check: impl FnOnce(&Path) -> Result<()>) -> Result<Vec<u8>> {
    let expected = read_build(built)?;
    check_snapshot(built, &expected, check)?;
    crate::ownership::unchanged(built, &read_build(built)?, &expected)?;
    Ok(expected)
}

fn check_snapshot(
    built: &Path,
    expected: &[u8],
    check: impl FnOnce(&Path) -> Result<()>,
) -> Result<()> {
    let directory = tempfile::tempdir_in(built.parent().ok_or("Derleme dizini eksik")?)?;
    let snapshot = snapshot_path(directory.path(), built)?;
    write_snapshot(&snapshot, expected, fs::metadata(built)?.permissions())?;
    check(&snapshot)
}

fn snapshot_path(directory: &Path, built: &Path) -> Result<PathBuf> {
    let name = built.file_name().ok_or("CLI dosya adı eksik")?;
    Ok(directory.join(name))
}

fn write_snapshot(path: &Path, bytes: &[u8], permissions: fs::Permissions) -> Result<()> {
    let mut snapshot = fs::File::create_new(path)?;
    snapshot.write_all(bytes)?;
    Ok(snapshot.set_permissions(permissions)?)
}

#[derive(Debug, thiserror::Error)]
#[error("{} generate denetimi için okunamadı: {source}", path.display())]
struct BuildReadError {
    path: PathBuf,
    source: io::Error,
}

fn read_build(built: &Path) -> Result<Vec<u8>> {
    let failed = |source| BuildReadError { path: built.to_owned(), source };
    Ok(fs::read(built).map_err(failed)?)
}

fn generation_command(built: &Path) -> Result<Command> {
    let program = built.to_owned();
    let action = "generate".to_owned();
    let failed = |source| LaunchError { program, action, source };
    Ok(Command::new(built.canonicalize().map_err(failed)?))
}

fn check_generated(built: &Path, source: &Path) -> Result<()> {
    let mut command = generation_command(built)?;
    command.args(["generate", "--check", "--source"]);
    command.arg(source).stdout(std::process::Stdio::null());
    checked(command.current_dir(source))
}

fn publish(cli: Binary<'_>, plan: install::Plan, verified: Vec<u8>) -> Result<()> {
    let (applied, status) = cli.commit(plan, verified)?;
    status.report(&cli.installed(), applied)
}

impl Binary<'_> {
    fn replace(&self, path: &Path, expected: &[u8]) -> Result<()> {
        let target = Target { root: self.root, path };
        target.replace(expected, || cargo::install(self.source, self.root.path()))
    }

    fn installed(&self) -> PathBuf {
        let filename = format!("{PROGRAM}{}", env::consts::EXE_SUFFIX);
        self.root.path().join("bin").join(filename)
    }

    fn commit(&self, plan: install::Plan, verified: Vec<u8>) -> Result<(install::Applied, Status)> {
        let target = self.installed();
        let status = Status::classify(&target, verified)?;
        let applied = plan.apply_update(self.root, || self.apply(&status, &target))?;
        Ok((applied, status))
    }

    fn apply(&self, status: &Status, path: &Path) -> Result<()> {
        self.root.verify()?;
        status.apply_to(self, path)
    }
}

fn verify_current(path: &Path, expected: &[u8]) -> Result<()> {
    if !replacement::is_current(path, expected)? {
        return Err(crate::ownership::Conflict::Changed(path.to_owned()).into());
    }
    Ok(())
}

impl Status {
    fn apply_to(&self, cli: &Binary<'_>, path: &Path) -> Result<()> {
        match self {
            Self::Current(bytes) => verify_current(path, bytes),
            Self::Updated(bytes) => cli.replace(path, bytes),
        }
    }

    fn classify(path: &Path, expected: Vec<u8>) -> Result<Self> {
        if replacement::is_current(path, &expected)? {
            return Ok(Self::Current(expected));
        }
        Ok(Self::Updated(expected))
    }

    fn report(&self, path: &Path, applied: install::Applied) -> Result<()> {
        let mut out = io::stdout().lock();
        applied.report(&mut out)?;
        writeln!(out, "CLI {}: {}", self.label(), path.display())?;
        Ok(writeln!(out, "Güncelleme tamamlandı.")?)
    }

    fn label(&self) -> &'static str {
        match self {
            Self::Current(_) => "güncel",
            Self::Updated(_) => "güncellendi",
        }
    }
}

fn installation_root(explicit: Option<&Path>) -> Result<PathBuf> {
    let configured = || cargo_override("CARGO_INSTALL_ROOT", default_cargo_root);
    let root = explicit.map(Path::to_owned).map_or_else(configured, Ok)?;
    fs::create_dir_all(&root)?;
    Ok(fs::canonicalize(root)?)
}

fn cargo_override(key: &str, fallback: impl FnOnce() -> Result<PathBuf>) -> Result<PathBuf> {
    let validate = |path| nonempty_path(key, path);
    env_path(key).map_or_else(fallback, validate)
}

fn nonempty_path(key: &str, path: PathBuf) -> Result<PathBuf> {
    if path.as_os_str().is_empty() {
        return Err(format!("{key} boş olamaz").into());
    }
    Ok(path)
}

fn env_path(key: &str) -> Option<PathBuf> {
    env::var_os(key).map(PathBuf::from)
}

fn default_cargo_root() -> Result<PathBuf> {
    let exe = fs::canonicalize(env::current_exe()?)?;
    let home = || Ok(install::user_home()?.join(".cargo"));
    let fallback = || cargo_override("CARGO_HOME", home);
    executable_root(&exe).map_or_else(fallback, Ok)
}

fn executable_root(exe: &Path) -> Option<PathBuf> {
    let bin = exe.parent().filter(|p| p.ends_with("bin"))?;
    let root = bin.parent()?;
    let tracked = root.join(".crates2.json").is_file() || root.join(".crates.toml").is_file();
    tracked.then(|| root.to_owned())
}

fn discover(catalog: &install::Catalog, mut roots: Vec<PathBuf>) -> Result<install::Plan> {
    roots.extend(project_roots(&env::current_dir()?));
    roots.extend(project_roots(catalog.source()));
    catalog.plan(&roots, install::Mode::Discover)
}

fn global_roots() -> Result<Vec<PathBuf>> {
    let home = install::user_home()?;
    discovery_roots(&home, env_path)
}

fn discovery_roots(home: &Path, lookup: impl Fn(&str) -> Option<PathBuf>) -> Result<Vec<PathBuf>> {
    let agent = |key, fallback| agent_home(key, lookup(key), home.join(fallback));
    let codex = agent("CODEX_HOME", ".codex")?;
    let claude = agent("CLAUDE_CONFIG_DIR", ".claude")?;
    Ok(skill_dirs([home.join(".agents"), codex, claude]))
}

fn agent_home(key: &str, configured: Option<PathBuf>, fallback: PathBuf) -> Result<PathBuf> {
    match configured {
        Some(path) => install::absolute_home(key, path),
        None => Ok(fallback),
    }
}

fn skill_dirs(paths: [PathBuf; 3]) -> Vec<PathBuf> {
    paths.map(|dir| dir.join("skills")).into()
}

fn project_roots(project: &Path) -> [PathBuf; 3] {
    [".agents/skills", ".codex/skills", ".claude/skills"].map(|name| project.join(name))
}

#[derive(Debug, thiserror::Error)]
#[error("{} {action} başlatılamadı: {source}", program.display())]
struct LaunchError {
    program: PathBuf,
    action: String,
    source: io::Error,
}

impl LaunchError {
    fn from_command(command: &Command, source: io::Error) -> Self {
        let program = PathBuf::from(command.get_program());
        let action = command.get_args().next().unwrap_or_default();
        let action = action.to_string_lossy().into_owned();
        Self { program, action, source }
    }
}

fn launch<T>(command: &mut Command, start: fn(&mut Command) -> io::Result<T>) -> Result<T> {
    let result = start(command);
    Ok(result.map_err(|source| LaunchError::from_command(command, source))?)
}

fn checked(command: &mut Command) -> Result<()> {
    let status = launch(command, Command::status)?;
    let program = command.get_program().to_string_lossy();
    ensure_success(status, format!("{program} başarısız: {status}"))
}

fn ensure_success(status: std::process::ExitStatus, message: String) -> Result<()> {
    if !status.success() {
        return Err(message.into());
    }
    Ok(())
}

#[cfg(test)]
mod tests;
