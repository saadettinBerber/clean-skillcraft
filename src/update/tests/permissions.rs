use crate::update::Status;
use std::{fs, os::unix::fs::PermissionsExt, path::Path};

#[test]
fn identical_bytes_without_execute_permission_require_an_update() {
    let status = compare_with_installed_mode(0o644);
    assert!(matches!(status, Status::Updated(bytes) if bytes == b"binary"));
}

#[test]
fn identical_executable_is_current() {
    let status = compare_with_installed_mode(0o755);
    assert!(matches!(status, Status::Current));
}

fn compare_with_installed_mode(mode: u32) -> Status {
    let root = tempfile::tempdir().unwrap();
    let built = binary(&root.path().join("built"), 0o755);
    let installed = binary(&root.path().join("installed"), mode);
    Status::compare(&built, &installed).unwrap()
}

fn binary(path: &Path, mode: u32) -> std::path::PathBuf {
    fs::write(path, b"binary").unwrap();
    set_mode(path, mode);
    path.to_owned()
}

pub(super) fn set_mode(path: &Path, mode: u32) {
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}
