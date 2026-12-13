use super::Target;
use crate::{Result, locking::lock_roots};
use std::{
    fs,
    path::{Path, PathBuf},
};
use tempfile::tempdir;

#[cfg(unix)]
#[test]
fn a_dangling_cli_link_is_preserved_without_running_install() {
    let dir = tempdir().unwrap();
    let target = dir.path().join("missing");

    assert_link_rejected(&create_bin(dir.path()).join("tool"), &target);

    assert!(!target.try_exists().unwrap());
}

#[cfg(unix)]
#[test]
fn a_live_cli_link_is_preserved_without_running_install() {
    let dir = tempdir().unwrap();
    verify_live_link(dir.path());
}

#[cfg(unix)]
fn verify_live_link(dir: &Path) {
    let target = dir.join("another-tool");
    fs::write(&target, b"another binary").unwrap();

    assert_link_rejected(&create_bin(dir).join("tool"), &target);
    assert_eq!(fs::read(&target).unwrap(), b"another binary");
}

#[cfg(unix)]
fn assert_link_rejected(cli: &Path, target: &Path) {
    std::os::unix::fs::symlink(target, cli).unwrap();
    let result = replace_cli(cli, b"new", || panic!("installer ran on {cli:?}"));

    assert_invalid_link(cli, result);
    assert_eq!(fs::read_link(cli).ok().as_deref(), Some(target));
}

#[cfg(unix)]
#[test]
fn identical_cli_link_cannot_be_reported_current() {
    let dir = tempdir().unwrap();
    let target = dir.path().join("binary");
    fs::write(&target, b"current").unwrap();
    compare_link(&dir.path().join("tool"), &target);
}

#[cfg(unix)]
fn compare_link(cli: &Path, target: &Path) {
    std::os::unix::fs::symlink(target, cli).unwrap();

    let status = super::Status::classify(cli, b"current".to_vec());

    assert_invalid_link(cli, status.map(drop));
}

#[cfg(unix)]
fn assert_invalid_link(cli: &Path, result: Result<()>) {
    let error = result.unwrap_err();
    let expected = crate::ownership::Conflict::InvalidFile(cli.to_owned());
    assert_eq!(error.downcast_ref(), Some(&expected), "{error}");
}

fn replace_cli(path: &Path, expected: &[u8], install: impl FnOnce() -> Result<()>) -> Result<()> {
    let directory = path.parent().unwrap().parent().unwrap();
    let root = crate::locking::lock(directory.to_owned())?;
    let target = Target { root: &root, path };
    target.replace(expected, install)
}

const COMPLETE: &[u8] = b"complete binary";

#[test]
fn failure_after_writing_the_expected_binary_restores_the_previous_cli() {
    let dir = tempdir().unwrap();
    let cli = create_bin(dir.path()).join("tool");
    fs::write(&cli, b"previous").unwrap();

    assert_restored(&cli);
}

fn assert_restored(cli: &Path) {
    fail_after_writing(cli, COMPLETE);

    assert_eq!(fs::read(cli).unwrap(), b"previous");
}

#[test]
fn failure_after_writing_the_first_complete_binary_removes_it() {
    let dir = tempdir().unwrap();
    let cli = create_bin(dir.path()).join("tool");

    fail_after_writing(&cli, COMPLETE);

    assert!(!cli.exists());
}

fn fail_after_writing(cli: &Path, written: &[u8]) -> String {
    let install = || write_then_abort(cli, written);
    let error = replace_cli(cli, COMPLETE, install).unwrap_err().to_string();
    assert!(error.contains("interrupted install"), "{error}");
    error
}

fn write_then_abort(cli: &Path, written: &[u8]) -> Result<()> {
    fs::write(cli, written)?;
    Err("interrupted install".into())
}

#[test]
fn a_second_writer_cannot_lock_the_same_root_until_release() {
    let dir = tempdir().unwrap();
    let roots = [dir.path().to_owned()];
    check_overlap(&roots);
    lock_roots(&roots).unwrap();
}

fn check_overlap(roots: &[PathBuf]) {
    let _first = lock_roots(roots).unwrap();
    assert!(lock_roots(roots).is_err());
}

#[test]
fn a_root_listed_twice_needs_only_one_lock() {
    let dir = tempdir().unwrap();
    let paths = [dir.path().to_owned(), dir.path().join(".")];
    assert_eq!(lock_roots(&paths).unwrap().len(), 1);
}

#[test]
fn cargo_root_can_also_be_the_skill_root() {
    let temp = tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();

    install_with_shared_root(&root);

    assert_shared_installation(&root);
}

