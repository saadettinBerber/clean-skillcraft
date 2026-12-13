use super::{Backups, Path, PathBuf, fs};
use tempfile::tempdir;

#[test]
fn failed_move_removes_the_unfinished_backup() {
    let dir = tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let slot = fail_move(&root, &source_file(&root));
    assert!(!slot.try_exists().unwrap());
}

fn source_file(root: &Path) -> PathBuf {
    let source = root.join("source");
    fs::write(&source, b"original").unwrap();
    source
}

fn fail_move(root: &Path, source: &Path) -> PathBuf {
    let reserved = Backups::default().reserve(root).unwrap();
    let slot = reserved.saved.to_path_buf();
    assert!(reserved.fill(source, move_missing_source).is_err());
    slot
}

fn move_missing_source(source: &Path, slot: &Path) -> std::io::Result<()> {
    fs::remove_file(source)?;
    fs::rename(source, slot)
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
    add_separator(&backup.slot.saved);
    backup
}

#[cfg(unix)]
fn add_separator(link: &Path) {
    fs::remove_file(link).unwrap();
    std::os::unix::fs::symlink("redirect/", link).unwrap();
}

#[test]
fn an_unfinished_backup_never_deletes_a_replaced_slot() {
    let dir = tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let slot = replace_slot(&root);
    assert_eq!(fs::read(slot).unwrap(), b"foreign");
}

fn replace_slot(root: &Path) -> PathBuf {
    let reserved = Backups::default().reserve(root).unwrap();
    fs::remove_file(&reserved.saved).unwrap();
    fs::write(&reserved.saved, b"foreign").unwrap();
    reserved.saved.to_path_buf()
}
