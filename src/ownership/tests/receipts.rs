use super::{ENTRY, Installation, Mode, OLD_VERSION, RECEIPT, SUPPORT};
use crate::ownership::{
    Conflict,
    receipt::{InvalidReceipt, ReceiptError},
};
use ReceiptError::{MissingEntry, WrongSkill};
use serde_json::{Value, json};
use std::error::Error;
use std::{fs, path::Path};

#[test]
fn discovery_reports_a_malformed_receipt_even_when_it_is_the_only_installation() {
    let installed = Installation::with_receipt(b"{broken");

    installed.assert_malformed_json(Mode::Discover);
}

#[test]
fn a_matching_skill_cannot_hide_a_malformed_receipt_during_discovery() {
    let installed = Installation::with_receipt(b"{broken");
    installed.add_matching_skill();

    installed.assert_malformed_json(Mode::Discover);
    installed.assert_no_matching_receipt();
}

#[test]
fn install_reports_a_malformed_receipt_without_writing() {
    let installed = Installation::with_receipt(b"{broken");

    installed.assert_malformed_json(Mode::Install);
}

#[test]
fn force_cannot_bypass_a_malformed_receipt() {
    let installed = Installation::with_receipt(b"{broken");

    installed.assert_malformed_json(Mode::Force);
}

#[test]
fn discovery_rejects_a_receipt_without_an_entry_digest() {
    let installed = Installation::with_receipt_field("files", json!({}));

    let error = installed.invalid_receipt(Mode::Discover);

    let missing = matches!(cause(&error), MissingEntry);
    assert!(missing, "{error}");
}

#[test]
fn discovery_rejects_our_receipt_for_a_different_skill() {
    let installed = Installation::with_receipt_field("skill", json!("simple"));

    let error = installed.invalid_receipt(Mode::Discover);

    let wrong = matches!(cause(&error), WrongSkill(id) if id.to_string() == "simple");
    assert!(wrong, "{error}");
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

fn cause(error: &InvalidReceipt) -> &ReceiptError {
    let source = error.source().expect("missing cause for invalid receipt");
    source.downcast_ref().expect("expected receipt error")
}

fn assert_unknown_owner(error: &Conflict, target: &Path) {
    let refused = matches!(error, Conflict::UnknownOwner(path) if path == target);
    assert!(refused, "{error}");
    assert!(error.to_string().contains(super::SKILL));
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
        let error = self.rejected(mode).downcast::<Conflict>().unwrap();
        let target = self.root().canonicalize().unwrap().join(super::SKILL);
        assert_unknown_owner(&error, &target);
    }

    fn assert_malformed_json(&self, mode: Mode) {
        let error = self.invalid_receipt(mode);
        let syntax = matches!(cause(&error), ReceiptError::Json(json) if json.is_syntax());
        assert!(syntax, "{error}");
    }

    fn invalid_receipt(&self, mode: Mode) -> InvalidReceipt {
        let error = self.rejected(mode).downcast::<InvalidReceipt>().unwrap();
        self.assert_receipt_path(&error);
        *error
    }

    fn rejected(&self, mode: Mode) -> Box<dyn Error> {
        let original = self.read(RECEIPT);
        let failure = self.plan(mode).and_then(|plan| plan.apply().map(drop));
        self.assert_untouched(&original);
        failure.expect_err("accepted an invalid or foreign receipt")
    }

    fn assert_receipt_path(&self, error: &InvalidReceipt) {
        let path = self.path(RECEIPT).canonicalize().unwrap();
        assert_eq!(error.path, path);
        let expected = path.display().to_string();
        assert!(error.to_string().contains(&expected), "{error}");
    }

    fn assert_untouched(&self, original: &[u8]) {
        assert_eq!(self.read(RECEIPT), original);
        assert_eq!(self.read(ENTRY), OLD_VERSION);
        assert!(!self.path(SUPPORT).exists());
        assert!(!self.root().join("simple").exists());
    }
}
