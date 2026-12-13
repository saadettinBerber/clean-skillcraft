use crate::{
    Result,
    ownership::Conflict,
    update::{Status, verify_build},
};
use std::{
    fs,
    path::{Path, PathBuf},
};
use tempfile::tempdir;

const CHECKED: &[u8] = b"build-A";
const REBUILT: &[u8] = b"build-B";

#[test]
fn a_rebuild_during_the_generation_check_blocks_publication() {
    let root = tempdir().unwrap();
    let built = artifact(root.path());

    let error = verify_build(&built, |_| rebuild(&built)).unwrap_err();

    assert_conflict(built, error.as_ref());
}

fn artifact(root: &Path) -> PathBuf {
    let built = root.join("built-cli");
    fs::write(&built, CHECKED).unwrap();
    built
}

fn rebuild(path: &Path) -> Result<()> {
    assert_eq!(fs::read(path)?, CHECKED);
    fs::rename(path, path.with_file_name("old-build"))?;
    Ok(fs::write(path, REBUILT)?)
}

fn assert_conflict(path: PathBuf, error: &(dyn std::error::Error + 'static)) {
    assert_eq!(fs::read(&path).unwrap(), REBUILT);
    let expected = Conflict::Changed(path);
    assert_eq!(error.downcast_ref(), Some(&expected), "{error}");
}

#[test]
fn a_later_rebuild_cannot_replace_the_verified_bytes_in_the_install_plan() {
    let root = tempdir().unwrap();
    let built = artifact(root.path());

    let status = classify_after_rebuild(&built);

    assert_verified_update(status);
}

fn classify_after_rebuild(path: &Path) -> Status {
    let verified = verify_build(path, |_| Ok(())).unwrap();
    rebuild(path).unwrap();
    let cli = super::create_bin(path.parent().unwrap()).join("tool");
    Status::classify(&cli, verified).unwrap()
}

fn assert_verified_update(status: Status) {
    let Status::Updated(bytes) = status else {
        panic!("expected a new installation");
    };
    assert_eq!(bytes, CHECKED);
}

#[test]
fn a_temporary_rebuild_cannot_change_the_executable_checked_by_generate() {
    let root = tempdir().unwrap();
    let built = artifact(root.path());

    let verified = verify_build(&built, |snapshot| check_while_rebuilt(&built, snapshot));

    assert_eq!(verified.unwrap(), CHECKED);
}

fn check_while_rebuilt(built: &Path, snapshot: &Path) -> Result<()> {
    fs::write(built, REBUILT)?;
    let observed = fs::read(snapshot)?;
    fs::write(built, CHECKED)?;
    assert_snapshot(built, snapshot, observed)
}

fn assert_snapshot(built: &Path, snapshot: &Path, observed: Vec<u8>) -> Result<()> {
    assert_eq!(observed, CHECKED);
    assert_eq!(snapshot.file_name(), built.file_name());
    assert_eq!(permissions(snapshot), permissions(built));
    Ok(())
}

fn permissions(path: &Path) -> fs::Permissions {
    fs::metadata(path).unwrap().permissions()
}

#[test]
fn a_swapped_snapshot_workspace_blocks_publication_and_keeps_the_replacement() {
    let root = tempdir().unwrap();

    let (replacement, result) = verify_during(root.path(), swap_workspace);

    assert!(result.is_err(), "accepted a swapped workspace: {result:?}");
    assert_replacement_kept(&replacement);
}

fn swap_workspace(snapshot: &Path) -> Result<()> {
    let moved = replace_directory(snapshot.parent().unwrap())?;
    fs::rename(moved.join(snapshot.file_name().unwrap()), snapshot)?;
    add_unrelated_file(snapshot)
}

fn replace_directory(directory: &Path) -> Result<PathBuf> {
    let moved = directory.with_file_name("moved");
    fs::rename(directory, &moved)?;
    fs::create_dir(directory)?;
    Ok(moved)
}

fn assert_replacement_kept(replacement: &Path) {
    assert_eq!(fs::read(replacement).unwrap(), CHECKED);
    assert_unrelated_file(replacement);
}

#[test]
fn a_substituted_snapshot_with_identical_bytes_blocks_publication_and_survives_cleanup() {
    let root = tempdir().unwrap();

    let (replacement, result) = verify_during(root.path(), substitute_snapshot);

    assert!(result.is_err(), "accepted a swapped file: {result:?}");
    assert_eq!(fs::read(replacement).unwrap(), CHECKED);
}

fn substitute_snapshot(snapshot: &Path) -> Result<()> {
    let original = snapshot.parent().unwrap().with_file_name("moved");
    fs::rename(snapshot, &original)?;
    fs::copy(original, snapshot)?;
    Ok(())
}

#[test]
fn an_unexpected_snapshot_workspace_entry_blocks_publication_and_survives_cleanup() {
    let root = tempdir().unwrap();

    let (checked, result) = verify_during(root.path(), add_unrelated_file);

    assert!(result.is_err(), "accepted an unexpected file: {result:?}");
    assert_unrelated_file(&checked);
}

#[test]
fn snapshot_cleanup_preserves_the_failed_check_and_unrelated_files() {
    let root = tempdir().unwrap();

    let (checked, result) = verify_during(root.path(), fail_after_adding_file);

    assert_catalog_failure(result);
    assert_unrelated_file(&checked);
}

fn fail_after_adding_file(snapshot: &Path) -> Result<()> {
    add_unrelated_file(snapshot)?;
    Err("catalog check failed".into())
}

fn assert_catalog_failure(result: Result<Vec<u8>>) {
    let error = result.unwrap_err().to_string();
    assert!(error.contains("catalog check failed"), "{error}");
}

fn verify_during(root: &Path, check: fn(&Path) -> Result<()>) -> (PathBuf, Result<Vec<u8>>) {
    let mut snapshot = None;
    let run = |path: &Path| check(snapshot.insert(path.to_owned()));
    let result = verify_build(&artifact(root), run);
    (snapshot.expect("generation check did not run"), result)
}

fn add_unrelated_file(snapshot: &Path) -> Result<()> {
    Ok(fs::write(snapshot.with_file_name("notes"), b"unrelated")?)
}

fn assert_unrelated_file(snapshot: &Path) {
    let notes = snapshot.with_file_name("notes");
    assert_eq!(fs::read(notes).unwrap(), b"unrelated");
}
