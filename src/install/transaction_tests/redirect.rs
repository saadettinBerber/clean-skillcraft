use super::{Installed, contents, skill_text};
use crate::ownership::Conflict;
use std::{fs, os::unix::fs::symlink, path::Path};

#[test]
fn rollback_spares_matching_files_and_empty_directories_under_a_redirected_skill() {
    let (other, before) = unrelated_directory();
    let (result, gamma) = fail_with_redirect(other.path());
    assert_eq!(contents(other.path()), before);
    assert_conflict(result, &gamma);
}

fn unrelated_directory() -> (tempfile::TempDir, super::Contents) {
    let other = tempfile::tempdir().unwrap();
    seed_files(other.path());
    let before = contents(other.path());
    (other, before)
}

fn seed_files(other: &Path) {
    fs::write(other.join("note"), b"unrelated").unwrap();
    fs::create_dir(other.join("support")).unwrap();
    fs::write(other.join("SKILL.md"), skill_text("gamma", "new")).unwrap();
}

fn fail_with_redirect(other: &Path) -> (crate::Result<()>, std::path::PathBuf) {
    let fixture = Installed::original();
    let gamma = fixture.roots()[0].canonicalize().unwrap().join("gamma");
    let result = update_with_support(&fixture).commit(|| redirect(&gamma, other));
    (result, gamma)
}

fn update_with_support(fixture: &Installed) -> super::Plan {
    fs::create_dir_all(fixture.skill("gamma/support")).unwrap();
    fs::write(fixture.skill("gamma/support/guide.md"), b"guide").unwrap();
    fixture.update()
}

fn redirect(gamma: &Path, other: &Path) -> crate::Result<()> {
    fs::rename(gamma, gamma.with_file_name("moved"))?;
    symlink(other, gamma)?;
    Err("CLI install failed".into())
}

fn assert_conflict(result: crate::Result<()>, gamma: &Path) {
    let failure = result.unwrap_err().to_string();
    let expected = Conflict::Changed(gamma.to_owned()).to_string();
    assert!(failure.contains("CLI install failed"), "{failure}");
    assert!(failure.contains(&expected), "{failure}");
}
