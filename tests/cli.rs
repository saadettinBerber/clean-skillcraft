#[path = "fixtures/support.rs"]
mod support;

use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};
use support::{configure_homes, sha256_hex, success};
use tempfile::{TempDir, tempdir};

const RECEIPT: &str = ".clean-skillcraft-source.json";
const INVALID: &[&[&str]] = &[
    &[],
    &["generate", "--unknown"],
    &["check-brief", "--unknown"],
    &["install", "--unknown"],
    &["update", "--unknown"],
    &["unknown"],
];

fn checkout() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn cli(directory: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_clean-skillcraft"));
    command.current_dir(directory).env_clear();
    command
}

fn run(directory: &Path, args: &[&str]) -> Output {
    cli(directory).args(args).output().unwrap()
}

#[test]
fn help_lists_every_command_outside_repository() {
    let temp = tempdir().unwrap();
    let help = success(run(temp.path(), &["--help"]));
    let commands = ["generate", "check-brief", "install", "update"];
    assert!(commands.iter().all(|name| help.contains(name)), "{help}");
}

#[test]
fn version_matches_package_outside_repository() {
    let temp = tempdir().unwrap();
    let version = success(run(temp.path(), &["--version"]));
    assert!(version.contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn generated_skills_are_current() {
    success(run(checkout(), &["generate", "--check"]));
}

#[test]
fn invalid_arguments_fail_without_writing() {
    let temp = tempdir().unwrap();
    for args in INVALID {
        assert_usage_error(temp.path(), args);
    }
}

fn assert_usage_error(root: &Path, args: &[&str]) {
    let result = run(root, args);
    assert_eq!(result.status.code(), Some(2), "{args:?}");
    assert_eq!(fs::read_dir(root).unwrap().count(), 0);
}

struct Installation(TempDir);

impl Installation {
    fn new() -> Self {
        Self(tempdir().unwrap())
    }

    fn root(&self) -> PathBuf {
        self.0.path().join("skills")
    }

    fn install(&self, args: &[&str]) -> Output {
        let mut cmd = cli(checkout());
        cmd.args(["install", "--skills-dir"]).arg(self.root());
        cmd.args(args).output().unwrap()
    }

    fn seed(&self, bytes: &[u8]) -> PathBuf {
        let existing = self.root().join("rust-developer");
        fs::create_dir_all(&existing).unwrap();
        fs::write(existing.join("SKILL.md"), bytes).unwrap();
        existing
    }

    fn assert_complete(&self) {
        let names = source_skills();
        assert_eq!(names.len(), 60);
        assert_eq!(entries(&self.root()).collect::<BTreeSet<_>>(), names);
        names.iter().for_each(|name| self.assert_skill(name));
    }

    fn assert_skill(&self, name: &str) {
        let target = self.root().join(name);
        let source = checkout().join("skills").join(name);
        assert_skill_name(&target, name);
        assert_files_and_receipt(name, &source, &target);
    }
}

fn entries(root: &Path) -> impl Iterator<Item = String> {
    let entries = fs::read_dir(root).unwrap();
    entries.map(|entry| entry.unwrap().file_name().into_string().unwrap())
}

fn source_skills() -> BTreeSet<String> {
    let root = checkout().join("skills");
    let skill = |name: &String| root.join(name).join("SKILL.md").is_file();
    entries(&root).filter(skill).collect()
}

fn assert_skill_name(directory: &Path, name: &str) {
    let skill = fs::read_to_string(directory.join("SKILL.md")).unwrap();
    let declaration = format!("name: {name}");
    assert!(skill.lines().any(|line| line == declaration), "{name}");
}

type Files = BTreeMap<String, Vec<u8>>;

fn files(root: &Path) -> Files {
    let mut result = Files::new();
    collect_files(root, Path::new(""), &mut result);
    result
}

fn collect_files(root: &Path, dir: &Path, result: &mut Files) {
    for name in entries(&root.join(dir)) {
        collect_entry(root, &dir.join(name), result);
    }
}

fn collect_entry(root: &Path, path: &Path, result: &mut Files) {
    if root.join(path).is_dir() {
        return collect_files(root, path, result);
    }
    result.insert(portable(path), fs::read(root.join(path)).unwrap());
}

fn portable(path: &Path) -> String {
    path.to_str()
        .unwrap()
        .replace(std::path::MAIN_SEPARATOR, "/")
}

fn assert_files_and_receipt(name: &str, source: &Path, target: &Path) {
    let mut installed = files(target);
    let receipt = installed.remove(RECEIPT).unwrap();
    assert_eq!(installed, files(source), "{name}");
    assert_receipt(&receipt, name, &installed);
}

fn assert_receipt(bytes: &[u8], name: &str, files: &Files) {
    let receipt: Value = serde_json::from_slice(bytes).unwrap();
    assert_eq!(receipt["source"], "saadettinBerber/clean-skillcraft");
    assert_eq!(receipt["skill"], name);
    assert_eq!(receipt["files"], hashes(files), "{name}");
}

fn hashes(files: &Files) -> Value {
    let hashes = files.iter().map(|(name, data)| (name, [sha256_hex(data)]));
    let digests = hashes.collect::<BTreeMap<_, _>>();
    json!(digests)
}

#[test]
fn default_install_writes_only_to_the_platform_home() {
    let temp = tempdir().unwrap();

    install_without_target(temp.path());

    assert_default_target(temp.path());
}

fn assert_default_target(root: &Path) {
    let entry = root.join("home/.agents/skills/simple/SKILL.md");
    assert!(entry.is_file(), "missing {}", entry.display());
    assert!(!root.join("alternate/.agents").exists());
}

fn install_without_target(root: &Path) {
    let mut command = cli(checkout());
    configure_homes(&mut command, root);
    success(command.arg("install").output().unwrap());
}

#[test]
fn install_copies_every_package_file_with_a_matching_receipt() {
    let installation = Installation::new();
    success(installation.install(&[]));
    installation.assert_complete();
    assert_agent_configs(&installation.root());
}

fn assert_agent_configs(root: &Path) {
    let mut required = BTreeSet::from(["java-next-step".to_owned(), "rust-next-step".to_owned()]);
    for name in source_skills() {
        let entry = checkout().join("skills").join(&name).join("SKILL.md");
        if frontmatter_disables_model_invocation(&fs::read_to_string(entry).unwrap()) {
            required.insert(name);
        }
    }
    for name in required {
        let agent = root.join(&name).join("agents/openai.yaml");
        assert!(agent.is_file(), "missing {}", agent.display());
    }
}

fn frontmatter_disables_model_invocation(text: &str) -> bool {
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut lines = normalized.lines();
    if lines.next().map(str::trim_end) != Some("---") {
        return false;
    }
    let mut found = false;
    for line in lines {
        if line.trim_end() == "---" {
            return found;
        }
        if line.trim() == "disable-model-invocation: true" {
            found = true;
        }
    }
    false
}

#[test]
fn reinstall_keeps_every_file_and_reports_all_skills_current() {
    let installation = Installation::new();
    success(installation.install(&[]));
    assert_idempotent(&installation);
}

fn assert_idempotent(installation: &Installation) {
    let before = files(&installation.root());
    let report = success(installation.install(&[]));
    assert_eq!(before, files(&installation.root()));
    assert_all_current(&report);
}

fn assert_all_current(report: &str) {
    for name in source_skills() {
        assert!(report.contains(&format!("Skill {name}: güncel")), "{name}");
    }
}

#[test]
fn install_force_adopts_existing_directory_while_preserving_local_files() {
    let installation = Installation::new();
    let existing = installation.seed(b"---\nname: rust-developer\n---\nOld version\n");
    fs::write(existing.join("local-note.md"), b"User local note").unwrap();
    assert_force_required(&installation, &existing);
}

fn assert_force_required(installation: &Installation, existing: &Path) {
    assert!(!installation.install(&[]).status.success());
    success(installation.install(&["--force"]));
    assert!(existing.join(RECEIPT).is_file());
    assert_adopted(existing);
}

fn assert_adopted(existing: &Path) {
    let source = checkout().join("skills/rust-developer/SKILL.md");
    let note = fs::read(existing.join("local-note.md")).unwrap();
    assert_eq!(note, b"User local note");
    assert_installed_file(&existing.join("SKILL.md"), &source);
}

fn assert_installed_file(installed: &Path, source: &Path) {
    assert_eq!(fs::read(installed).unwrap(), fs::read(source).unwrap());
}

#[test]
fn refuses_to_overwrite_unverified_existing_skill_directory() {
    let installation = Installation::new();
    let existing = installation.seed(b"Unrelated third-party skill");
    assert!(!installation.install(&[]).status.success());
    assert_unmanaged(&existing);
}

fn assert_unmanaged(existing: &Path) {
    let contents = fs::read(existing.join("SKILL.md")).unwrap();
    assert_eq!(contents, b"Unrelated third-party skill");
    assert!(!existing.join(RECEIPT).exists());
}

#[test]
fn default_install_rejects_a_missing_home_without_writing() {
    assert_no_install_with_home(None);
}

#[test]
fn default_install_rejects_an_empty_home_without_writing() {
    assert_no_install_with_home(Some(""));
}

#[test]
fn default_install_rejects_a_relative_home_without_writing() {
    assert_no_install_with_home(Some("relative"));
}

fn assert_no_install_with_home(home: Option<&str>) {
    let cwd = tempdir().unwrap();
    let result = attempt_default_install(cwd.path(), home);
    assert_eq!(entries(cwd.path()).count(), 0);
    assert_home_error(result);
}

fn attempt_default_install(cwd: &Path, home: Option<&str>) -> Output {
    let mut command = cli(cwd);
    command.args(["install", "--source"]).arg(checkout());
    command.envs(home.map(|value| (support::HOME_KEYS[0], value)));
    command.output().unwrap()
}

fn assert_home_error(result: Output) {
    let error = String::from_utf8_lossy(&result.stderr);
    assert!(!result.status.success());
    assert!(error.contains(support::HOME_KEYS[0]), "{error}");
}
