mod replacement;

use replacement::replace_cli;
use std::env;
use std::fs;
use std::io::ErrorKind;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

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
const METADATA: &[&str] = &["metadata", "--locked", "--no-deps", "--format-version=1"];
const BUILD: &[&str] = &[
    "build",
    "--locked",
    "--release",
    "--bin",
    PROGRAM,
    "--message-format=json-render-diagnostics",
];

pub fn run(args: UpdateArgs) -> Result<()> {
    let source = SourceRepository::open(args.source.as_deref())?;
    let root = installation_root(args.root.as_deref())?;
    let locked = locking::lock(root)?;
    args.refresh(source, &locked)
}

impl UpdateArgs {
    fn refresh(self, source: SourceRepository, root: &LockedRoot) -> Result<()> {
        writeln!(io::stdout().lock(), "Kaynak: {}", source.path().display())?;
        let source = self.pull_if_requested(source)?;
        validate_package(source.path())?;
        publish(&source, root, self.plan(&source)?)
    }

    fn pull_if_requested(&self, source: SourceRepository) -> Result<SourceRepository> {
        if !self.pull {
            return Ok(source);
        }
        pull(source.path())
    }

    fn plan(&self, source: &SourceRepository) -> Result<install::Plan> {
        if self.skills_dirs.is_empty() {
            return discover(source);
        }
        install::plan(source, &self.skills_dirs, install::Mode::Update)
    }
}

fn pull(source: &Path) -> Result<SourceRepository> {
    let mut git = Command::new("git");
    checked(git.current_dir(source).args(["pull", "--ff-only"]))?;
    SourceRepository::open(Some(source))
}

struct Binary<'a> {
    source: &'a Path,
    root: &'a LockedRoot,
}

#[derive(Clone, Copy)]
enum Status {
    Current,
    Updated,
}

fn publish(source: &SourceRepository, root: &LockedRoot, plan: install::Plan) -> Result<()> {
    let cli = Binary { source: source.path(), root };
    let built = build(cli.source)?;
    cli.commit(plan, &built)
}

impl Binary<'_> {
    fn replace(&self, path: &Path) -> Result<()> {
        replace_cli(path, || install_binary(self.source, self.root.path()))
    }

    fn installed(&self) -> PathBuf {
        let filename = format!("{PROGRAM}{}", env::consts::EXE_SUFFIX);
        self.root.path().join("bin").join(filename)
    }

    fn commit(&self, plan: install::Plan, built: &Path) -> Result<()> {
        let target = self.installed();
        let status = Status::compare(built, &target)?;
        plan.apply_update(self.root, || self.apply(status, &target))?;
        status.report(&target)
    }

    fn apply(&self, status: Status, path: &Path) -> Result<()> {
        match status {
            Status::Current => Ok(()),
            Status::Updated => self.replace(path),
        }
    }
}

impl Status {
    fn compare(built: &Path, installed: &Path) -> Result<Self> {
        match same_contents(built, installed)? {
            true => Ok(Self::Current),
            false => Ok(Self::Updated),
        }
    }

    fn report(&self, path: &Path) -> Result<()> {
        let mut out = io::stdout().lock();
        writeln!(out, "CLI {}: {}", self.label(), path.display())?;
        Ok(writeln!(out, "Güncelleme tamamlandı.")?)
    }

    fn label(&self) -> &'static str {
        match self {
            Self::Current => "güncel",
            Self::Updated => "güncellendi",
        }
    }
}

fn install_binary(source: &Path, root: &Path) -> Result<()> {
    let mut command = cargo(source);
    command.args(["install", "--locked", "--path"]).arg(source);
    command.arg("--root").arg(root);
    checked(command.args(["--bin", PROGRAM, "--force"]))
}

fn installation_root(explicit: Option<&Path>) -> Result<PathBuf> {
    let configured = explicit.map(Path::to_owned).or_else(install_root_env);
    let root = configured.map_or_else(default_cargo_root, Ok)?;
    fs::create_dir_all(&root)?;
    Ok(fs::canonicalize(root)?)
}

fn install_root_env() -> Option<PathBuf> {
    env_path("CARGO_INSTALL_ROOT")
}

fn env_path(key: &str) -> Option<PathBuf> {
    env::var_os(key).map(PathBuf::from)
}

fn default_cargo_root() -> Result<PathBuf> {
    let exe = fs::canonicalize(env::current_exe()?)?;
    let root = executable_root(&exe).or_else(|| env_path("CARGO_HOME"));
    root.map_or_else(|| Ok(install::user_home()?.join(".cargo")), Ok)
}

