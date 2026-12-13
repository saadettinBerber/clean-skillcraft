#[path = "../../../tests/fixtures/checkout.rs"]
mod checkout;

use super::{Conflict, ENTRY, Mode, RECEIPT, Result, SKILL, install};
use crate::source::SourceRepository;
use std::{
    fs,
    os::unix::fs::symlink,
    path::{Path, PathBuf},
};
use tempfile::{TempDir, tempdir};

#[test]
fn force_refuses_a_skill_link_to_an_unrelated_directory() {
    let (fixture, foreign) = Checkout::with_foreign_link();

    let result = fixture.force_install();

    fixture.assert_rejected(result);
    fixture.assert_untouched(&foreign, b"local instructions");
}

#[test]
fn force_keeps_a_link_to_the_same_source_skill_read_only() {
    let fixture = Checkout::new();
    let source = fixture.link_source_skill();

    fixture.force_install().unwrap();

    fixture.assert_untouched(&source, &super::packaged(ENTRY));
}

struct Checkout(TempDir);

impl Checkout {
    fn with_foreign_link() -> (Self, PathBuf) {
        let fixture = Self::new();
        let foreign = fixture.link_foreign_directory();
        (fixture, foreign)
    }

    fn new() -> Self {
        let fixture = Self(tempdir().unwrap());
        checkout::copy_checkout(&fixture.source());
        fs::create_dir(fixture.root()).unwrap();
        fixture
    }

    fn source(&self) -> PathBuf {
        self.0.path().join("checkout")
    }

    fn root(&self) -> PathBuf {
        self.0.path().canonicalize().unwrap().join("skills")
    }

    fn link(&self) -> PathBuf {
        self.root().join(SKILL)
    }

    fn link_foreign_directory(&self) -> PathBuf {
        let foreign = self.0.path().join("other project");
        fs::create_dir(&foreign).unwrap();
        fs::write(foreign.join(ENTRY), b"local instructions").unwrap();
        self.link_to(foreign)
    }

    fn link_source_skill(&self) -> PathBuf {
        self.link_to(self.source().join("skills").join(SKILL))
    }

    fn link_to(&self, target: PathBuf) -> PathBuf {
        symlink(&target, self.link()).unwrap();
        target
    }

    fn force_install(&self) -> Result<()> {
        let source = SourceRepository::open(Some(&self.source()))?;
        let plan = install::plan(&source, &[self.root()], Mode::Force)?;
        plan.apply().map(drop)
    }

    fn assert_rejected(&self, result: Result<()>) {
        let error = result.expect_err("force accepted an unrelated skill link");
        let conflict = error.downcast_ref::<Conflict>();
        let refused = matches!(conflict, Some(Conflict::InvalidFile(p)) if *p == self.link());
        assert!(refused, "{error}");
    }

    fn assert_untouched(&self, target: &Path, expected: &[u8]) {
        assert_eq!(fs::read_link(self.link()).unwrap(), target);
        assert_eq!(fs::read(target.join(ENTRY)).unwrap(), expected);
        assert!(!target.join(RECEIPT).exists());
    }
}
