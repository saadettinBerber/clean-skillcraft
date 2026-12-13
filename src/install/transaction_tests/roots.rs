use super::{Mode, Plan, SourceRepository, plan};
use crate::{Result, ownership::Conflict};
use std::{
    fs,
    path::{Path, PathBuf},
};
use tempfile::{TempDir, tempdir};

#[test]
fn missing_root_and_its_parents_are_created_only_on_apply() {
    let target = Target::new();
    let pending = target.pending();

    assert!(!target.new_parent().exists());
    target.apply_and_check(pending);
}

#[test]
fn a_later_root_conflict_leaves_the_first_root_and_parents_absent() {
    let target = Target::new();
    let other = target.conflicting_root();

    target.assert_plan_rejected(&other);

    assert!(!target.new_parent().exists());
}

#[test]
fn failed_publication_removes_new_ancestors_and_keeps_existing_parent() {
    let target = Target::new();
    let existing = target.existing_parent();

    target.assert_commit_failed(|| {});

    assert_eq!(fs::read_dir(existing).unwrap().count(), 0);
}

#[test]
fn rollback_leaves_a_user_file_created_in_the_new_root() {
    let target = Target::new();
    let note = target.root().join("note.md");

    target.assert_commit_failed(|| fs::write(&note, b"Keep me").unwrap());

    target.assert_only_note(&note);
}

struct Target(TempDir);

impl Target {
    fn new() -> Self {
        let target = Self(tempdir().unwrap());
        fs::create_dir(target.existing_parent()).unwrap();
        target
    }

    fn existing_parent(&self) -> PathBuf {
        self.0.path().join("existing")
    }

    fn new_parent(&self) -> PathBuf {
        self.existing_parent().join("not yet installed")
    }

    fn root(&self) -> PathBuf {
        self.new_parent().join("project/skills")
    }

    fn conflicting_root(&self) -> PathBuf {
        let root = self.0.path().join("other");
        fs::create_dir_all(root.join("simple")).unwrap();
        fs::write(root.join("simple/SKILL.md"), b"other package").unwrap();
        root
    }

    fn pending(&self) -> Plan {
        prepare(&[self.root()]).unwrap()
    }

    fn apply_and_check(&self, pending: Plan) {
        pending.apply().unwrap();
        assert!(self.root().join("simple/SKILL.md").is_file());
    }

    fn assert_plan_rejected(&self, other: &Path) {
        let result = prepare(&[self.root(), other.to_owned()]);
        let error = result.map(drop).unwrap_err();
        assert_unknown_owner(error.as_ref(), &other.join("simple"));
        assert_other_entry_preserved(other);
    }

    fn assert_commit_failed(&self, concurrent_action: impl FnOnce()) {
        let failure = || self.fail_after_install(concurrent_action);
        let error = self.pending().commit(failure).unwrap_err();
        assert_eq!(error.to_string(), "CLI failure");
    }

    fn fail_after_install(&self, concurrent_action: impl FnOnce()) -> Result<()> {
        assert!(self.root().join("simple/SKILL.md").is_file());
        concurrent_action();
        Err("CLI failure".into())
    }

    fn assert_only_note(&self, note: &Path) {
        assert_eq!(fs::read(note).unwrap(), b"Keep me");
        assert_eq!(fs::read_dir(self.root()).unwrap().count(), 1);
    }
}

fn assert_other_entry_preserved(other: &Path) {
    let entry = fs::read(other.join("simple/SKILL.md")).unwrap();
    assert_eq!(entry, b"other package");
}

fn prepare(roots: &[PathBuf]) -> Result<Plan> {
    let checkout = Path::new(env!("CARGO_MANIFEST_DIR"));
    let source = SourceRepository::open(Some(checkout))?;
    plan(&source, roots, Mode::Install)
}

fn assert_unknown_owner(error: &(dyn std::error::Error + 'static), directory: &Path) {
    let expected = directory.canonicalize().unwrap();
    let conflict = error.downcast_ref::<Conflict>();
    let unknown = matches!(conflict, Some(Conflict::UnknownOwner(path)) if *path == expected);
    assert!(unknown, "{error}");
}
