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
    let path = cli.installed();
    write_matching_cli(&path);
    let result = cli.apply(&Status::Current(COMPLETE.to_vec()), &path);
    assert_preserved(&path, result)
}

fn write_matching_cli(path: &Path) {
    fs::create_dir(path.parent().unwrap()).unwrap();
    fs::write(path, COMPLETE).unwrap();
    #[cfg(unix)]
    super::permissions::set_mode(path, 0o755);
}

fn assert_preserved(path: &Path, result: Result<()>) -> Result<()> {
    assert_eq!(fs::read(path).unwrap(), COMPLETE);
    result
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
