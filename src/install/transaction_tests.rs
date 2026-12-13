use super::{Mode, Plan, plan};
use crate::checkout::copy_checkout;
use crate::source::SourceRepository;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

type Contents = BTreeMap<PathBuf, Option<Vec<u8>>>;

#[test]
fn late_destination_conflict_restores_the_previous_installation() {
    let fixture = Installed::with_nested_root();
    let original = fixture.contents();
    fixture.assert_late_conflict();
    assert_eq!(fixture.contents(), original);
}

#[test]
fn failed_cli_commit_restores_updated_new_and_retired_skills_across_roots() {
    let fixture = Installed::original();
    let original = fixture.contents();
    fixture.assert_commit_failure();
    assert_eq!(fixture.contents(), original);
}

#[test]
fn rollback_keeps_concurrent_edits_and_reports_the_backup_of_the_original() {
    let fixture = Installed::original();
    let entry = fixture.roots()[0].join("alpha/SKILL.md");
    let backup = fixture.fail_after_user_edit(&entry);
    assert_edit_and_backup(&entry, &backup);
}

fn assert_edit_and_backup(entry: &Path, backup: &Path) {
    assert_eq!(fs::read(entry).unwrap(), b"Concurrent edit");
    let saved = fs::read_to_string(backup).unwrap();
    assert_eq!(saved, skill_text("alpha", "original"));
}

struct Installed(tempfile::TempDir);

impl Installed {
    fn with_nested_root() -> Self {
        let fixture = Self::original();
        let nested = fixture.roots()[0].join("alpha");
        drop(crate::locking::lock(nested).unwrap());
        fixture
    }

    fn original() -> Self {
        let fixture = Self(tempfile::tempdir().unwrap());
        copy_checkout(&fixture.source());
        fixture.install_original();
        fixture
    }

    fn install_original(&self) {
        self.write_skill("alpha", "original");
        self.write_skill("beta", "original");
        self.plan(&self.roots()).apply().unwrap();
    }

    fn assert_late_conflict(&self) {
        self.write_skill("alpha", "new");
        fs::write(self.skill("alpha/beta"), "new support file").unwrap();
        let failure = self.nested_update().apply().map(drop).unwrap_err();
        assert!(failure.to_string().contains("beta"), "{failure}");
    }

    fn nested_update(&self) -> Plan {
        let [root, _] = self.roots();
        let nested_root = root.join("alpha");
        self.plan(&[root, nested_root])
    }

    fn fail_after_user_edit(&self, entry: &Path) -> PathBuf {
        let commit = || edit_before_failure(entry);
        let error = self.update().commit(commit).unwrap_err();
        let report = error.to_string();
        report.split_once("yedek: ").unwrap().1.into()
    }

    fn assert_commit_failure(&self) {
        let commit = || self.fail_after_cleanup();
        let failure = self.update().commit(commit).unwrap_err();
        assert_eq!(failure.to_string(), "CLI install failed");
    }

    fn update(&self) -> Plan {
        self.write_skill("alpha", "new");
        self.write_skill("gamma", "new");
        fs::remove_dir_all(self.skill("beta")).unwrap();
        self.plan(&self.roots())
    }

    fn fail_after_cleanup(&self) -> crate::Result<()> {
        for root in self.roots() {
            assert_published(&root);
        }
        Err("CLI install failed".into())
    }

    fn plan(&self, roots: &[PathBuf]) -> Plan {
        let source = SourceRepository::open(Some(&self.source())).unwrap();
        plan(&source, roots, Mode::Install).unwrap()
    }

    fn source(&self) -> PathBuf {
        self.0.path().join("source")
    }

    fn roots(&self) -> [PathBuf; 2] {
        ["first", "second"].map(|root| self.0.path().join(root))
    }

    fn skill(&self, name: &str) -> PathBuf {
        self.source().join("skills").join(name)
    }

    fn contents(&self) -> [Contents; 2] {
        self.roots().map(|root| contents(&root))
    }

    fn write_skill(&self, name: &str, version: &str) {
        let path = self.skill(name);
        fs::create_dir_all(&path).unwrap();
        fs::write(path.join("SKILL.md"), skill_text(name, version)).unwrap();
    }
}

fn edit_before_failure(entry: &Path) -> crate::Result<()> {
    fs::write(entry, b"Concurrent edit")?;
    Err("CLI install failed".into())
}

fn skill_text(name: &str, version: &str) -> String {
    format!("---\nname: {name}\n---\n{version}\n")
}

fn assert_published(root: &Path) {
    let entry = fs::read_to_string(root.join("alpha/SKILL.md")).unwrap();
    assert_eq!(entry, skill_text("alpha", "new"));
    assert!(root.join("gamma/SKILL.md").is_file());
    assert!(!root.join("beta").exists());
}

fn contents(root: &Path) -> Contents {
    let mut entries = Contents::new();
    collect(root, &mut entries);
    entries
}

fn collect(directory: &Path, files: &mut Contents) {
    for entry in fs::read_dir(directory).unwrap() {
        record(entry.unwrap().path(), files);
    }
}

fn record(path: PathBuf, files: &mut Contents) {
    if path.is_dir() {
        collect(&path, files);
    }
    files.insert(path.clone(), read_file(path));
}

fn read_file(path: PathBuf) -> Option<Vec<u8>> {
    path.is_file().then(|| fs::read(path).unwrap())
}

#[test]
fn rollback_of_new_skill_preserves_edits_but_removes_unchanged_files() {
    let fixture = Installed::original();
    let path = fixture.roots()[0].join("gamma");
    fixture.abort_new_install(&path);
    assert_new_edit_survived(&path);
}

impl Installed {
    fn abort_new_install(&self, target: &Path) {
        self.write_skill("gamma", "new");
        fs::write(self.skill("gamma/guide.md"), "package file").unwrap();
        let edit = || edit_before_failure(&target.join("SKILL.md"));
        self.update().commit(edit).unwrap_err();
    }
}

fn assert_new_edit_survived(target: &Path) {
    let contents = fs::read(target.join("SKILL.md")).unwrap();
    assert_eq!(contents, b"Concurrent edit");
    assert!(!target.join("guide.md").exists());
    assert!(!target.join(crate::ownership::RECEIPT).exists());
}

#[cfg(unix)]
mod redirect;
mod retirement;
mod roots;

mod identity;

#[cfg(unix)]
mod permissions;

#[cfg(unix)]
mod limits;
