use super::*;
use tempfile::tempdir;

#[test]
fn failed_replacement_restores_cli_even_after_partial_write() {
    let dir = tempdir().unwrap();
    let cli = dir.path().join("tool");
    fs::write(&cli, b"previous").unwrap();
    assert_restored(&cli);
}

fn assert_restored(cli: &Path) {
    let error = replace_cli(cli, || fail_after_write(cli)).unwrap_err();
    assert!(error.to_string().contains("failed install"));
    assert_eq!(fs::read(cli).unwrap(), b"previous");
}

#[test]
fn failed_first_install_leaves_no_partial_binary() {
    let dir = tempdir().unwrap();
    let cli = dir.path().join("tool");
    assert!(replace_cli(&cli, || fail_after_write(&cli)).is_err());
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
