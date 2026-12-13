use super::{Backups, Path, PathBuf, fs};
use tempfile::tempdir;

#[test]
fn failed_move_removes_the_unfinished_backup() {
    let dir = tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let slot = fail_move(&root, &root.join("source"));
    assert!(!slot.try_exists().unwrap());
}

fn fail_move(root: &Path, source: &Path) -> PathBuf {
    fs::write(source, b"original").unwrap();
    let reserved = Backups::default().reserve(source, root).unwrap();
    move_missing_source(source, &reserved.saved);
    reserved.saved.to_path_buf()
}

fn move_missing_source(source: &Path, slot: &Path) {
    fs::remove_file(source).unwrap();
    fs::rename(source, slot).unwrap_err();
}

#[cfg(unix)]
#[test]
fn adding_a_trailing_separator_changes_the_saved_link_target() {
    let dir = tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let backup = retarget_link(&root, &root.join("link"));
    assert!(backup.restore(Ok(())).is_err());
}

#[cfg(unix)]
fn retarget_link(root: &Path, source: &Path) -> super::Backup {
    std::os::unix::fs::symlink("redirect", source).unwrap();
    let backup = Backups::default().retire(source, root).unwrap();
    add_separator(&backup.saved);
    backup
}

#[cfg(unix)]
fn add_separator(link: &Path) {
    fs::remove_file(link).unwrap();
    std::os::unix::fs::symlink("redirect/", link).unwrap();
}
