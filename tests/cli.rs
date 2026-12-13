use serde_json::Value;
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

fn run_bin(directory: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_clean-skillcraft"))
        .current_dir(directory)
        .env_clear()
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn help_and_version_work_outside_repository() {
    let temp = tempfile::tempdir().unwrap();
    let help = run_bin(temp.path(), &["--help"]);
    assert!(help.status.success());
    let help_out = String::from_utf8_lossy(&help.stdout);
    assert!(help_out.contains("generate"));
    assert!(help_out.contains("install"));
    assert!(help_out.contains("update"));

    let version = run_bin(temp.path(), &["--version"]);
    assert!(version.status.success());
    assert!(String::from_utf8_lossy(&version.stdout).contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn generate_check_succeeds_and_invalid_arguments_fail_without_writing() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let check = run_bin(manifest_dir, &["generate", "--check"]);
    assert!(
        check.status.success(),
        "{}",
        String::from_utf8_lossy(&check.stderr)
    );

    let temp = tempfile::tempdir().unwrap();
    for args in [
        vec![],
        vec!["generate", "--unknown"],
        vec!["install", "--unknown"],
        vec!["update", "--unknown"],
        vec!["unknown"],
    ] {
        assert!(
            !run_bin(temp.path(), &args).status.success(),
            "unexpected success: {args:?}"
        );
    }
    assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 0);
}

fn assert_installed_skills(skills_dir: &Path) {
    assert_eq!(fs::read_dir(skills_dir).unwrap().count(), 35);
    for language in ["java", "rust"] {
        let agent = format!("{language}-next-step/agents/openai.yaml");
        assert!(skills_dir.join(agent).is_file());
    }
    for name in [
        "rust-developer",
        "clean-code-principles",
        "clean-code-production-refactoring",
        "clean-code-test-refactoring",
        "skill-crafting",
        "simple",
        "readable",
        "basic-make-notes",
        "turkish-writing",
        "markdown-page",
        "generate-markdown",
        "generate-markdown-with-review",
        "visual-verification",
        "verified-notes",
        "verified-notes-reviewer",
    ] {
        let directory = skills_dir.join(name);
        let installed = fs::read_to_string(directory.join("SKILL.md")).unwrap();
        assert!(
            installed
                .lines()
                .any(|line| line == format!("name: {name}"))
        );
        let source = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("skills")
            .join(name);
        assert_eq!(
            installed,
            fs::read_to_string(source.join("SKILL.md")).unwrap()
        );
        let receipt_path = directory.join(".clean-skillcraft-source.json");
        let receipt: Value = serde_json::from_slice(&fs::read(receipt_path).unwrap()).unwrap();
        assert_eq!(receipt["source"], "saadettinBerber/clean-skillcraft");
        assert_eq!(receipt["skill"], name);
    }
}

#[test]
fn install_creates_all_skills_with_receipts_and_is_idempotent() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let target_root = tempfile::tempdir().unwrap();
    let skills_dir = target_root.path().join("skills");

    let first = run_bin(
        manifest_dir,
        &["install", "--skills-dir", skills_dir.to_str().unwrap()],
    );
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );

    assert_installed_skills(&skills_dir);

    let second = run_bin(
        manifest_dir,
        &["install", "--skills-dir", skills_dir.to_str().unwrap()],
    );
    assert!(second.status.success());
    let out = String::from_utf8_lossy(&second.stdout);
    assert!(out.contains("Skill rust-developer: güncel"));
}

#[test]
fn install_force_adopts_existing_directory_while_preserving_local_files() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let temp = tempfile::tempdir().unwrap();
    let skills_dir = temp.path().join("skills");
    let existing_dir = skills_dir.join("rust-developer");
    fs::create_dir_all(&existing_dir).unwrap();

    fs::write(
        existing_dir.join("SKILL.md"),
        b"---\nname: rust-developer\n---\nOld version\n",
    )
    .unwrap();
    fs::write(existing_dir.join("local-note.md"), b"User local note").unwrap();

    let without_force = run_bin(
        manifest_dir,
        &["install", "--skills-dir", skills_dir.to_str().unwrap()],
    );
    assert!(!without_force.status.success());

    let output = run_bin(
        manifest_dir,
        &[
            "install",
            "--skills-dir",
            skills_dir.to_str().unwrap(),
            "--force",
        ],
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(existing_dir.join(".clean-skillcraft-source.json").is_file());
    assert_eq!(
        fs::read(existing_dir.join("local-note.md")).unwrap(),
        b"User local note"
    );
    assert_eq!(
        fs::read(existing_dir.join("SKILL.md")).unwrap(),
        fs::read(manifest_dir.join("skills/rust-developer/SKILL.md")).unwrap()
    );
}

#[test]
fn refuses_to_overwrite_unverified_existing_skill_directory() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let temp = tempfile::tempdir().unwrap();
    let skills_dir = temp.path().join("skills");
    let existing_dir = skills_dir.join("rust-developer");
    fs::create_dir_all(&existing_dir).unwrap();
    fs::write(
        existing_dir.join("SKILL.md"),
        b"Unrelated third-party skill",
    )
    .unwrap();

    let output = run_bin(
        manifest_dir,
        &["install", "--skills-dir", skills_dir.to_str().unwrap()],
    );
    assert!(!output.status.success());
    assert_eq!(
        fs::read(existing_dir.join("SKILL.md")).unwrap(),
        b"Unrelated third-party skill"
    );
    assert!(!existing_dir.join(".clean-skillcraft-source.json").exists());
}
