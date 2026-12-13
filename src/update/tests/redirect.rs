use super::{Result, create_bin, replace_cli};
use crate::ownership::Conflict;
use std::{fs, os::unix::fs::symlink, path::Path};
use tempfile::tempdir;

#[test]
fn failed_first_install_spares_an_identical_binary_under_a_redirected_bin() {
    let root = tempdir().unwrap();
    let other = tempdir().unwrap();
    let bin = create_bin(root.path());
    verify_redirect(&bin, other.path());
}

fn verify_redirect(bin: &Path, other: &Path) {
    fs::write(other.join("tool"), b"binary").unwrap();

    let result = replace_cli(&bin.join("tool"), b"binary", || redirect(bin, other));

    assert_protected(result, bin, other);
}

fn redirect(bin: &Path, other: &Path) -> Result<()> {
    fs::rename(bin, bin.with_file_name("original"))?;
    symlink(other, bin)?;
    Err("failed install".into())
}

fn assert_protected(result: Result<()>, bin: &Path, other: &Path) {
    assert_eq!(fs::read(other.join("tool")).unwrap(), b"binary");
    let error = result.unwrap_err();
    assert!(error.to_string().contains("failed install"), "{error}");
    assert_conflict(error.as_ref(), bin);
}

fn assert_conflict(error: &dyn std::error::Error, bin: &Path) {
    let source = error.source().unwrap();
    let expected = Conflict::InvalidFile(bin.to_owned());
    assert_eq!(source.downcast_ref(), Some(&expected), "{error}");
}

#[test]
fn failed_update_reports_a_readable_backup_when_bin_is_redirected() {
    let root = tempdir().unwrap();
    let other = tempdir().unwrap();
    let bin = create_bin(root.path());
    verify_redirect_with_previous_cli(&bin, other.path());
}

fn verify_redirect_with_previous_cli(bin: &Path, other: &Path) {
    fs::write(bin.join("tool"), b"old").unwrap();
    fs::write(other.join("tool"), b"binary").unwrap();

    let result = replace_cli(&bin.join("tool"), b"binary", || redirect(bin, other));

    assert_external_file_and_backup(other, result);
}

fn assert_external_file_and_backup(other: &Path, result: Result<()>) {
    assert_eq!(fs::read(other.join("tool")).unwrap(), b"binary");
    let error = result.unwrap_err().to_string();
    assert!(error.contains("failed install"), "{error}");
    assert_readable_backup(&error);
}

fn assert_readable_backup(error: &str) {
    let (_, backup) = error.split_once("Yedek: ").expect(error);
    let saved = fs::read(backup).expect(error);
    assert_eq!(saved, b"old");
}
