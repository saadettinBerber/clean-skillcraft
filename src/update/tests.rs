use super::replace_cli;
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

    assert_link_rejected(&dir.path().join("tool"), &target);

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

    assert_link_rejected(&dir.join("tool"), &target);
    assert_eq!(fs::read(&target).unwrap(), b"another binary");
}

#[cfg(unix)]
fn assert_link_rejected(cli: &Path, target: &Path) {
    std::os::unix::fs::symlink(target, cli).unwrap();
    let result = replace_cli(cli, b"partial", || panic!("installer ran on {cli:?}"));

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

    let status = super::Status::compare(target, cli);

    assert_invalid_link(cli, status.map(drop));
}

#[cfg(unix)]
fn assert_invalid_link(cli: &Path, result: Result<()>) {
    let error = result.unwrap_err();
    let expected = crate::ownership::Conflict::InvalidFile(cli.to_owned());
    assert_eq!(error.downcast_ref(), Some(&expected), "{error}");
}

#[test]
fn failed_replacement_restores_cli_even_after_partial_write() {
    let dir = tempdir().unwrap();
    let cli = dir.path().join("tool");
    fs::write(&cli, b"previous").unwrap();
    assert_restored(&cli);
}

fn assert_restored(cli: &Path) {
    let error = replace_cli(cli, b"partial", || fail_after_write(cli)).unwrap_err();
    assert!(error.to_string().contains("failed install"));
    assert_eq!(fs::read(cli).unwrap(), b"previous");
}

#[test]
fn failed_first_install_leaves_no_partial_binary() {
    let dir = tempdir().unwrap();
    let cli = dir.path().join("tool");
    assert!(replace_cli(&cli, b"partial", || fail_after_write(&cli)).is_err());
    assert!(!cli.exists());
}

fn fail_after_write(cli: &Path) -> Result<()> {
    fs::write(cli, b"partial")?;
    Err("failed install".into())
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
    let source = crate::source::SourceRepository::open(None).unwrap();
    let root = temp.path().canonicalize().unwrap();
    install_with_shared_root(&source, &root);
}

fn install_with_shared_root(source: &crate::source::SourceRepository, root: &Path) {
    let roots = [root.to_owned()];
    let plan = crate::install::plan(source, &roots, crate::install::Mode::Install).unwrap();
    let lock = crate::locking::lock(root.to_owned()).unwrap();
    publish_current(source.path(), &lock, plan);
}

fn publish_current(source: &Path, root: &crate::locking::LockedRoot, plan: crate::install::Plan) {
    let cli = super::Binary { source, root };
    fs::create_dir_all(root.path().join("bin")).unwrap();
    write_current_binary(&cli.installed());
    cli.commit(plan, &cli.installed()).unwrap();
}

fn write_current_binary(path: &Path) {
    fs::write(path, b"already current").unwrap();
    #[cfg(unix)]
    permissions::set_mode(path, 0o755);
}

#[test]
fn failed_first_install_preserves_an_unrelated_file() {
    let dir = tempdir().unwrap();
    let cli = dir.path().join("tool");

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
    let (_, backup) = error.split_once("Yedek: ").unwrap();
    assert_eq!(fs::read(backup).unwrap(), b"previous");
}

mod preflight;
mod roots;

#[cfg(unix)]
mod permissions;

#[cfg(unix)]
mod redirect;

mod publication;
