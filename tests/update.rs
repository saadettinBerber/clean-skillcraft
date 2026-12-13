#[path = "update/catalog.rs"]
mod catalog;
#[path = "fixtures/checkout.rs"]
mod checkout;
#[path = "update/publication.rs"]
mod publication;
#[path = "update/replacements.rs"]
mod replacements;
#[path = "update/roots.rs"]
mod roots;
#[path = "fixtures/support.rs"]
mod support;
#[path = "fixtures/tools.rs"]
mod tools;

use serde_json::{Value, json};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};
use support::{configure_homes, sha256_hex as hash, success};

const SOURCE: &str = "saadettinBerber/clean-skillcraft";
const RECEIPT: &str = ".clean-skillcraft-source.json";
const OBSOLETE: &str = "extra/obsolete.md";
const FAST_FORWARD: &str = "pull --ff-only";
const EDIT: &[u8] = b"Concurrent edit";
const LEGACY: &[u8] = b"---\nname: old-clean-skill\n---\nOld version";
const OTHER: &[u8] = b"---\nname: other-tool-skill\n---\nThird-party instructions";
const RETIRED: [&str; 3] = ["temp-unmodified", "temp-with-extra", "temp-modified"];

#[test]
fn updates_cli_and_preserves_extra_skill_files() {
    let fixture = Fixture::installed();
    let note = fixture.add_note("Keep this note");

    let output = fixture.update();

    fixture.assert_upgraded_with_note(&output, &note);
}

#[test]
fn skips_reinstall_when_current() {
    let fixture = Fixture::installed();
    fixture.update();

    let second = fixture.update();

    fixture.assert_current_without_installing(&second);
}

#[test]
fn pull_failure_preserves_cli_and_skills() {
    let (fixture, before) = Fixture::pending_with_snapshot();

    let output = fixture.attempt_update(&["--pull"], "UPDATE_FAIL_PULL");

    fixture.assert_simulated_pull_failure(output);
    assert_eq!(fixture.pending_files(), before);
}

#[test]
fn successful_pull_installs_files_from_the_new_checkout() {
    let fixture = Fixture::installed();

    let output = fixture.attempt_update(&["--pull"], "UPDATE_PULL_CHANGE");

    success(output);
    fixture.assert_pulled_update();
}

#[test]
fn a_different_package_after_pull_stops_before_cargo_and_preserves_the_installation() {
    let (fixture, before) = Fixture::pending_with_snapshot();

    let output = fixture.attempt_update(&["--pull"], "UPDATE_PULL_WRONG_PACKAGE");

    fixture.assert_stopped_after_pull(output, "Cargo.toml");
    assert_eq!(fixture.pending_files(), before);
}

#[test]
fn build_failure_preserves_cli_and_skills() {
    let (fixture, before) = Fixture::pending_with_snapshot();

    let output = fixture.attempt_update(&[], "UPDATE_FAIL_BUILD");

    fixture.assert_failed_command(output, ("build", "CLI derlenemedi"));
    assert_eq!(fixture.pending_files(), before);
}

#[test]
fn install_failure_preserves_cli_and_skills() {
    let (fixture, before) = Fixture::pending_with_snapshot();

    let output = fixture.attempt_update(&[], "UPDATE_FAIL_INSTALL");

    fixture.assert_failed_command(output, ("install", "cargo başarısız"));
    assert_eq!(fixture.pending_files(), before);
}

#[test]
fn install_failure_after_cli_replacement_restores_old_binary_and_skills() {
    let (fixture, before) = Fixture::pending_with_snapshot();

    let output = fixture.attempt_update(&[], "UPDATE_FAIL_AFTER_REPLACE");

    fixture.assert_replacement_rolled_back(output);
    assert_eq!(fixture.pending_files(), before);
}

#[test]
fn concurrent_skill_edit_during_build_aborts_before_replacement() {
    let (fixture, [_, obsolete, receipt]) = Fixture::pending_with_snapshot();

    let output = fixture.attempt_update(&[], "UPDATE_CHANGE_SKILL");

    fixture.assert_conflict_before_install(output);
    assert_eq!(fixture.pending_files(), [EDIT.to_vec(), obsolete, receipt]);
}

