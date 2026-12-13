use super::{Result, create_bin, replace_cli};
use crate::ownership::Conflict;
use std::{fs, path::Path};
use tempfile::tempdir;

#[test]
fn failed_first_install_leaves_a_matching_binary_in_a_swapped_directory() {
    let root = tempdir().unwrap();
    let bin = create_bin(root.path());

    let error = fail_after_swap(&bin);

    assert_foreign_cli(&bin, &error);
}

#[test]
fn failed_update_keeps_the_swapped_directory_and_a_readable_backup() {
    let root = tempdir().unwrap();
    let bin = previous_install(root.path());

    let error = fail_after_swap(&bin);

    assert_preserved(&bin, &error);
}

#[test]
fn successful_install_into_a_swapped_directory_is_rejected() {
    let root = tempdir().unwrap();
    let bin = previous_install(root.path());

    let result = replace_cli(&bin.join("tool"), b"new", || swap(&bin));

    assert_preserved(&bin, &result.unwrap_err().to_string());
}

fn previous_install(root: &Path) -> std::path::PathBuf {
    let bin = create_bin(root);
    fs::write(bin.join("tool"), b"old").unwrap();
    bin
}

fn fail_after_swap(bin: &Path) -> String {
    let install = || swap(bin).and(Err("aborted install".into()));
    let error = replace_cli(&bin.join("tool"), b"new", install).unwrap_err();
    assert!(error.to_string().contains("aborted install"), "{error}");
    error.to_string()
}

fn swap(bin: &Path) -> Result<()> {
    fs::create_dir_all(bin)?;
    fs::rename(bin, bin.with_file_name("moved"))?;
    fs::create_dir(bin)?;
    publish(&bin.join("tool"))
}

fn publish(cli: &Path) -> Result<()> {
    fs::write(cli, b"new")?;
    #[cfg(unix)]
    super::permissions::set_mode(cli, 0o755);
    Ok(())
}

fn assert_foreign_cli(bin: &Path, error: &str) {
    let conflict = Conflict::Changed(bin.to_owned()).to_string();
    assert_eq!(fs::read(bin.join("tool")).unwrap(), b"new");
    assert!(error.contains(&conflict), "{error}");
}

fn assert_preserved(bin: &Path, error: &str) {
    assert_foreign_cli(bin, error);
    let (_, backup) = error.split_once("Yedek: ").expect(error);
    assert_eq!(fs::read(backup).expect(error), b"old");
}

#[test]
fn first_install_into_a_missing_bin_spares_the_replacement_directory() {
    let root = tempdir().unwrap();
    let bin = root.path().join("bin");

    let error = fail_after_swap(&bin);

    assert_foreign_cli(&bin, &error);
}

#[test]
fn failed_install_removes_its_own_empty_bin() {
    let root = tempdir().unwrap();
    let bin = root.path().join("bin");

    abort_first_install(&bin);

    assert!(!bin.try_exists().unwrap());
}

#[test]
fn failed_install_preserves_a_preexisting_empty_bin() {
    let root = tempdir().unwrap();
    let bin = create_bin(root.path());

    abort_first_install(&bin);

    assert!(bin.is_dir());
}

fn abort_first_install(bin: &Path) {
    let install = || create_empty_bin_and_fail(bin);
    let error = replace_cli(&bin.join("tool"), b"new", install).unwrap_err();
    assert_eq!(error.to_string(), "aborted install");
}

fn create_empty_bin_and_fail(bin: &Path) -> Result<()> {
    fs::create_dir_all(bin)?;
    Err("aborted install".into())
}
