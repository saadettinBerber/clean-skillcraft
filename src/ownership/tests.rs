use crate::{
    Result,
    install::{self, Mode},
};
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

    installed.assert_blocked(SUPPORT);
    assert_eq!(installed.read(ENTRY), OLD_VERSION);
}

#[test]
fn local_edits_to_a_managed_file_block_replacement() {
    let installed = Installation::previous_version();
    installed.write(ENTRY, b"customized instructions");

    installed.assert_blocked(ENTRY);
    assert!(!installed.path(SUPPORT).exists());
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
    installed.customize();

    installed.force_install().unwrap();

    installed.assert_forced();
}

#[test]
fn removing_obsolete_support_files_preserves_user_changes() {
    let installed = Installation::previous_version();
    installed.add_obsolete_files();

    installed.install().unwrap();

    installed.assert_cleanup();
}

#[test]
fn discovery_skips_unmanaged_namesakes_without_blocking_owned_roots() {
    let owned = Installation::previous_version();
    let unrelated = Installation::unmanaged();
    owned.discover_with(&unrelated).unwrap();
    owned.assert_only_owned_root_updated(&unrelated);
}

#[test]
fn discovery_rejects_conflicts_inside_an_owned_root() {
    let owned = Installation::previous_version();
    owned.write(ENTRY, b"customized instructions");
    assert_conflict(owned.discover_with(&Installation::unmanaged()), ENTRY);
    assert_eq!(owned.read(ENTRY), b"customized instructions");
}

#[test]
fn editing_a_previously_current_file_invalidates_the_plan() {
    let (installed, plan) = Installation::current();

    installed.write(ENTRY, b"concurrent edit");

    assert_invalid(plan, ENTRY);
    assert_eq!(installed.read(ENTRY), b"concurrent edit");
}

#[test]
fn deleting_a_previously_current_file_invalidates_the_plan() {
    let (installed, plan) = Installation::current();

    fs::remove_file(installed.path(SUPPORT)).unwrap();

    assert_invalid(plan, "openai.yaml");
    assert!(!installed.path(SUPPORT).exists());
}

#[test]
fn changing_an_unchanged_receipt_invalidates_the_plan() {
    let (installed, plan) = Installation::current();

    installed.write(RECEIPT, b"updated concurrently");

    assert_invalid(plan, RECEIPT);
    assert_eq!(installed.read(RECEIPT), b"updated concurrently");
}

fn assert_invalid(plan: install::Plan, filename: &str) {
    assert_conflict(plan.check(), filename);
    assert_conflict(plan.apply().map(drop), filename);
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
        installed.write(ENTRY, OLD_VERSION);
        installed.write(RECEIPT, &Self::initial_receipt());
        installed
    }

    fn initial_receipt() -> Vec<u8> {
        let source = "saadettinBerber/clean-skillcraft";
        let files = json!({ ENTRY: [digest(OLD_VERSION)] });
        serde_json::to_vec(&json!({"source": source, "skill": SKILL, "files": files})).unwrap()
    }

    fn current() -> (Self, install::Plan) {
        let installed = Self::previous_version();
        installed.install().unwrap();
        let plan = installed.plan(Mode::Install).unwrap();
        (installed, plan)
    }

    fn assert_blocked(&self, path: &str) {
        let before = (self.read(path), self.read(RECEIPT));
        let filename = Path::new(path).file_name().unwrap().to_str().unwrap();
        assert_conflict(self.install(), filename);
        assert_eq!((self.read(path), self.read(RECEIPT)), before);
    }

    fn customize(&self) {
        self.write(ENTRY, b"customized instructions");
        self.write(SUPPORT, b"personal agent configuration");
        self.write("notes.md", b"personal notes");
    }

    fn assert_forced(&self) {
        self.assert_current(ENTRY);
        self.assert_current(SUPPORT);
        assert_eq!(self.read("notes.md"), b"personal notes");
        assert!(self.receipt()["files"].get("notes.md").is_none());
    }

    fn add_obsolete_files(&self) {
        self.add_managed_file("old.md", b"old guide");
        self.add_managed_file("local.md", b"old guide");
        self.write("local.md", b"local changes");
    }

    fn assert_cleanup(&self) {
        assert!(!self.path("old.md").exists());
        assert_eq!(self.read("local.md"), b"local changes");
        self.assert_retained();
    }

    fn assert_retained(&self) {
        let files = &self.receipt()["files"];
        assert!(files.get("old.md").is_none());
        assert_eq!(files["local.md"], json!([digest(b"old guide")]));
    }

    fn unmanaged() -> Self {
        let installation = Self(tempfile::tempdir().unwrap());
        installation.write(ENTRY, b"another package");
        installation
    }

    fn discover_with(&self, other: &Self) -> Result<()> {
        let roots = [other.root(), self.root()];
        Self::plan_roots(&roots, Mode::Discover)?.apply().map(drop)
    }

    fn assert_only_owned_root_updated(&self, other: &Self) {
        self.assert_current(ENTRY);
        assert_eq!(other.read(ENTRY), b"another package");
        assert!(!other.path(RECEIPT).exists());
        assert!(!other.root().join("simple").exists());
    }

    fn root(&self) -> PathBuf {
        self.0.path().to_owned()
    }

    fn plan(&self, mode: Mode) -> Result<install::Plan> {
        Self::plan_roots(&[self.root()], mode)
    }

    fn plan_roots(roots: &[PathBuf], mode: Mode) -> Result<install::Plan> {
        let source = Path::new(env!("CARGO_MANIFEST_DIR"));
        let source = crate::source::SourceRepository::open(Some(source))?;
        install::plan(&source, roots, mode)
    }

    fn install(&self) -> Result<()> {
        self.plan(Mode::Install)?.apply().map(drop)
    }

    fn force_install(&self) -> Result<()> {
        self.plan(Mode::Force)?.apply().map(drop)
    }

    fn add_managed_file(&self, relative: &str, contents: &[u8]) {
        self.write(relative, contents);
        let mut receipt = self.receipt();
        receipt["files"][relative] = json!([digest(contents)]);
        self.write(RECEIPT, &serde_json::to_vec(&receipt).unwrap());
    }

    fn assert_current(&self, relative: &str) {
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("skills");
        let expected = fs::read(source.join(SKILL).join(relative)).unwrap();
        assert_eq!(self.read(relative), expected, "{relative}");
        self.assert_recorded(relative, &expected);
    }

    fn assert_recorded(&self, relative: &str, bytes: &[u8]) {
        assert_eq!(self.receipt()["files"][relative], json!([digest(bytes)]));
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
