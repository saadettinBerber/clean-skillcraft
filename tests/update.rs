use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

struct Fixture {
    directory: tempfile::TempDir,
    source: PathBuf,
    skills: PathBuf,
    installation: PathBuf,
    home: PathBuf,
}

fn write(path: impl AsRef<Path>, contents: impl AsRef<[u8]>) {
    let path = path.as_ref();
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
}

fn copy_dir_all(source: &Path, destination: &Path) {
    fs::create_dir_all(destination).unwrap();
    for entry in fs::read_dir(source).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        let target = destination.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir_all(&path, &target);
        } else {
            fs::copy(&path, &target).unwrap();
        }
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn success(output: Output) -> String {
    assert!(
        output.status.success(),
        "stdout={}\nstderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

fn install_test_tools(directory: &Path) {
    fs::create_dir_all(directory).unwrap();
    let cargo = directory.join(format!("cargo{}", env::consts::EXE_SUFFIX));
    success(
        Command::new("rustc")
            .args(["--edition=2024", "-Dwarnings"])
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/update_tool.rs"))
            .arg("-o")
            .arg(&cargo)
            .output()
            .unwrap(),
    );
    fs::copy(
        &cargo,
        directory.join(format!("git{}", env::consts::EXE_SUFFIX)),
    )
    .unwrap();
}

impl Fixture {
    fn new() -> Self {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        let source = root.join("source checkout");
        let skills = root.join("installed skills");
        let installation = root.join("installation");
        let home = root.join("home");

        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        fs::create_dir_all(&source).unwrap();
        fs::copy(manifest_dir.join("Cargo.toml"), source.join("Cargo.toml")).unwrap();
        copy_dir_all(&manifest_dir.join("skills"), &source.join("skills"));
        fs::create_dir_all(&skills).unwrap();
        fs::create_dir_all(&home).unwrap();
        install_test_tools(&root.join("tools"));
        write(root.join("built-cli"), "new cli binary");

        Self {
            directory,
            source,
            skills,
            installation,
            home,
        }
    }

    fn command(&self, action: &str) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_clean-skillcraft"));
        command
            .current_dir(&self.source)
            .env_clear()
            .env("PATH", self.directory.path().join("tools"))
            .env("HOME", &self.home)
            .env("USERPROFILE", &self.home)
            .env("UPDATE_FIXTURE", self.directory.path())
            .arg(action)
            .arg("--source")
            .arg(&self.source);
        #[cfg(windows)]
        for key in ["SystemRoot", "WINDIR", "PATHEXT"] {
            if let Some(value) = env::var_os(key) {
                command.env(key, value);
            }
        }
        command
    }

    fn update_command(&self) -> Command {
        write(self.directory.path().join("commands"), "");
        let mut command = self.command("update");
        command.arg("--root").arg(&self.installation);
        command
    }

    fn update_with_skills_dir(&self, extra: &[&str], env_vars: &[(&str, &str)]) -> Output {
        self.update_command()
            .arg("--skills-dir")
            .arg(&self.skills)
            .args(extra)
            .envs(env_vars.iter().copied())
            .output()
            .unwrap()
    }

    fn install_skills(&self) {
        success(
            self.command("install")
                .arg("--skills-dir")
                .arg(&self.skills)
                .output()
                .unwrap(),
        );
    }

    fn with_pending_update() -> Self {
        let fixture = Self::new();
        fixture.install_skills();
        write(fixture.installed_cli(), "old cli binary");
        let old_skill = b"---\nname: rust-developer\n---\nOld version";
        let obsolete = b"Obsolete managed file";
        write(fixture.skills.join("rust-developer/SKILL.md"), old_skill);
        write(
            fixture.skills.join("rust-developer/extra/obsolete.md"),
            obsolete,
        );
        write(
            fixture
                .skills
                .join("rust-developer/.clean-skillcraft-source.json"),
            serde_json::to_vec_pretty(&json!({
                "source": "saadettinBerber/clean-skillcraft",
                "skill": "rust-developer",
                "files": {
                    "SKILL.md": [sha256_hex(old_skill)],
                    "extra/obsolete.md": [sha256_hex(obsolete)]
                }
            }))
            .unwrap(),
        );
        fixture
    }

    fn assert_failure_at(&self, output: Output, phase: &str, reason: &str) {
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "unexpected success at {phase}");
        let commands = self.commands();
        assert_eq!(
            commands
                .lines()
                .last()
                .and_then(|line| line.split_whitespace().next()),
            Some(phase),
            "commands={commands}, error={error}"
        );
        assert!(error.contains(reason), "expected {reason}, got {error}");
        assert_eq!(fs::read(self.installed_cli()).unwrap(), b"old cli binary");
    }

    fn pending_files(&self) -> [Vec<u8>; 3] {
        [
            "SKILL.md",
            "extra/obsolete.md",
            ".clean-skillcraft-source.json",
        ]
        .map(|name| fs::read(self.skills.join("rust-developer").join(name)).unwrap())
    }

    fn installed_cli(&self) -> PathBuf {
        self.installation
            .join("bin")
            .join(format!("clean-skillcraft{}", env::consts::EXE_SUFFIX))
    }

    fn commands(&self) -> String {
        fs::read_to_string(self.directory.path().join("commands")).unwrap()
    }
}

