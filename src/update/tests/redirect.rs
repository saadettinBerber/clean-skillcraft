use super::{Result, replace_cli};
use crate::ownership::Conflict;
use std::{fs, os::unix::fs::symlink, path::Path};
use tempfile::tempdir;

#[test]
fn failed_first_install_spares_an_identical_binary_under_a_redirected_bin() {
    let root = tempdir().unwrap();
    let other = tempdir().unwrap();
    let bin = root.path().join("bin");
    verify_redirect(&bin, other.path());
}

fn verify_redirect(bin: &Path, other: &Path) {
    fs::create_dir(bin).unwrap();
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
