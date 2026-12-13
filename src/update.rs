use std::env;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use clap::Args as ClapArgs;

use crate::{Result, generate, install};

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

struct Lock(PathBuf);

impl Lock {
    fn acquire(path: &Path) -> Result<Self> {
        let mut lock = path.as_os_str().to_os_string();
        lock.push(".lock");
        let lock = PathBuf::from(lock);
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            match fs::create_dir(&lock) {
                Ok(()) => return Ok(Self(lock)),
                Err(error)
                    if error.kind() == ErrorKind::AlreadyExists && Instant::now() < deadline =>
                {
                    std::thread::sleep(Duration::from_millis(50));
                }
                Err(error) => {
                    return Err(format!(
                        "Güncelleme kilidi alınamadı ({}): {error}",
                        lock.display()
                    )
                    .into());
                }
            }
        }
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = fs::remove_dir(&self.0);
    }
}

pub fn run(args: UpdateArgs) -> Result<()> {
    let source = install::source_directory(args.source.as_deref())?;
    let root = installation_root(args.root.as_deref())?;
    fs::create_dir_all(&root)?;
    let root = fs::canonicalize(root)?;
    let _lock = Lock::acquire(&root.join(".clean-skillcraft-update"))?;
    println!("Kaynak: {}", source.display());
    if args.pull {
        checked(
            Command::new("git")
                .current_dir(&source)
                .args(["pull", "--ff-only"]),
        )?;
    }
    validate_package(&source)?;
    generate::check_all(&source)?;

    let (roots, only_existing) = if args.skills_dirs.is_empty() {
        (default_skill_roots(&source)?, true)
    } else {
        (args.skills_dirs, false)
    };
    let plan = install::plan(&source, &roots, only_existing, false)?;
    let built = build(&source)?;
    // Compilation can take time; re-check destinations before replacing the CLI or skills.
    plan.check()?;

    let installed = root
        .join("bin")
        .join(format!("clean-skillcraft{}", env::consts::EXE_SUFFIX));
    if same_contents(&built, &installed)? {
        println!("CLI güncel: {}", installed.display());
    } else {
        checked(
            cargo(&source)
                .args(["install", "--locked", "--path"])
                .arg(&source)
                .arg("--root")
                .arg(&root)
                .args(["--bin", "clean-skillcraft", "--force"]),
        )?;
        println!("CLI güncellendi: {}", installed.display());
    }
    plan.apply(true)?;
    println!("Güncelleme tamamlandı.");
    Ok(())
}

fn installation_root(explicit: Option<&Path>) -> Result<PathBuf> {
    if let Some(path) = explicit {
        return Ok(path.to_path_buf());
    }
    if let Some(path) = env::var_os("CARGO_INSTALL_ROOT") {
        return Ok(path.into());
    }
    let executable = fs::canonicalize(env::current_exe()?)?;
    if let Some(bin) = executable.parent()
        && bin.file_name().is_some_and(|name| name == "bin")
        && let Some(root) = bin.parent()
        && (root.join(".crates2.json").is_file() || root.join(".crates.toml").is_file())
    {
        return Ok(root.to_path_buf());
    }
    match env::var_os("CARGO_HOME") {
        Some(path) => Ok(path.into()),
        None => Ok(install::user_home()?.join(".cargo")),
    }
}

fn default_skill_roots(source: &Path) -> Result<Vec<PathBuf>> {
    let home = install::user_home()?;
    let mut roots = vec![
        home.join(".agents/skills"),
        env::var_os("CODEX_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".codex"))
            .join("skills"),
        env::var_os("CLAUDE_CONFIG_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".claude"))
            .join("skills"),
    ];
    for project in [env::current_dir()?.as_path(), source] {
        for directory in [".agents/skills", ".codex/skills", ".claude/skills"] {
            roots.push(project.join(directory));
        }
    }
    Ok(roots)
}

fn cargo(source: &Path) -> Command {
    let mut command = Command::new("cargo");
    command.current_dir(source);
    command
}

fn checked(command: &mut Command) -> Result<()> {
    let status = command.status()?;
    if !status.success() {
        return Err(format!(
            "{} başarısız: {status}",
            command.get_program().to_string_lossy()
        )
        .into());
    }
    Ok(())
}

fn validate_package(source: &Path) -> Result<()> {
    let output = cargo(source)
        .args(["metadata", "--locked", "--no-deps", "--format-version=1"])
        .stderr(Stdio::inherit())
        .output()?;
    if !output.status.success() {
        return Err("Kaynak paket bilgisi okunamadı.".into());
    }
    let metadata: serde_json::Value = serde_json::from_slice(&output.stdout)?;
    let expected = source.join("Cargo.toml");
    if !metadata["packages"].as_array().is_some_and(|packages| {
        packages.iter().any(|package| {
            package["name"] == "clean-skillcraft"
                && package["manifest_path"]
                    .as_str()
                    .is_some_and(|path| Path::new(path) == expected)
        })
    }) {
        return Err("Kaynak repo clean-skillcraft paketini içermiyor.".into());
    }
    Ok(())
}

fn build(source: &Path) -> Result<PathBuf> {
    let output = cargo(source)
        .args([
            "build",
            "--locked",
            "--release",
            "--bin",
            "clean-skillcraft",
            "--message-format=json-render-diagnostics",
        ])
        .stderr(Stdio::inherit())
        .output()?;
    if !output.status.success() {
        return Err("CLI derlenemedi; kurulu dosyalar değiştirilmedi.".into());
    }
    for line in output.stdout.split(|&byte| byte == b'\n') {
        if let Ok(message) = serde_json::from_slice::<serde_json::Value>(line)
            && message["reason"] == "compiler-artifact"
            && message["target"]["name"] == "clean-skillcraft"
            && let Some(path) = message["executable"].as_str()
        {
            return Ok(PathBuf::from(path));
        }
    }
    Err("Cargo derlenen CLI yolunu bildirmedi.".into())
}

fn same_contents(source: &Path, target: &Path) -> Result<bool> {
    match fs::read(target) {
        Ok(target) => Ok(fs::read(source)? == target),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.into()),
    }
}

#[cfg(test)]
mod tests;