#[test]
fn updates_cli_and_skills_and_skips_reinstall_when_current() {
    let f = Fixture::new();
    f.install_skills();
    write(
        f.skills.join("rust-developer/local-note.md"),
        "Keep this note",
    );

    let first = success(f.update_with_skills_dir(&[], &[]));
    assert!(first.contains("CLI güncellendi:"));
    assert_eq!(fs::read(f.installed_cli()).unwrap(), b"new cli binary");
    assert_eq!(
        fs::read(f.skills.join("rust-developer/local-note.md")).unwrap(),
        b"Keep this note"
    );
    assert!(f.commands().contains("install --locked --path"));

    let second = success(f.update_with_skills_dir(&[], &[]));
    assert!(second.contains("CLI güncel:"));
    assert!(second.contains("Skill rust-developer: güncel"));
    assert!(!f.commands().contains("install --locked --path"));
}

#[test]
fn pull_failure_preserves_cli_and_skills() {
    let fixture = Fixture::with_pending_update();
    let before = fixture.pending_files();

    let output = fixture.update_with_skills_dir(&["--pull"], &[("UPDATE_FAIL_PULL", "1")]);

    fixture.assert_failure_at(output, "pull", "git başarısız");
    assert_eq!(fixture.pending_files(), before);
}

#[test]
fn build_failure_preserves_cli_and_skills() {
    let fixture = Fixture::with_pending_update();
    let before = fixture.pending_files();

    let output = fixture.update_with_skills_dir(&[], &[("UPDATE_FAIL_BUILD", "1")]);

    fixture.assert_failure_at(output, "build", "CLI derlenemedi");
    assert_eq!(fixture.pending_files(), before);
}

#[test]
fn install_failure_preserves_cli_and_skills() {
    let fixture = Fixture::with_pending_update();
    let before = fixture.pending_files();

    let output = fixture.update_with_skills_dir(&[], &[("UPDATE_FAIL_INSTALL", "1")]);

    fixture.assert_failure_at(output, "install", "cargo başarısız");
    assert_eq!(fixture.pending_files(), before);
}

#[test]
fn concurrent_skill_edit_during_build_aborts_before_replacement() {
    let fixture = Fixture::with_pending_update();
    let [_, obsolete, receipt] = fixture.pending_files();

    let output = fixture.update_with_skills_dir(&[], &[("UPDATE_CHANGE_SKILL", "1")]);

    fixture.assert_failure_at(output, "build", "güncelleme sırasında değişti");
    assert!(!fixture.commands().contains("install --locked --path"));
    assert_eq!(
        fixture.pending_files(),
        [b"Concurrent edit".to_vec(), obsolete, receipt]
    );
}

#[test]
fn concurrent_obsolete_edit_during_build_aborts_before_removal() {
    let fixture = Fixture::with_pending_update();
    let [skill, _, receipt] = fixture.pending_files();

    let output = fixture.update_with_skills_dir(&[], &[("UPDATE_CHANGE_OBSOLETE", "1")]);

    fixture.assert_failure_at(output, "build", "güncelleme sırasında değişti");
    assert!(!fixture.commands().contains("install --locked --path"));
    assert_eq!(
        fixture.pending_files(),
        [skill, b"Concurrent edit".to_vec(), receipt]
    );
}

#[test]
fn retires_removed_managed_skills_and_preserves_extra_and_modified_files() {
    let f = Fixture::new();
    write(
        f.source.join("skills/temp-unmodified/SKILL.md"),
        "---\nname: temp-unmodified\n---\nUnmodified retired",
    );
    write(
        f.source.join("skills/temp-with-extra/SKILL.md"),
        "---\nname: temp-with-extra\n---\nExtra retired",
    );
    write(
        f.source.join("skills/temp-modified/SKILL.md"),
        "---\nname: temp-modified\n---\nOriginal retired",
    );
    write(
        f.source.join("skills/temp-modified/guide.md"),
        "Support guide",
    );
    f.install_skills();

    write(
        f.skills.join("temp-with-extra/my-notes.md"),
        "User personal notes",
    );
    write(
        f.skills.join("temp-modified/SKILL.md"),
        "User customized entrypoint",
    );

    for name in ["temp-unmodified", "temp-with-extra", "temp-modified"] {
        fs::remove_dir_all(f.source.join("skills").join(name)).unwrap();
    }

    let output = success(f.update_with_skills_dir(&[], &[]));
    assert!(output.contains("Eski skill dosyası kaldırıldı:"));
    assert!(output.contains("Değiştirilmiş veya sahipliği doğrulanamayan dosya korundu:"));

    assert!(!f.skills.join("temp-unmodified").exists());
    assert!(!f.skills.join("temp-with-extra/SKILL.md").exists());
    assert!(
        !f.skills
            .join("temp-with-extra/.clean-skillcraft-source.json")
            .exists()
    );
    assert_eq!(
        fs::read(f.skills.join("temp-with-extra/my-notes.md")).unwrap(),
        b"User personal notes"
    );
    assert_eq!(
        fs::read(f.skills.join("temp-modified/SKILL.md")).unwrap(),
        b"User customized entrypoint"
    );
    assert_eq!(
        fs::read(f.skills.join("temp-modified/guide.md")).unwrap(),
        b"Support guide"
    );
}

