use super::{COMPLETE, assert_installed_skill, shared_root_plan};
use crate::{
    Result,
    locking::{LockedRoot, lock},
    ownership::Conflict,
    update::{Binary, Status},
};
use std::{fs, path::Path};
use tempfile::tempdir;

#[test]
fn replacing_a_shared_root_aborts_before_skill_publication() {
    let temp = tempdir().unwrap();
    let locked = lock_cargo_root(temp.path());
    let plan = shared_root_plan(locked.path());

    assert_shared_root_rejected(locked, plan);
}

fn lock_cargo_root(parent: &Path) -> LockedRoot {
    let root = parent.join("installation");
    fs::create_dir(&root).unwrap();
    lock(root.canonicalize().unwrap()).unwrap()
}

fn replace_root(root: &Path) {
    fs::rename(root, root.with_file_name("original")).unwrap();
    fs::create_dir(root).unwrap();
}

fn assert_shared_root_rejected(locked: LockedRoot, plan: crate::install::Plan) {
    replace_root(locked.path());
    let result = plan.apply_update(&locked, || panic!("unexpected publication"));
    assert_root_conflict(result.map(drop), locked.path());
    assert_eq!(fs::read_dir(locked.path()).unwrap().count(), 0);
}

#[test]
fn losing_the_cargo_root_during_publication_rolls_back_separate_skills() {
    let temp = tempdir().unwrap();
    let locked = lock_cargo_root(temp.path());
    let skills = temp.path().join("skills");

    assert_rollback(&locked, &skills);
}

fn assert_rollback(locked: &LockedRoot, skills: &Path) {
    let finish = || replace_during_publication(locked, skills);
    let result = shared_root_plan(skills).apply_update(locked, finish);
    assert_root_conflict(result.map(drop), locked.path());
    assert!(!skills.join("simple").try_exists().unwrap());
}

fn replace_during_publication(locked: &LockedRoot, skills: &Path) -> Result<()> {
    assert_installed_skill(skills);
    replace_root(locked.path());
    let cli = Binary { root: locked, source: skills };
    verify_identical_cli(&cli)
}

fn verify_identical_cli(cli: &Binary<'_>) -> Result<()> {
    let path = write_matching_cli(cli.installed());
    let result = cli.apply(&Status::Current(COMPLETE.to_vec()), &path);
    assert_eq!(fs::read(path).unwrap(), COMPLETE);
    result
}

fn write_matching_cli(path: std::path::PathBuf) -> std::path::PathBuf {
    fs::create_dir(path.parent().unwrap()).unwrap();
    publish_executable(&path).unwrap();
    path
}

fn assert_root_conflict(result: Result<()>, path: &Path) {
    let failure = result.unwrap_err();
    let expected = Conflict::Changed(path.to_owned());
    assert_eq!(failure.downcast_ref(), Some(&expected), "{failure}");
}

#[cfg(unix)]
#[test]
fn a_link_back_to_the_locked_directory_does_not_authorize_publication() {
    let temp = tempdir().unwrap();
    let locked = lock_cargo_root(temp.path());
    let plan = shared_root_plan(&temp.path().join("skills"));

    assert_link_rejected(&locked, plan);
}

#[cfg(unix)]
fn assert_link_rejected(locked: &LockedRoot, plan: crate::install::Plan) {
    link_original_root(locked.path());
    let result = plan.apply_update(locked, || Ok(()));
    assert_root_conflict(result.map(drop), locked.path());
}

#[cfg(unix)]
fn link_original_root(path: &Path) {
    let moved = path.with_file_name("moved");
    fs::rename(path, &moved).unwrap();
    std::os::unix::fs::symlink(moved, path).unwrap();
}

#[test]
fn returning_the_same_bin_under_a_different_root_cannot_confirm_installation() {
    let temp = tempdir().unwrap();
    let locked = lock_cargo_root(temp.path());

    let result = install_into_changed_root(&locked, Ok(()));

    assert_root_conflict(result, locked.path());
}

#[test]
fn failed_install_never_removes_the_binary_from_a_different_root() {
    let temp = tempdir().unwrap();
    let locked = lock_cargo_root(temp.path());

    assert_failed_install_preserved(&locked);
}

fn assert_failed_install_preserved(root: &LockedRoot) {
    let result = install_into_changed_root(root, Err("install failed".into()));
    let message = result.unwrap_err().to_string();
    assert_failure_message(root.path(), &message);
    assert_eq!(fs::read(root.path().join("bin/tool")).unwrap(), COMPLETE);
}

fn assert_failure_message(root: &Path, message: &str) {
    let conflict = Conflict::Changed(root.to_owned());
    assert!(message.contains("install failed"), "{message}");
    assert!(message.contains(&conflict.to_string()), "{message}");
}

fn install_into_changed_root(root: &LockedRoot, outcome: Result<()>) -> Result<()> {
    let path = &root.path().join("bin/tool");
    let target = super::Target { root, path };
    target.replace(COMPLETE, || return_bin(root.path()).and(outcome))
}

fn return_bin(root: &Path) -> Result<()> {
    replace_root(root);
    let moved = root.with_file_name("original");
    fs::rename(moved.join("bin"), root.join("bin"))?;
    publish_executable(&root.join("bin/tool"))
}

fn publish_executable(path: &Path) -> Result<()> {
    fs::write(path, COMPLETE)?;
    #[cfg(unix)]
    super::permissions::set_mode(path, 0o755);
    Ok(())
}

#[test]
fn displaced_backup_survives_and_its_name_in_the_new_root_is_untouched() {
    let temp = tempdir().unwrap();
    let locked = lock_cargo_root(temp.path());
    let path = write_matching_cli(locked.path().join("bin/tool"));

    check_displaced_backup(&locked, &path);
}

fn check_displaced_backup(root: &LockedRoot, path: &Path) {
    let target = super::Target { root, path };
    let install = || replace_backup_location(root.path());
    let failure = target.replace(COMPLETE, install).unwrap_err();
    check_files(root.path(), &failure.to_string());
}

fn check_files(root: &Path, message: &str) {
    let name = backup_name(&root.with_file_name("original"));
    assert_both_files(root, &name, message);
}

fn replace_backup_location(root: &Path) -> Result<()> {
    return_bin(root)?;
    let name = backup_name(&root.with_file_name("original"));
    Ok(fs::write(root.join(name), b"unrelated")?)
}

fn backup_name(dir: &Path) -> std::ffi::OsString {
    let mut files = fs::read_dir(dir).unwrap();
    let name = files.next().unwrap().unwrap().file_name();
    assert!(files.next().is_none());
    name
}

fn assert_both_files(root: &Path, name: &std::ffi::OsStr, message: &str) {
    let old = root.with_file_name("original").join(name);
    assert_eq!(fs::read(old).unwrap(), COMPLETE);
    assert_eq!(fs::read(root.join(name)).unwrap(), b"unrelated");
    assert!(message.contains(name.to_str().unwrap()), "{message}");
}

#[test]
fn preparing_a_replacement_cannot_adopt_a_different_installation_root() {
    let temp = tempdir().unwrap();
    let locked = lock_cargo_root(temp.path());
    replace_root(locked.path());

    assert_preparation_rejected(&locked, &temp.path().join("missing-source"));
}

fn assert_preparation_rejected(root: &LockedRoot, source: &Path) {
    let cli = Binary { root, source };
    let result = cli.replace(&cli.installed(), COMPLETE);
    assert_root_conflict(result, root.path());
    assert!(!root.path().join("bin").exists());
}
