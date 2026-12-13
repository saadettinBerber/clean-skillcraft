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
