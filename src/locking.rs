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

pub(crate) fn lock_roots(roots: &[PathBuf]) -> Result<Vec<File>> {
    let paths = roots.iter().map(fs::canonicalize);
    let unique = paths.collect::<std::io::Result<BTreeSet<_>>>()?;
    unique.iter().map(|path| lock(path)).collect()
}

pub(crate) fn lock(root: &Path) -> Result<File> {
    let file = lock_handle(root)?;
    let busy = |source| LockError { path: root.into(), source };
    FileExt::try_lock_exclusive(&file).map_err(busy)?;
    Ok(file)
}

#[cfg(unix)]
fn lock_handle(root: &Path) -> std::io::Result<File> {
    File::open(root)
}

#[cfg(not(unix))]
fn lock_handle(root: &Path) -> std::io::Result<File> {
    let name = root.file_name().unwrap_or_default().to_string_lossy();
    let path = root.with_file_name(format!(".{name}.clean-skillcraft.lock"));
    File::options().create(true).append(true).open(path)
}
