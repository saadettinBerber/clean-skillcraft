use crate::Result;
use fs2::FileExt;
use std::{
    collections::BTreeSet,
    fs::{self, File},
    path::{Path, PathBuf},
};
use thiserror::Error;

#[derive(Debug, Error)]
#[error("Güncelleme kilidi alınamadı ({}): {source}", path.display())]
struct LockError {
    path: PathBuf,
    source: std::io::Error,
}

pub(crate) struct LockedRoot {
    path: PathBuf,
    _guard: File,
}

impl LockedRoot {
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }
}

pub(crate) fn lock_roots(roots: &[PathBuf]) -> Result<Vec<LockedRoot>> {
    let paths = roots.iter().map(fs::canonicalize);
    let unique = paths.collect::<std::io::Result<BTreeSet<_>>>()?;
    unique.into_iter().map(lock).collect()
}

pub(crate) fn lock(path: PathBuf) -> Result<LockedRoot> {
    let file = lock_handle(&path)?;
    let busy = |source| LockError { path: path.clone(), source };
    FileExt::try_lock_exclusive(&file).map_err(busy)?;
    Ok(LockedRoot { path, _guard: file })
}

#[cfg(unix)]
fn lock_handle(root: &Path) -> std::io::Result<File> {
    File::open(root)
}

#[cfg(not(unix))]
fn lock_handle(root: &Path) -> std::io::Result<File> {
    let name = root.file_name().unwrap_or_default().to_string_lossy();
    let path = root.with_file_name(format!(".{name}.clean-skillcraft.lock"));
    lock_file(&path)
}

#[cfg(windows)]
fn lock_file(path: &Path) -> std::io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    const FILE_FLAG_DELETE_ON_CLOSE: u32 = 0x04000000;
    let mut options = File::options();
    create_lock(path, options.custom_flags(FILE_FLAG_DELETE_ON_CLOSE))
}

#[cfg(windows)]
fn create_lock(path: &Path, options: &mut fs::OpenOptions) -> std::io::Result<File> {
    match options.create_new(true).append(true).open(path) {
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => existing_lock(path),
        result => result,
    }
}

#[cfg(windows)]
fn existing_lock(path: &Path) -> std::io::Result<File> {
    File::options().append(true).open(path)
}

#[cfg(not(any(unix, windows)))]
fn lock_file(path: &Path) -> std::io::Result<File> {
    File::options().create(true).append(true).open(path)
}
