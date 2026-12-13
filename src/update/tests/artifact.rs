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

    let error = verify_build(built.clone(), rebuild).unwrap_err();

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

    assert!(matches!(status, Status::Updated(bytes) if bytes == CHECKED));
}

fn classify_after_rebuild(path: &Path) -> Status {
    let verified = verify_build(path.to_owned(), |_| Ok(())).unwrap();
    rebuild(path).unwrap();
    let cli = super::create_bin(path.parent().unwrap()).join("tool");
    Status::compare(&verified, &cli).unwrap()
}
