use super::{PROGRAM, checked, ensure_success, launch};
use crate::Result;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const METADATA: &[&str] = &["metadata", "--locked", "--no-deps", "--format-version=1"];
const BUILD: &[&str] = &[
    "build",
    "--locked",
    "--release",
    "--bin",
    PROGRAM,
    "--message-format=json-render-diagnostics",
];

pub(super) fn install(source: &Path, root: &Path) -> Result<()> {
    let mut command = cargo(source);
    command.args(["install", "--locked", "--path"]).arg(source);
    command.arg("--root").arg(root);
    checked(command.args(["--bin", PROGRAM, "--force"]))
}

fn cargo(source: &Path) -> Command {
    let mut command = Command::new("cargo");
    command.current_dir(source);
    command
}

fn capture(source: &Path, args: &[&str], error: &str) -> Result<Vec<u8>> {
    let mut cmd = cargo(source);
    let output = launch(cmd.args(args).stderr(Stdio::inherit()), Command::output)?;
    ensure_success(output.status, error.to_owned())?;
    Ok(output.stdout)
}

pub(super) fn validate_package(source: &Path) -> Result<()> {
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

pub(super) fn build(source: &Path) -> Result<PathBuf> {
    let message = "CLI derlenemedi; kurulu dosyalar değiştirilmedi.";
    let output = capture(source, BUILD, message)?;
    executable(&output)
}

fn executable(output: &[u8]) -> Result<PathBuf> {
    let lines = output.split(|&byte| byte == b'\n');
    let binary = lines.filter_map(artifact).find_map(program_path);
    binary.ok_or_else(|| "Cargo derlenen CLI yolunu bildirmedi.".into())
}

#[derive(serde::Deserialize)]
struct Artifact {
    reason: String,
    target: Target,
    executable: PathBuf,
}

#[derive(serde::Deserialize)]
struct Target {
    name: String,
    kind: Vec<String>,
}

fn artifact(line: &[u8]) -> Option<Artifact> {
    let data: Artifact = serde_json::from_slice(line).ok()?;
    (data.reason == "compiler-artifact").then_some(data)
}

fn program_path(message: Artifact) -> Option<PathBuf> {
    let target = message.target;
    let program = target.name == PROGRAM && target.kind == ["bin"];
    program.then_some(message.executable)
}

#[cfg(test)]
mod tests;
