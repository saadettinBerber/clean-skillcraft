use crate::{Result, install};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
};
use tempfile::TempDir;

const RECEIPT: &str = ".clean-skillcraft-source.json";
const SKILL: &str = "rust-next-step";
const ENTRY: &str = "SKILL.md";
const SUPPORT: &str = "agents/openai.yaml";
const OLD_VERSION: &[u8] = b"---\nname: rust-next-step\n---\nOlder version\n";

#[test]
fn new_package_file_cannot_claim_an_unmanaged_file() {
    let installed = Installation::previous_version();
    installed.write(SUPPORT, b"personal agent configuration");
    let original_receipt = installed.read(RECEIPT);

    let result = installed.install();

    assert_conflict(result, "openai.yaml");
    assert_eq!(installed.read(SUPPORT), b"personal agent configuration");
    assert_eq!(installed.read(ENTRY), OLD_VERSION);
    assert_eq!(installed.read(RECEIPT), original_receipt);
}

#[test]
fn local_edits_to_a_managed_file_block_replacement() {
    let installed = Installation::previous_version();
    installed.write(ENTRY, b"customized instructions");
    let original_receipt = installed.read(RECEIPT);

    let result = installed.install();

    assert_conflict(result, ENTRY);
    assert_eq!(installed.read(ENTRY), b"customized instructions");
    assert!(!installed.path(SUPPORT).exists());
    assert_eq!(installed.read(RECEIPT), original_receipt);
}

#[test]
fn unchanged_managed_file_upgrades_and_new_file_is_recorded() {
    let installed = Installation::previous_version();

    installed.install().unwrap();

    installed.assert_current(ENTRY);
    installed.assert_current(SUPPORT);
}

#[test]
fn force_replaces_conflicting_files_but_leaves_unrelated_notes_unmanaged() {
    let installed = Installation::previous_version();
    installed.write(ENTRY, b"customized instructions");
    installed.write(SUPPORT, b"personal agent configuration");
    installed.write("notes.md", b"personal notes");

    installed.force_install().unwrap();

    installed.assert_current(ENTRY);
    installed.assert_current(SUPPORT);
    assert_eq!(installed.read("notes.md"), b"personal notes");
    assert!(installed.receipt()["files"].get("notes.md").is_none());
}

#[test]
fn removing_obsolete_support_files_preserves_user_changes() {
    let installed = Installation::previous_version();
    installed.add_managed_file("old.md", b"old guide");
    installed.add_managed_file("local.md", b"old guide");
    installed.write("local.md", b"local changes");

    installed.install().unwrap();

    assert!(!installed.path("old.md").exists());
    assert_eq!(installed.read("local.md"), b"local changes");
    let files = &installed.receipt()["files"];
    assert!(files.get("old.md").is_none());
    assert_eq!(files["local.md"], json!([digest(b"old guide")]));
}

#[test]
fn editing_a_previously_current_file_invalidates_the_plan() {
    let installed = Installation::previous_version();
    installed.install().unwrap();
    let plan = installed.plan(false).unwrap();

    installed.write(ENTRY, b"concurrent edit");

    assert_conflict(plan.check(), ENTRY);
    assert_conflict(plan.apply(false), ENTRY);
    assert_eq!(installed.read(ENTRY), b"concurrent edit");
}

#[test]
fn deleting_a_previously_current_file_invalidates_the_plan() {
    let installed = Installation::previous_version();
    installed.install().unwrap();
    let plan = installed.plan(false).unwrap();

    fs::remove_file(installed.path(SUPPORT)).unwrap();

    assert_conflict(plan.check(), "openai.yaml");
    assert!(!installed.path(SUPPORT).exists());
}

#[test]
fn changing_an_unchanged_receipt_invalidates_the_plan() {
    let installed = Installation::previous_version();
    installed.install().unwrap();
    let plan = installed.plan(false).unwrap();

    installed.write(RECEIPT, b"updated concurrently");

    assert_conflict(plan.check(), RECEIPT);
    assert_eq!(installed.read(RECEIPT), b"updated concurrently");
}

fn assert_conflict(result: Result<()>, filename: &str) {
    let error = result.expect_err("conflict went undetected").to_string();
    assert!(error.contains(filename), "{filename} missing from {error}");
}

fn digest(data: &[u8]) -> String {
    Sha256::digest(data)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

struct Installation(TempDir);

impl Installation {
    fn previous_version() -> Self {
        let installed = Self(tempfile::tempdir().unwrap());
        let receipt = json!({
            "source": "saadettinBerber/clean-skillcraft",
            "skill": SKILL,
            "files": { ENTRY: [digest(OLD_VERSION)] }
        });
        installed.write(ENTRY, OLD_VERSION);
        installed.write(RECEIPT, &serde_json::to_vec(&receipt).unwrap());
        installed
    }

    fn plan(&self, force: bool) -> Result<install::Plan> {
        let source = Path::new(env!("CARGO_MANIFEST_DIR"));
        install::plan(source, &[self.0.path().to_owned()], false, force)
    }

    fn install(&self) -> Result<()> {
        self.plan(false)?.apply(false)
    }

    fn force_install(&self) -> Result<()> {
        self.plan(true)?.apply(false)
    }

    fn add_managed_file(&self, relative: &str, contents: &[u8]) {
        self.write(relative, contents);
        let mut receipt = self.receipt();
        receipt["files"][relative] = json!([digest(contents)]);
        self.write(RECEIPT, &serde_json::to_vec(&receipt).unwrap());
    }

    fn assert_current(&self, relative: &str) {
        let source = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("skills")
            .join(SKILL)
            .join(relative);
        let expected = fs::read(source).unwrap();
        assert_eq!(self.read(relative), expected, "{relative}");
        assert_eq!(
            self.receipt()["files"][relative],
            json!([digest(&expected)]),
            "{relative}"
        );
    }

    fn receipt(&self) -> Value {
        serde_json::from_slice(&self.read(RECEIPT)).unwrap()
    }

    fn path(&self, relative: &str) -> PathBuf {
        self.0.path().join(SKILL).join(relative)
    }

    fn read(&self, relative: &str) -> Vec<u8> {
        fs::read(self.path(relative)).unwrap()
    }

    fn write(&self, relative: &str, contents: &[u8]) {
        let path = self.path(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }
}
