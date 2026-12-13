use super::cli_copy::CliCopy;
use crate::{
    Result,
    locking::LockedRoot,
    ownership::{Conflict, read_destination_file},
};
use same_file::Handle;
use std::{fs, io::ErrorKind, path::Path};
use tempfile::NamedTempFile;
use thiserror::Error;

type Failure = Box<dyn std::error::Error>;

#[derive(Debug, Error)]
#[error("{cause}. CLI geri yüklenemedi ({}): {source}", path.display())]
struct RecoveryError {
    path: std::path::PathBuf,
    cause: Failure,
    source: Failure,
}

#[derive(Debug, Error)]
#[error("CLI kurulumu doğrulanamadı: {}", .0.display())]
struct InvalidInstallation(std::path::PathBuf);

pub(super) fn is_current(path: &Path, expected: &[u8]) -> Result<bool> {
    let actual = read_cli(path)?;
    Ok(actual.as_deref() == Some(expected) && executable(path)?)
}

#[cfg(unix)]
fn executable(path: &Path) -> Result<bool> {
    use std::os::unix::fs::PermissionsExt;
    const EXECUTE_BITS: u32 = 0o111;
    Ok(fs::metadata(path)?.permissions().mode() & EXECUTE_BITS != 0)
}

#[cfg(not(unix))]
fn executable(path: &Path) -> Result<bool> {
    Ok(fs::metadata(path)?.is_file())
}

fn read_cli(path: &Path) -> Result<Option<Vec<u8>>> {
    let root = installation_root(path)?;
    read_destination_file(root, path.strip_prefix(root)?)
}

fn installation_root(path: &Path) -> Result<&Path> {
    bin_directory(path)?
        .parent()
        .ok_or_else(|| "CLI kurulum kökü bulunamadı".into())
}

fn bin_directory(path: &Path) -> Result<&Path> {
    path.parent()
        .ok_or_else(|| "CLI üst dizini bulunamadı".into())
}

struct Bin<'a> {
    path: &'a Path,
    identity: Handle,
    created: bool,
}

impl<'a> Bin<'a> {
    fn prepare(path: &'a Path) -> Result<Self> {
        let created = create_if_missing(path)?;
        let identity = Handle::from_path(path)?;
        Ok(Self { path, identity, created })
    }

    fn verify(&self) -> Result<()> {
        if Handle::from_path(self.path)? != self.identity {
            return Err(Conflict::Changed(self.path.into()).into());
        }
        Ok(())
    }

    fn prune(&self) -> Result<()> {
        if self.created {
            return self.verify().and_then(|()| remove_empty(self.path));
        }
        Ok(())
    }
}

fn create_if_missing(bin: &Path) -> Result<bool> {
    match fs::create_dir(bin) {
        Ok(()) => Ok(true),
        Err(error) => existing_directory(bin, error),
    }
}

fn existing_directory(bin: &Path, error: std::io::Error) -> Result<bool> {
    if error.kind() == ErrorKind::AlreadyExists && fs::symlink_metadata(bin)?.is_dir() {
        return Ok(false);
    }
    Err(error.into())
}

fn remove_empty(path: &Path) -> Result<()> {
    match fs::remove_dir(path) {
        Err(error) if error.kind() == ErrorKind::DirectoryNotEmpty => Ok(()),
        result => Ok(result?),
    }
}

pub(super) struct Target<'a> {
    pub(super) root: &'a LockedRoot,
    pub(super) path: &'a Path,
}

impl Target<'_> {
    pub(super) fn replace(
        self,
        expected: &[u8],
        install: impl FnOnce() -> Result<()>,
    ) -> Result<()> {
        let backup = self.backup()?;
        let prepare = Replacement::prepare(self, expected);
        let replacement = prepare.inspect_err(|_| discard(backup.as_ref()))?;
        replacement.finish(backup, install())
    }

    fn backup(&self) -> Result<Option<CliCopy>> {
        self.root.verify()?;
        let saved = backup_cli(self.path)?;
        self.check_backup(saved)
    }

    fn check_backup(&self, saved: Option<CliCopy>) -> Result<Option<CliCopy>> {
        match self.root.verify() {
            Ok(()) => Ok(saved),
            Err(change) => Err(retain_backup(saved, change)),
        }
    }
}

fn backup_cli(path: &Path) -> Result<Option<CliCopy>> {
    let save = |bytes: Vec<u8>| copy_cli(path, &bytes);
    read_cli(path)?.map(save).transpose()
}

