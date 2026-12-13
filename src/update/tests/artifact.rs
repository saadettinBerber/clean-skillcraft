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