fn install_with_shared_root(root: &Path) {
    let plan = shared_root_plan(root);
    let lock = crate::locking::lock(root.to_owned()).unwrap();
    let finish = || verify_publication(root);
    plan.apply_update(&lock, finish).unwrap();
}

fn shared_root_plan(root: &Path) -> crate::install::Plan {
    let checkout = Path::new(env!("CARGO_MANIFEST_DIR"));
    let source = crate::source::SourceRepository::open(Some(checkout)).unwrap();
    let roots = [root.to_owned()];
    crate::install::plan(&source, &roots, crate::install::Mode::Install).unwrap()
}

fn verify_publication(root: &Path) -> Result<()> {
    assert_installed_skill(root);
    assert!(lock_roots(&[root.to_owned()]).is_err());
    fs::write(create_bin(root).join("tool"), COMPLETE)?;
    Ok(())
}

fn assert_shared_installation(root: &Path) {
    assert_eq!(fs::read(root.join("bin/tool")).unwrap(), COMPLETE);
    assert_installed_skill(root);
}

fn assert_installed_skill(root: &Path) {
    let simple = root.join("simple");
    let entry = fs::read(simple.join("SKILL.md")).unwrap();
    assert_eq!(entry, include_bytes!("../../skills/simple/SKILL.md"));
    assert_entry_receipt(&simple, &entry);
}

fn assert_entry_receipt(simple: &Path, entry: &[u8]) {
    let receipt = fs::read(simple.join(crate::ownership::RECEIPT)).unwrap();
    let json: serde_json::Value = serde_json::from_slice(&receipt).unwrap();
    let digest = entry_hash(entry);
    assert_eq!(json["files"]["SKILL.md"], serde_json::json!([digest]));
}

fn entry_hash(entry: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(entry);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[test]
fn truncated_replacement_keeps_unrecognized_bytes_and_a_readable_backup() {
    let dir = tempdir().unwrap();
    let cli = create_bin(dir.path()).join("tool");
    fs::write(&cli, b"previous").unwrap();

    verify_truncated_replacement(&cli);
}

fn verify_truncated_replacement(cli: &Path) {
    let error = fail_after_writing(cli, b"comp");

    assert_eq!(fs::read(cli).unwrap(), b"comp");
    assert_saved_original(&error);
}

#[test]
fn truncated_first_install_does_not_delete_unrecognized_bytes() {
    let dir = tempdir().unwrap();
    let cli = create_bin(dir.path()).join("tool");

    fail_after_writing(&cli, b"comp");

    assert_eq!(fs::read(cli).unwrap(), b"comp");
}

#[test]
fn failed_first_install_preserves_an_unrelated_file() {
    let dir = tempdir().unwrap();
    let cli = create_bin(dir.path()).join("tool");

    let error = failed_install_after_edit(&cli);

    assert_edit(&cli, &error);
}

#[test]
fn failed_update_preserves_an_unrelated_edit_and_reports_the_backup() {
    let dir = tempdir().unwrap();
    let cli = create_bin(dir.path()).join("tool");
    let error = failed_replacement_after_edit(&cli);

    assert_preserved(&cli, &error);
}

fn create_bin(root: &Path) -> PathBuf {
    let bin = root.join("bin");
    fs::create_dir(&bin).unwrap();
    bin
}

fn failed_replacement_after_edit(cli: &Path) -> String {
    fs::write(cli, b"previous").unwrap();
    failed_install_after_edit(cli)
}

fn failed_install_after_edit(cli: &Path) -> String {
    let edit = || edit_and_fail(cli);
    let failure = replace_cli(cli, b"new binary", edit).unwrap_err();
    failure.to_string()
}

fn edit_and_fail(cli: &Path) -> Result<()> {
    fs::write(cli, b"concurrent edit")?;
    Err("failed install".into())
}

fn assert_edit(cli: &Path, error: &str) {
    assert!(error.contains("failed install"));
    assert_eq!(fs::read(cli).unwrap(), b"concurrent edit");
}

fn assert_preserved(cli: &Path, error: &str) {
    assert_edit(cli, error);
    assert_saved_original(error);
}

fn assert_saved_original(error: &str) {
    let (_, backup) = error.split_once("Yedek: ").unwrap();
    assert_eq!(fs::read(backup).unwrap(), b"previous");
}

mod artifact;
mod bin_identity;
mod current;
mod launch;
mod locked_root;
#[cfg(unix)]
mod permissions;
mod preflight;
mod publication;
#[cfg(unix)]
mod redirect;
mod roots;