#[test]
fn concurrent_obsolete_edit_during_build_aborts_before_removal() {
    let (fixture, [skill, _, receipt]) = Fixture::pending_with_snapshot();

    let output = fixture.attempt_update(&[], "UPDATE_CHANGE_OBSOLETE");

    fixture.assert_conflict_before_install(output);
    assert_eq!(fixture.pending_files(), [skill, EDIT.to_vec(), receipt]);
}

#[test]
fn retires_removed_managed_skills_and_preserves_extra_and_modified_files() {
    let fixture = Fixture::retired();

    let output = fixture.update();

    assert_retirement_report(&output);
    fixture.assert_only_managed_files_removed();
}

#[test]
fn legacy_json_retires_unreceipted_skills_and_leaves_unrelated_skills_untouched() {
    let fixture = Fixture::legacy();

    fixture.update();

    fixture.assert_old_skills_retired();
    fixture.assert_third_party_files_preserved();
}

#[test]
fn discovers_global_and_project_local_roots_and_migrates_retired_only_root() {
    let fixture = Fixture::with_discoverable_roots();

    fixture.update_discovered_roots();

    fixture.assert_discovered_roots_updated();
    assert!(!fixture.path("codex/skills/java-developer").exists());
}

fn write(path: impl AsRef<Path>, contents: impl AsRef<[u8]>) {
    let path = path.as_ref();
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
}

fn receipt(skill: &str, files: Value) -> String {
    json!({"source": SOURCE, "skill": skill, "files":files}).to_string()
}

fn run(command: &mut Command) -> String {
    success(command.output().unwrap())
}

fn binary(parent: &Path, name: &str) -> PathBuf {
    parent.join(format!("{name}{}", env::consts::EXE_SUFFIX))
}

struct Fixture(tempfile::TempDir);

impl Fixture {
    fn new() -> Self {
        let fixture = Self(tempfile::tempdir().unwrap());
        checkout::copy_checkout(&fixture.source());
        fixture.prepare_environment();
        fixture
    }

    fn prepare_environment(&self) {
        fs::create_dir_all(self.path("tmp")).unwrap();
        fs::create_dir_all(self.skills()).unwrap();
        tools::install(&self.path("tools"));
    }

    fn assert_built_cli_at(&self, path: &Path) {
        let built = binary(&self.path("tools"), "built-cli");
        assert_binary(path, &fs::read(built).unwrap());
    }

    fn path(&self, name: &str) -> PathBuf {
        self.0.path().join(name)
    }

    fn source(&self) -> PathBuf {
        self.path("source checkout")
    }

    fn skills(&self) -> PathBuf {
        self.path("installed skills")
    }

    fn developer(&self) -> PathBuf {
        self.skills().join("rust-developer")
    }

    fn installed_cli(&self) -> PathBuf {
        binary(&self.path("installation/bin"), "clean-skillcraft")
    }