fn executable_root(exe: &Path) -> Option<PathBuf> {
    let bin = exe.parent().filter(|p| p.ends_with("bin"))?;
    let root = bin.parent()?;
    let tracked = root.join(".crates2.json").is_file() || root.join(".crates.toml").is_file();
    tracked.then(|| root.to_owned())
}

fn discover(source: &SourceRepository) -> Result<install::Plan> {
    let mut roots = global_roots()?;
    roots.extend(project_roots(&env::current_dir()?));
    roots.extend(project_roots(source.path()));
    install::plan(source, &roots, install::Mode::Discover)
}

fn global_roots() -> Result<Vec<PathBuf>> {
    let home = install::user_home()?;
    let codex = env_path("CODEX_HOME").unwrap_or_else(|| home.join(".codex"));
    let claude = env_path("CLAUDE_CONFIG_DIR").unwrap_or_else(|| home.join(".claude"));
    Ok(skill_dirs([home.join(".agents"), codex, claude]))
}

fn skill_dirs(paths: [PathBuf; 3]) -> Vec<PathBuf> {
    paths.map(|dir| dir.join("skills")).into()
}

fn project_roots(project: &Path) -> [PathBuf; 3] {
    [".agents/skills", ".codex/skills", ".claude/skills"].map(|name| project.join(name))
}

fn cargo(source: &Path) -> Command {
    let mut command = Command::new("cargo");
    command.current_dir(source);
    command
}

fn checked(command: &mut Command) -> Result<()> {
    let status = command.status()?;
    let program = command.get_program().to_string_lossy();
    ensure_success(status, format!("{program} başarısız: {status}"))
}

fn ensure_success(status: std::process::ExitStatus, message: String) -> Result<()> {
    if !status.success() {
        return Err(message.into());
    }
    Ok(())
}

fn capture(source: &Path, args: &[&str], error: &str) -> Result<Vec<u8>> {
    let mut cmd = cargo(source);
    let output = cmd.args(args).stderr(Stdio::inherit()).output()?;
    ensure_success(output.status, error.to_owned())?;
    Ok(output.stdout)
}

fn validate_package(source: &Path) -> Result<()> {
    let data = capture(source, METADATA, "Kaynak paket bilgisi okunamadı.")?;
    let metadata: Metadata = serde_json::from_slice(&data)?;
    metadata.validate(&source.join("Cargo.toml"))
}

#[derive(serde::Deserialize)]
struct Metadata {
    packages: Vec<Package>,
}

#[derive(serde::Deserialize)]
struct Package {
    name: String,
    manifest_path: PathBuf,
}

impl Metadata {
    fn validate(&self, path: &Path) -> Result<()> {
        if self.packages.iter().any(|p| p.matches(path)) {
            return Ok(());
        }
        Err("Kaynak repo clean-skillcraft paketini içermiyor.".into())
    }
}

impl Package {
    fn matches(&self, path: &Path) -> bool {
        self.name == PROGRAM && self.manifest_path == path
    }
}

fn build(source: &Path) -> Result<PathBuf> {
    let message = "CLI derlenemedi; kurulu dosyalar değiştirilmedi.";
    let output = capture(source, BUILD, message)?;
    executable(&output)
}

fn executable(output: &[u8]) -> Result<PathBuf> {
    let lines = output.split(|&byte| byte == b'\n');
    let binary = lines.filter_map(artifact).find_map(program_path);
    binary.ok_or_else(|| "Cargo derlenen CLI yolunu bildirmedi.".into())
}

fn artifact(line: &[u8]) -> Option<serde_json::Value> {
    let data: serde_json::Value = serde_json::from_slice(line).ok()?;
    (data["reason"] == "compiler-artifact").then_some(data)
}

fn program_path(message: serde_json::Value) -> Option<PathBuf> {
    let target = &message["target"];
    let executable = message["executable"].as_str()?;
    let binary = target["kind"][0] == "bin" && target["name"] == PROGRAM;
    binary.then(|| executable.into())
}

fn same_contents(source: &Path, target: &Path) -> Result<bool> {
    match fs::read(target) {
        Ok(bytes) => Ok(fs::read(source)? == bytes),
        Err(error) => missing_file(error),
    }
}

fn missing_file(error: io::Error) -> Result<bool> {
    if error.kind() != ErrorKind::NotFound {
        return Err(error.into());
    }
    Ok(false)
}

#[cfg(test)]
mod tests;
