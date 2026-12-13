use super::{create_bin, replace_cli};
use crate::Result;
use std::{
    fs,
    path::{Path, PathBuf},
};
use tempfile::{TempDir, tempdir};

const EXPECTED: &[u8] = b"verified build";

#[test]
fn cargo_success_without_a_binary_is_rejected() {
    let (_root, cli) = destination();

    let result = replace_cli(&cli, EXPECTED, || Ok(()));

    verification_failure(&cli, result);
    assert!(!cli.try_exists().unwrap());
}

#[test]
fn a_different_binary_is_preserved_with_a_readable_backup() {
    let (_root, cli) = previous_cli();

    let result = replace_cli(&cli, EXPECTED, || publish(&cli, b"other"));

    let message = verification_failure(&cli, result);
    assert_preserved(&cli, &message);
}

#[test]
fn a_matching_executable_is_accepted() {
    let (_root, cli) = previous_cli();

    replace_cli(&cli, EXPECTED, || publish(&cli, EXPECTED)).unwrap();

    assert_eq!(fs::read(cli).unwrap(), EXPECTED);
}

#[cfg(unix)]
#[test]
fn matching_bytes_without_execute_permission_restore_the_previous_cli() {
    let (_root, cli) = previous_cli();

    let result = replace_cli(&cli, EXPECTED, || non_executable(&cli));

    verification_failure(&cli, result);
    assert_previous_executable(&cli);
}

#[cfg(unix)]
fn assert_previous_executable(cli: &Path) {
    use std::os::unix::fs::PermissionsExt;
    assert_eq!(fs::read(cli).unwrap(), b"previous");
    let permissions = fs::metadata(cli).unwrap().permissions();
    assert_eq!(permissions.mode() & 0o777, 0o755);
}

#[cfg(unix)]
fn non_executable(path: &Path) -> Result<()> {
    fs::write(path, EXPECTED)?;
    super::permissions::set_mode(path, 0o644);
    Ok(())
}

fn destination() -> (TempDir, PathBuf) {
    let root = tempdir().unwrap();
    let cli = create_bin(root.path()).join("tool");
    (root, cli)
}

fn previous_cli() -> (TempDir, PathBuf) {
    let (root, path) = destination();
    publish(&path, b"previous").unwrap();
    (root, path)
}

fn publish(path: &Path, bytes: &[u8]) -> Result<()> {
    fs::write(path, bytes)?;
    #[cfg(unix)]
    super::permissions::set_mode(path, 0o755);
    Ok(())
}

fn verification_failure(cli: &Path, result: Result<()>) -> String {
    let message = result.unwrap_err().to_string();
    assert!(message.contains("CLI kurulumu doğrulanamadı"), "{message}");
    assert!(message.contains(&cli.display().to_string()), "{message}");
    message
}

fn assert_preserved(cli: &Path, message: &str) {
    assert_eq!(fs::read(cli).unwrap(), b"other");
    let (_, saved) = message.split_once("Yedek: ").expect(message);
    assert_eq!(fs::read(saved).unwrap(), b"previous");
}

#[test]
fn failed_install_cannot_restore_an_edited_cli_backup() {
    let (root, cli) = previous_cli();

    let (saved, result) = install_with_backup(root.path(), &cli, edit_and_abort);

    assert_failed_install(&cli, result);
    assert_eq!(fs::read(saved).unwrap(), b"damaged!");
}

fn edit_and_abort(cli: &Path, saved: &Path) -> Result<()> {
    fs::write(saved, b"damaged!")?;
    super::write_then_abort(cli, EXPECTED)
}

#[cfg(unix)]
#[test]
fn failed_install_cannot_restore_a_cli_backup_with_changed_permissions() {
    let (root, cli) = previous_cli();

    let (saved, result) = install_with_backup(root.path(), &cli, change_mode_and_abort);

    assert_failed_install(&cli, result);
    assert_eq!(super::permissions::mode(&saved), 0o644);
}

#[cfg(unix)]
fn change_mode_and_abort(cli: &Path, saved: &Path) -> Result<()> {
    assert_eq!(super::permissions::mode(saved), 0o755);
    super::permissions::set_mode(saved, 0o644);
    super::write_then_abort(cli, EXPECTED)
}

#[test]
fn failed_install_cannot_restore_a_substituted_cli_backup_with_identical_bytes() {
    let (root, cli) = previous_cli();

    let (saved, result) = install_with_backup(root.path(), &cli, substitute_and_abort);

    assert_failed_install(&cli, result);
    assert_eq!(fs::read(saved).unwrap(), b"previous");
}

fn substitute_and_abort(cli: &Path, saved: &Path) -> Result<()> {
    substitute_backup(saved)?;
    super::write_then_abort(cli, EXPECTED)
}

#[test]
fn successful_install_keeps_a_substituted_cli_backup_with_identical_bytes() {
    let (root, cli) = previous_cli();

    let (saved, result) = install_with_backup(root.path(), &cli, substitute_and_publish);

    result.unwrap();
    assert_published_with_backup(&cli, &saved);
}

fn substitute_and_publish(cli: &Path, saved: &Path) -> Result<()> {
    substitute_backup(saved)?;
    publish(cli, EXPECTED)
}

fn assert_published_with_backup(cli: &Path, saved: &Path) {
    assert_eq!(fs::read(cli).unwrap(), EXPECTED);
    assert_eq!(fs::read(saved).unwrap(), b"previous");
}

fn install_with_backup(
    root: &Path,
    cli: &Path,
    install: fn(&Path, &Path) -> Result<()>,
) -> (PathBuf, Result<()>) {
    let mut saved = None;
    let run = || install(cli, saved.insert(backup_file(root)));
    let result = replace_cli(cli, EXPECTED, run);
    (saved.expect("installer did not run"), result)
}

fn backup_file(root: &Path) -> PathBuf {
    let mut paths = root.read_dir().unwrap().map(|entry| entry.unwrap().path());
    let saved = paths.find(|path| path.is_file()).unwrap();
    assert_eq!(fs::read(&saved).unwrap(), b"previous");
    saved
}

fn substitute_backup(saved: &Path) -> Result<()> {
    let moved = saved.with_file_name("moved");
    fs::rename(saved, &moved)?;
    fs::copy(moved, saved)?;
    Ok(())
}

fn assert_failed_install(cli: &Path, result: Result<()>) {
    let error = result.unwrap_err().to_string();
    assert!(error.contains("interrupted install"), "{error}");
    assert!(error.contains("CLI geri yüklenemedi"), "{error}");
    assert_eq!(fs::read(cli).unwrap(), EXPECTED, "{error}");
}