    fn command(&self, action: &str) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_clean-skillcraft"));
        self.isolate(&mut command);
        command.arg(action).arg("--source").arg(self.source());
        command
    }

    fn isolate(&self, command: &mut Command) {
        command.current_dir(self.source()).env_clear();
        command.env("PATH", self.path("tools"));
        command.env("UPDATE_FIXTURE", self.0.path());
        self.private_home(command);
    }

    fn private_home(&self, command: &mut Command) {
        configure_homes(command, self.0.path());
        let temp = self.path("tmp");
        command.env("TEMP", &temp).env("TMP", &temp);
        preserve_platform_environment(command);
    }

    fn update_base(&self) -> Command {
        write(self.path("commands"), "");
        let mut command = self.command("update");
        command.arg("--root").arg(self.path("installation"));
        command
    }

    fn update_command(&self) -> Command {
        let mut command = self.update_base();
        command.arg("--skills-dir").arg(self.skills());
        command
    }

    fn update(&self) -> String {
        run(&mut self.update_command())
    }

    fn commands(&self) -> String {
        fs::read_to_string(self.path("commands")).unwrap()
    }

    fn installed() -> Self {
        let fixture = Self::new();
        fixture.install_skills();
        fixture
    }

    fn install_skills(&self) {
        let mut command = self.command("install");
        run(command.arg("--skills-dir").arg(self.skills()));
    }

    fn add_note(&self, text: &str) -> PathBuf {
        let note = self.developer().join("local-note.md");
        write(&note, text);
        note
    }

    fn assert_upgraded_with_note(&self, output: &str, note: &Path) {
        assert!(output.contains("CLI güncellendi:"));
        self.assert_built_cli_at(&self.installed_cli());
        assert_eq!(fs::read(note).unwrap(), b"Keep this note");
        self.assert_update_sequence();
    }

    fn assert_update_sequence(&self) {
        let log = self.commands();
        let phases = log.lines().filter_map(command_name);
        let expected = ["metadata", "build", "generate", "install"];
        assert_eq!(phases.collect::<Vec<_>>(), expected, "{log}");
    }

    fn assert_no_install(&self) {
        let log = self.commands();
        let mut phases = log.lines().filter_map(command_name);
        assert!(!phases.any(|phase| phase == "install"), "{log}");
    }

    fn assert_current_without_installing(&self, output: &str) {
        assert!(output.contains("CLI güncel:"));
        assert!(output.contains("Skill rust-developer: güncel"));
        self.assert_no_install();
    }
}

fn preserve_platform_environment(command: &mut Command) {
    let keys = ["SystemRoot", "WINDIR", "PATHEXT"];
    let available = |key| env::var_os(key).map(|value| (key, value));
    command.envs(keys.into_iter().filter_map(available));
}

type PendingFiles = [Vec<u8>; 3];
type ExpectedFailure = (&'static str, &'static str);

impl Fixture {
    fn pending_with_snapshot() -> (Self, PendingFiles) {
        let fixture = Self::installed();
        fixture.install_old_version();
        let before = fixture.pending_files();
        (fixture, before)
    }

    fn install_old_version(&self) {
        write(self.installed_cli(), "old cli binary");
        let entry = b"---\nname: rust-developer\n---\nOld version";
        let obsolete = b"Obsolete managed file";
        self.write_developer(entry, obsolete);
    }

    fn write_developer(&self, entry: &[u8], obsolete: &[u8]) {
        let dir = self.developer();
        write(dir.join("SKILL.md"), entry);
        write(dir.join(OBSOLETE), obsolete);
        write(dir.join(RECEIPT), developer_receipt(entry, obsolete));
    }

    fn pending_files(&self) -> PendingFiles {
        let names = ["SKILL.md", OBSOLETE, RECEIPT];
        names.map(|name| fs::read(self.developer().join(name)).unwrap())
    }

    fn attempt_update(&self, args: &[&str], fault: &str) -> Output {
        let mut command = self.update_command();
        command.args(args).env(fault, "1");
        command.output().unwrap()
    }

    fn assert_simulated_pull_failure(&self, output: Output) {
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("simulated pull failure"), "{stderr}");
        self.assert_stopped_after_pull(output, "git başarısız");
    }

    fn assert_stopped_after_pull(&self, output: Output, reason: &'static str) {
        let commands = self.commands();
        assert_eq!(commands.lines().collect::<Vec<_>>(), [FAST_FORWARD]);
        self.assert_failed_command(output, ("pull", reason));
    }

    fn assert_pulled_update(&self) {
        let pulled = self.skills().join("simple/pulled.md");
        assert_eq!(self.commands().lines().next(), Some(FAST_FORWARD));
        assert_eq!(fs::read(pulled).unwrap(), b"pulled update");
        self.assert_built_cli_at(&self.installed_cli());
    }

    fn assert_conflict_before_install(&self, output: Output) {
        self.assert_failed_command(output, ("generate", "güncelleme sırasında değişti"));
        self.assert_no_install();
    }

    fn assert_replacement_rolled_back(&self, output: Output) {
        self.assert_built_cli_at(&self.path("cli-at-failure"));
        self.assert_failed_command(output, ("install", "cargo başarısız"));
    }

    fn assert_failed_command(&self, output: Output, error: ExpectedFailure) {
        assert_failure_at(output, &self.commands(), error);
        assert_binary(&self.installed_cli(), b"old cli binary");
    }
}