#[test]
fn legacy_json_retires_unreceipted_skills_and_leaves_unrelated_skills_untouched() {
    let f = Fixture::new();
    let old_skill = b"---\nname: old-clean-skill\n---\nOld version";
    write(f.skills.join("old-clean-skill/SKILL.md"), old_skill);
    write(
        f.source.join("skills/legacy.json"),
        serde_json::to_vec_pretty(&json!({
            "source": "saadettinBerber/clean-skillcraft",
            "skills": {
                "old-clean-skill": {
                    "SKILL.md": [sha256_hex(old_skill)]
                }
            }
        }))
        .unwrap(),
    );

    let other_skill = b"---\nname: other-tool-skill\n---\nThird-party instructions";
    write(f.skills.join("other-tool-skill/SKILL.md"), other_skill);
    write(
        f.skills.join("other-tool-skill/.other-source.json"),
        serde_json::to_vec_pretty(&json!({
            "source": "example/other-tool",
            "skill": "other-tool-skill",
            "files": { "SKILL.md": [sha256_hex(other_skill)] }
        }))
        .unwrap(),
    );
    write(f.skills.join("unrelated/SKILL.md"), "Another package");

    #[cfg(unix)]
    {
        let symlink_target = f.source.join("skills/retired-link");
        std::os::unix::fs::symlink(&symlink_target, f.skills.join("retired-link")).unwrap();
        write(
            f.source.join("skills/legacy.json"),
            serde_json::to_vec_pretty(&json!({
                "source": "saadettinBerber/clean-skillcraft",
                "skills": {
                    "old-clean-skill": { "SKILL.md": [sha256_hex(old_skill)] },
                    "retired-link": { "SKILL.md": [sha256_hex(b"unused")] }
                }
            }))
            .unwrap(),
        );
    }

    success(f.update_with_skills_dir(&[], &[]));
    assert!(!f.skills.join("old-clean-skill").exists());
    #[cfg(unix)]
    assert!(fs::symlink_metadata(f.skills.join("retired-link")).is_err());

    assert_eq!(
        fs::read(f.skills.join("other-tool-skill/SKILL.md")).unwrap(),
        other_skill
    );
    assert!(
        f.skills
            .join("other-tool-skill/.other-source.json")
            .is_file()
    );
    assert_eq!(
        fs::read(f.skills.join("unrelated/SKILL.md")).unwrap(),
        b"Another package"
    );
}

#[test]
fn discovers_global_and_project_local_roots_and_migrates_retired_only_root() {
    let f = Fixture::new();
    let codex_home = f.directory.path().join("codex");
    let claude_dir = f.directory.path().join("claude");
    let global_agents = f.home.join(".agents/skills");
    let project_dir = f.directory.path().join("my-project");
    let project_skills = project_dir.join(".agents/skills");
    let retired_only_root = claude_dir.join("skills");

    // Global ~/.agents/skills has an active skill
    write(
        global_agents.join("rust-developer/SKILL.md"),
        fs::read(f.source.join("skills/rust-developer/SKILL.md")).unwrap(),
    );
    // Project-local .agents/skills has an active skill
    write(
        project_skills.join("codebase-research/SKILL.md"),
        fs::read(f.source.join("skills/codebase-research/SKILL.md")).unwrap(),
    );
    // ~/.claude/skills has ONLY a retired clean-skillcraft skill
    let retired_skill = b"Retired skill only";
    write(
        retired_only_root.join("retired-only/SKILL.md"),
        retired_skill,
    );
    write(
        retired_only_root.join("retired-only/.clean-skillcraft-source.json"),
        serde_json::to_vec_pretty(&json!({
            "source": "saadettinBerber/clean-skillcraft",
            "skill": "retired-only",
            "files": { "SKILL.md": [sha256_hex(retired_skill)] }
        }))
        .unwrap(),
    );
    // Empty codex root must remain untouched
    fs::create_dir_all(codex_home.join("skills")).unwrap();

    let mut command = f.update_command();
    command
        .current_dir(&project_dir)
        .env("CODEX_HOME", &codex_home)
        .env("CLAUDE_CONFIG_DIR", &claude_dir);
    success(command.output().unwrap());

    assert!(global_agents.join("java-developer/SKILL.md").is_file());
    assert!(project_skills.join("java-developer/SKILL.md").is_file());
    assert!(!retired_only_root.join("retired-only").exists());
    assert!(retired_only_root.join("java-developer/SKILL.md").is_file());
    assert!(!codex_home.join("skills/java-developer").exists());
}