fn copy_cli(path: &Path, bytes: &[u8]) -> Result<CliCopy> {
    let permissions = fs::metadata(path)?.permissions();
    let saved = NamedTempFile::new_in(installation_root(path)?)?.keep()?;
    CliCopy::write(saved, bytes, permissions)
}

fn discard(backup: Option<&CliCopy>) {
    if let Some(saved) = backup {
        drop(saved.remove());
    }
}

struct Replacement<'a> {
    path: &'a Path,
    expected: &'a [u8],
    bin: Bin<'a>,
    root: &'a LockedRoot,
}

impl<'a> Replacement<'a> {
    fn prepare(target: Target<'a>, expected: &'a [u8]) -> Result<Self> {
        let Target { path, root } = target;
        let bin = Bin::prepare(bin_directory(path)?)?;
        Ok(Self { path, expected, bin, root })
    }

    fn finish(&self, backup: Option<CliCopy>, installed: Result<()>) -> Result<()> {
        match self.root.verify() {
            Ok(()) => self.confirm(backup, installed),
            Err(change) => Err(detached_root(backup, installed, change)),
        }
    }

    fn confirm(&self, backup: Option<CliCopy>, installed: Result<()>) -> Result<()> {
        let verified = installed.and_then(|()| self.verify_installation());
        match verified {
            Ok(()) => Ok(discard(backup.as_ref())),
            Err(cause) => self.rollback(backup, cause),
        }
    }

    fn verify_installation(&self) -> Result<()> {
        if !is_current(self.path, self.expected)? {
            return Err(InvalidInstallation(self.path.into()).into());
        }
        self.bin.verify()
    }

    fn rollback(&self, backup: Option<CliCopy>, cause: Failure) -> Result<()> {
        match self.restore(backup) {
            Ok(()) => Err(cause),
            Err(source) => Err(RecoveryError { path: self.path.into(), cause, source }.into()),
        }
    }

    fn restore(&self, backup: Option<CliCopy>) -> Result<()> {
        match backup {
            Some(saved) => self.restore_previous(saved),
            None => self.remove_created(),
        }
    }

    fn restore_previous(&self, saved: CliCopy) -> Result<()> {
        match self.needs_restore(Some(&saved)) {
            Ok(true) => saved.restore(self.path),
            Ok(false) => saved.remove(),
            Err(error) => Err(keep_backup(saved, error)),
        }
    }

    fn needs_restore(&self, saved: Option<&CliCopy>) -> Result<bool> {
        let current = read_cli(self.path)?;
        self.bin.verify()?;
        self.should_restore(current.as_deref(), saved)
    }

    fn should_restore(&self, current: Option<&[u8]>, saved: Option<&CliCopy>) -> Result<bool> {
        match (current, saved) {
            (None, None) => Ok(false),
            (Some(bytes), Some(copy)) if copy.matches(bytes) => {
                self.repair_permissions(bytes, copy)
            }
            _ => self.verify(current).map(|()| true),
        }
    }

    fn repair_permissions(&self, bytes: &[u8], saved: &CliCopy) -> Result<bool> {
        Ok(bytes == self.expected && saved.permissions_changed(self.path)?)
    }

    fn remove_created(&self) -> Result<()> {
        if self.needs_restore(None)? {
            fs::remove_file(self.path)?;
        }
        self.bin.prune()
    }

    fn verify(&self, current: Option<&[u8]>) -> Result<()> {
        if current != Some(self.expected) {
            return Err(Conflict::Changed(self.path.to_owned()).into());
        }
        Ok(())
    }
}

fn keep_backup(file: CliCopy, cause: Failure) -> Failure {
    match file.verify() {
        Ok(()) => format!("{cause}. Yedek: {}", file.path().display()).into(),
        Err(error) => format!("{cause}. Yedek doğrulanamadı: {error}").into(),
    }
}

fn detached_root(backup: Option<CliCopy>, installed: Result<()>, change: Failure) -> Failure {
    let failure = |error| -> Failure { format!("{error}. {change}").into() };
    let reason = installed.err().map(failure).unwrap_or(change);
    retain_backup(backup, reason)
}

fn retain_backup(backup: Option<CliCopy>, reason: Failure) -> Failure {
    match backup {
        Some(file) => retain_old_file(file, reason),
        None => reason,
    }
}

fn retain_old_file(file: CliCopy, reason: Failure) -> Failure {
    let name = file.path().file_name().unwrap_or_default();
    let name = name.to_string_lossy();
    format!("{reason}. Önceki kurulum kökündeki yedek: {name}").into()
}
