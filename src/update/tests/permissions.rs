use crate::update::Status;
use std::{fs, os::unix::fs::PermissionsExt, path::Path};

#[test]
fn identical_bytes_without_execute_permission_require_an_update() {
    let status = compare_with_installed_mode(0o644);
    assert!(matches!(status, Status::Updated(bytes) if bytes == b"binary"));
}

#[test]
fn identical_executable_is_current() {
    assert_current_mode(0o755);
}

#[test]
fn owner_execute_alone_is_enough_for_an_identical_cli() {
    assert_current_mode(0o744);
}

#[test]
fn group_execute_alone_is_enough_for_an_identical_cli() {
    assert_current_mode(0o654);
}

#[test]
fn other_execute_alone_is_enough_for_an_identical_cli() {
    assert_current_mode(0o645);
}

fn assert_current_mode(mode: u32) {
    let status = compare_with_installed_mode(mode);
    let current = matches!(status, Status::Current(bytes) if bytes == b"binary");
    assert!(current, "expected current CLI for mode {mode:04o}");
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

#[test]
fn failed_execute_permission_repair_restores_the_original_mode() {
    let root = tempfile::tempdir().unwrap();
    let cli = binary(&super::create_bin(root.path()).join("tool"), 0o644);

    let result = super::replace_cli(&cli, b"binary", || change_mode_and_fail(&cli, 0o755));

    assert_failed_mode(&cli, result, 0o644);
}

#[test]
fn a_permission_edit_to_the_previous_binary_is_not_a_replacement() {
    let root = tempfile::tempdir().unwrap();
    let cli = binary(&super::create_bin(root.path()).join("tool"), 0o644);

    let result = super::replace_cli(&cli, b"new", || change_mode_and_fail(&cli, 0o755));

    assert_failed_mode(&cli, result, 0o755);
}

fn change_mode_and_fail(cli: &Path, mode: u32) -> crate::Result<()> {
    set_mode(cli, mode);
    Err("failed install".into())
}

fn assert_failed_mode(cli: &Path, result: crate::Result<()>, expected: u32) {
    let error = result.unwrap_err();
    assert!(error.to_string().contains("failed install"), "{error}");
    assert_eq!(fs::read(cli).unwrap(), b"binary");
    assert_eq!(mode(cli), expected);
}

pub(super) fn mode(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

#[test]
fn rejected_non_executable_repair_restores_the_original_write_permissions() {
    let root = tempfile::tempdir().unwrap();
    let cli = binary(&super::create_bin(root.path()).join("tool"), 0o644);

    let result = super::replace_cli(&cli, b"binary", || allow_writing(&cli));

    assert_rejected_repair(&cli, result);
}

fn allow_writing(cli: &Path) -> crate::Result<()> {
    set_mode(cli, 0o666);
    Ok(())
}

fn assert_rejected_repair(cli: &Path, result: crate::Result<()>) {
    let message = result.unwrap_err().to_string();
    assert!(message.contains("CLI kurulumu doğrulanamadı"), "{message}");
    assert_eq!(fs::read(cli).unwrap(), b"binary");
    assert_eq!(mode(cli), 0o644);
}