fn assert_binary(path: &Path, expected: &[u8]) {
    let actual = fs::read(path).unwrap();
    let mismatch = || describe_binary_diff(path, &actual, expected);
    assert!(actual == expected, "{}", mismatch());
}

fn describe_binary_diff(path: &Path, actual: &[u8], expected: &[u8]) -> String {
    let actual = hash(actual);
    let expected = hash(expected);
    format!("{}: expected {expected}, got {actual}", path.display())
}

fn assert_failure_at(output: Output, commands: &str, (phase, reason): ExpectedFailure) {
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "unexpected success at {phase}");
    assert_eq!(last_phase(commands), Some(phase), "{commands}: {error}");
    assert!(error.contains(reason), "expected {reason}, got {error}");
}

fn last_phase(commands: &str) -> Option<&str> {
    commands.lines().last().and_then(command_name)
}

fn command_name(line: &str) -> Option<&str> {
    line.split_whitespace().next()
}

fn assert_retirement_report(output: &str) {
    assert!(output.contains("Eski skill dosyası kaldırıldı:"));
    let protected = "Değiştirilmiş veya sahipliği doğrulanamayan dosya korundu:";
    assert!(output.contains(protected));
}

impl Fixture {
    fn retired() -> Self {
        let fixture = Self::new();
        fixture.install_retired_skills();
        fixture.retire_skills_with_user_edits();
        fixture
    }

    fn install_retired_skills(&self) {
        let skills = self.source().join("skills");
        RETIRED.iter().for_each(|name| add_skill(&skills, name));
        write(skills.join("temp-modified/guide.md"), "Support guide");
        self.install_skills();
    }

    fn retire_skills_with_user_edits(&self) {
        let note = self.skills().join("temp-with-extra/my-notes.md");
        write(note, "User personal notes");
        self.customize_entry();
        self.remove_sources();
    }

    fn customize_entry(&self) {
        let entry = self.skills().join("temp-modified/SKILL.md");
        write(entry, "User customized entrypoint");
    }

    fn remove_sources(&self) {
        let source = self.source().join("skills");
        for name in RETIRED {
            fs::remove_dir_all(source.join(name)).unwrap();
        }
    }

    fn assert_unmodified_files_removed(&self) {
        let extra = self.skills().join("temp-with-extra");
        assert!(!self.skills().join("temp-unmodified").exists());
        assert!(!extra.join("SKILL.md").exists());
        assert!(!extra.join(RECEIPT).exists());
    }

    fn assert_only_managed_files_removed(&self) {
        self.assert_unmodified_files_removed();
        self.assert_content("temp-with-extra/my-notes.md", b"User personal notes");
        self.assert_content("temp-modified/SKILL.md", b"User customized entrypoint");
        self.assert_content("temp-modified/guide.md", b"Support guide");
    }

    fn assert_content(&self, name: &str, expected: &[u8]) {
        let path = self.skills().join(name);
        assert_eq!(fs::read(path).unwrap(), expected, "{name}");
    }
}

fn add_skill(root: &Path, name: &str) {
    let document = format!("---\nname: {name}\n---\nOriginal retired");
    write(root.join(name).join("SKILL.md"), document);
}

impl Fixture {
    fn legacy() -> Self {
        let fixture = Self::new();
        fixture.install_legacy_skills();
        fixture.install_third_party_skills();
        fixture
    }

    fn install_legacy_skills(&self) {
        write(self.skills().join("old-clean-skill/SKILL.md"), LEGACY);
        self.write_legacy_manifest();
        #[cfg(unix)]
        self.link_retired_skill();
    }

    fn write_legacy_manifest(&self) {
        let skills = legacy_skills(LEGACY);
        let legacy = json!({"source":SOURCE,"skills":skills});
        write(self.source().join("skills/legacy.json"), legacy.to_string());
    }

    #[cfg(unix)]
    fn link_retired_skill(&self) {
        let source = self.source().join("skills/retired-link");
        let link = self.skills().join("retired-link");
        std::os::unix::fs::symlink(source, link).unwrap();
    }

