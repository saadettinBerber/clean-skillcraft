use super::{ENTRY, Installation, Mode, OLD_VERSION, RECEIPT, SUPPORT};
use serde_json::{Value, json};
use std::{fs, path::Path};

#[test]
fn discovery_reports_a_malformed_receipt_even_when_it_is_the_only_installation() {
    let installed = Installation::with_receipt(b"{broken");

    installed.assert_invalid_receipt(Mode::Discover);
}

#[test]
fn a_matching_skill_cannot_hide_a_malformed_receipt_during_discovery() {
    let installed = Installation::with_receipt(b"{broken");
    installed.add_matching_skill();

    installed.assert_invalid_receipt(Mode::Discover);
    installed.assert_no_matching_receipt();
}

#[test]
fn install_reports_a_malformed_receipt_without_writing() {
    let installed = Installation::with_receipt(b"{broken");

    installed.assert_invalid_receipt(Mode::Install);
}

#[test]
fn force_cannot_bypass_a_malformed_receipt() {
    let installed = Installation::with_receipt(b"{broken");

    installed.assert_invalid_receipt(Mode::Force);
}

#[test]
fn discovery_rejects_a_receipt_without_an_entry_digest() {
    let installed = Installation::with_receipt_field("files", json!({}));

    installed.assert_invalid_receipt(Mode::Discover);
}

#[test]
fn discovery_rejects_our_receipt_for_a_different_skill() {
    let installed = Installation::with_receipt_field("skill", json!("simple"));

    installed.assert_invalid_receipt(Mode::Discover);
}

#[test]
fn discovery_leaves_a_foreign_receipt_alone() {
    let installed = Installation::with_receipt_field("source", json!("example/other"));
    let original = installed.read(RECEIPT);

    installed.plan(Mode::Discover).unwrap().apply().unwrap();

    installed.assert_untouched(&original);
}

#[test]
fn an_explicit_target_cannot_replace_a_foreign_skill() {
    let installed = Installation::with_receipt_field("source", json!("example/other"));

    installed.assert_foreign_refused(Mode::Install);
    installed.assert_foreign_refused(Mode::Force);
}

impl Installation {
    fn with_receipt(bytes: &[u8]) -> Self {
        let installed = Self::previous_version();
        installed.write(RECEIPT, bytes);
        installed
    }

    fn with_receipt_field(key: &str, value: Value) -> Self {
        let mut receipt: Value = serde_json::from_slice(&Self::initial_receipt()).unwrap();
        receipt[key] = value;
        Self::with_receipt(&serde_json::to_vec(&receipt).unwrap())
    }

    fn assert_no_matching_receipt(&self) {
        let target = self.root().join("basic-make-notes");
        assert!(!target.join(RECEIPT).exists());
    }

    fn add_matching_skill(&self) {
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("skills/basic-make-notes");
        let target = self.root().join("basic-make-notes");
        fs::create_dir(&target).unwrap();
        fs::copy(source.join(ENTRY), target.join(ENTRY)).unwrap();
    }

    fn assert_foreign_refused(&self, mode: Mode) {
        let original = self.read(RECEIPT);
        let failure = self.plan(mode).and_then(|plan| plan.apply().map(drop));
        super::assert_conflict(failure, super::SKILL);
        self.assert_untouched(&original);
    }

    fn assert_invalid_receipt(&self, mode: Mode) {
        let original = self.read(RECEIPT);
        let failure = self.plan(mode).and_then(|plan| plan.apply().map(drop));
        self.assert_receipt_path(&failure.unwrap_err().to_string());
        self.assert_untouched(&original);
    }

    fn assert_receipt_path(&self, error: &str) {
        let path = self.path(RECEIPT).canonicalize().unwrap();
        let expected = path.display().to_string();
        assert!(error.contains(&expected), "expected {expected} in {error}");
    }

    fn assert_untouched(&self, original: &[u8]) {
        assert_eq!(self.read(RECEIPT), original);
        assert_eq!(self.read(ENTRY), OLD_VERSION);
        assert!(!self.path(SUPPORT).exists());
        assert!(!self.root().join("simple").exists());
    }
}
