use crate::Result;
use std::{fs, io::ErrorKind, path::Path};
use tempfile::NamedTempFile;
use thiserror::Error;

#[derive(Debug, Error)]
#[error("{cause}. CLI geri yüklenemedi ({}): {source}", path.display())]
struct RecoveryError {
    path: std::path::PathBuf,
    cause: Box<dyn std::error::Error>,
    source: Box<dyn std::error::Error>,
}

pub(super) fn replace_cli(path: &Path, install: impl FnOnce() -> Result<()>) -> Result<()> {
    let backup = backup_cli(path)?;
    install().or_else(|cause| rollback(path, backup, cause))
}

fn backup_cli(path: &Path) -> Result<Option<NamedTempFile>> {
    if !path.try_exists()? {
        return Ok(None);
    }
    Ok(Some(copy_cli(path)?))
}

fn copy_cli(path: &Path) -> Result<NamedTempFile> {
    let bin = path.parent().ok_or("CLI üst dizini bulunamadı")?;
    let saved = NamedTempFile::new_in(bin)?;
    fs::copy(path, saved.path())?;
    Ok(saved)
}

fn rollback(
    path: &Path,
    backup: Option<NamedTempFile>,
    cause: Box<dyn std::error::Error>,
) -> Result<()> {
    match restore(path, backup) {
        Ok(()) => Err(cause),
        Err(source) => Err(RecoveryError { path: path.into(), cause, source }.into()),
    }
}

fn restore(path: &Path, backup: Option<NamedTempFile>) -> Result<()> {
    match backup {
        Some(saved) => restore_previous(path, saved),
        None => remove_partial(path),
    }
}

fn restore_previous(path: &Path, saved: NamedTempFile) -> Result<()> {
    if matches!(super::same_contents(saved.path(), path), Ok(true)) {
        return Ok(());
    }
    saved.persist(path).map(|_| ()).map_err(keep_backup)
}

fn keep_backup(error: tempfile::PersistError) -> Box<dyn std::error::Error> {
    let (cause, file) = (error.error, error.file);
    let location = file.into_temp_path().keep();
    format!("{cause}. Yedek: {location:?}").into()
}

fn remove_partial(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(error.into()),
        _ => Ok(()),
    }
}