    fn install_third_party_skills(&self) {
        let external = self.skills().join("other-tool-skill");
        write(external.join("SKILL.md"), OTHER);
        write(external.join(".other-source.json"), other_receipt());
        write(self.skills().join("unrelated/SKILL.md"), "Another package");
    }

    fn assert_old_skills_retired(&self) {
        assert!(!self.skills().join("old-clean-skill").exists());
        #[cfg(unix)]
        assert!(fs::symlink_metadata(self.skills().join("retired-link")).is_err());
    }

    fn assert_third_party_files_preserved(&self) {
        self.assert_content("other-tool-skill/SKILL.md", OTHER);
        let receipt = "other-tool-skill/.other-source.json";
        self.assert_content(receipt, other_receipt().as_bytes());
        self.assert_content("unrelated/SKILL.md", b"Another package");
    }
}

fn legacy_skills(old: &[u8]) -> Value {
    let old_skill = json!({"SKILL.md":[hash(old)]});
    let link = json!({"SKILL.md":[hash(b"unused")]});
    json!({"old-clean-skill":old_skill,"retired-link":link})
}

fn other_receipt() -> String {
    let files = json!({"SKILL.md":[hash(OTHER)]});
    let source = "example/other-tool";
    json!({"source":source,"skill":"other-tool-skill","files":files}).to_string()
}

impl Fixture {
    fn with_discoverable_roots() -> Self {
        let fixture = Self::new();
        fixture.install_active_roots();
        fixture.install_retired_root();
        fixture
    }

    fn install_active_roots(&self) {
        self.copy_entry("home/.agents/skills", "rust-developer");
        self.copy_entry("alternate/.agents/skills", "rust-developer");
        self.copy_entry("my-project/.agents/skills", "codebase-research");
        fs::create_dir_all(self.path("codex/skills")).unwrap();
    }

    fn copy_entry(&self, root: &str, skill: &str) {
        let entry = Path::new(skill).join("SKILL.md");
        let source = self.source().join("skills").join(&entry);
        write(self.path(root).join(entry), fs::read(source).unwrap());
    }

    fn install_retired_root(&self) {
        let target = self.path("claude/skills/retired-only");
        let entry = b"Retired skill only";
        write(target.join("SKILL.md"), entry);
        write(target.join(RECEIPT), retired_receipt(entry));
    }

    fn update_discovered_roots(&self) {
        let mut command = self.update_base();
        command.current_dir(self.path("my-project"));
        command.env("CODEX_HOME", self.path("codex"));
        run(command.env("CLAUDE_CONFIG_DIR", self.path("claude")));
    }

    fn assert_discovered_roots_updated(&self) {
        self.assert_platform_home_selected();
        self.assert_java_skill("my-project/.agents/skills");
        self.assert_java_skill("claude/skills");
        assert!(!self.path("claude/skills/retired-only").exists());
    }

    fn assert_platform_home_selected(&self) {
        self.assert_java_skill("home/.agents/skills");
        let alternate = self.path("alternate/.agents/skills");
        assert!(!alternate.join("java-developer").exists());
        self.assert_alternate_skill_untouched(&alternate.join("rust-developer"));
    }

    fn assert_alternate_skill_untouched(&self, directory: &Path) {
        let source = self.source().join("skills/rust-developer/SKILL.md");
        let entry = fs::read(directory.join("SKILL.md")).unwrap();
        assert_eq!(entry, fs::read(source).unwrap());
        assert!(!directory.join(RECEIPT).exists());
    }

    fn assert_java_skill(&self, root: &str) {
        assert!(self.path(root).join("java-developer/SKILL.md").is_file());
    }
}

fn retired_receipt(entry: &[u8]) -> String {
    receipt("retired-only", json!({"SKILL.md":[hash(entry)]}))
}

fn developer_receipt(entry: &[u8], obsolete: &[u8]) -> String {
    let files = json!({"SKILL.md":[hash(entry)], (OBSOLETE):[hash(obsolete)]});
    receipt("rust-developer", files)
}
