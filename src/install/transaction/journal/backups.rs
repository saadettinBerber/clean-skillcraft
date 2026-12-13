use super::{Directories, Failure, Result, directories, ensure_missing, parent, root};
use crate::ownership::{Conflict, FileHash, unchanged};
use same_file::Handle;
use std::{
    collections::{BTreeMap, btree_map::Entry},
    fs,
    path::{Path, PathBuf},
    rc::Rc,
};
use tempfile::{NamedTempFile, TempPath, tempdir_in};

#[derive(Default)]
pub(super) struct Backups(BTreeMap<PathBuf, Rc<Storage>>);

struct Storage {
    directory: PathBuf,
    identity: Handle,
}

pub(super) struct Backup {
    path: PathBuf,
    saved: TempPath,
    storage: Rc<Storage>,
    original: Contents,
}

#[derive(PartialEq)]
enum Contents {
    File(FileHash),
    Link(PathBuf),
}

impl Backups {
    pub(super) fn retire(&mut self, path: &Path, base: &Path) -> Result<Backup> {
        let backup = self.reserve(path, base)?;
        fs::rename(path, &backup.saved)?;
        Ok(backup)
    }

    pub(super) fn copy(&mut self, path: &Path, base: &Path) -> Result<Backup> {
        let backup = self.reserve(path, base)?;
        fs::copy(path, &backup.saved)?;
        backup.verify_saved()?;
        Ok(backup)
    }

    fn reserve(&mut self, path: &Path, base: &Path) -> Result<Backup> {
        let original = Contents::read(path)?;
        let storage = self.storage(base)?;
        let saved = storage.slot()?;
        Ok(Backup { path: path.into(), saved, storage, original })
    }

    fn storage(&mut self, base: &Path) -> Result<Rc<Storage>> {
        match self.0.entry(base.to_owned()) {
            Entry::Occupied(e) => Ok(e.get().clone()),
            Entry::Vacant(e) => Ok(e.insert(Rc::new(Storage::new(base)?)).clone()),
        }
    }
}

impl Storage {
    fn new(base: &Path) -> Result<Self> {
        let directory = tempdir_in(base)?;
        let identity = Handle::from_path(directory.path())?;
        Ok(Self { directory: directory.keep(), identity })
    }

    fn slot(&self) -> Result<TempPath> {
        self.verify()?;
        Ok(NamedTempFile::new_in(&self.directory)?.into_temp_path())
    }

    fn verify(&self) -> Result<()> {
        let path = &self.directory;
        root::verify(path)?;
        directories::compare(path, &self.identity, &Handle::from_path(path)?)
    }
}

impl Drop for Storage {
    fn drop(&mut self) {
        if self.verify().is_ok() {
            // Recovery copies and unrecognized entries must outlive the journal.
            drop(fs::remove_dir(&self.directory));
        }
    }
}

impl Contents {
    fn read(path: &Path) -> Result<Self> {
        let kind = fs::symlink_metadata(path)?.file_type();
        Self::from_path(path, kind)
    }

    fn from_path(path: &Path, kind: fs::FileType) -> Result<Self> {
        if kind.is_symlink() {
            return Ok(Self::Link(fs::read_link(path)?));
        }
        Self::regular_file(path, kind)
    }

    fn regular_file(path: &Path, kind: fs::FileType) -> Result<Self> {
        if !kind.is_file() {
            return Err(Conflict::InvalidFile(path.into()).into());
        }
        Ok(Self::File(FileHash::of(&fs::read(path)?)))
    }
}

impl Backup {
    pub(super) fn recover(self, dirs: &Directories) -> Result<()> {
        let check = parent(&self.path).and_then(|dir| dirs.verify(dir));
        let available = check.and_then(|()| ensure_missing(&self.path));
        self.restore(available)
    }

    pub(super) fn restore(self, check: Result<()>) -> Result<()> {
        let result = check.and_then(|()| self.restore_file());
        result.map_err(|err| self.keep(err))
    }

    fn restore_file(&self) -> Result<()> {
        root::verify(parent(&self.path)?)?;
        self.verify_saved()?;
        Ok(fs::rename(&self.saved, &self.path)?)
    }

    fn verify_saved(&self) -> Result<()> {
        self.storage.verify()?;
        let current = Contents::read(&self.saved)?;
        unchanged(&self.saved, &current, &self.original)
    }

    fn keep(mut self, error: Failure) -> Failure {
        self.saved.disable_cleanup(true);
        let recovery = self.recovery_message();
        format!("{}: {error}, {recovery}", self.path.display()).into()
    }

    fn recovery_message(&self) -> String {
        match self.verify_saved() {
            Ok(()) => format!("yedek: {}", self.saved.display()),
            Err(cause) => format!("yedek doğrulanamadı ({cause})"),
        }
    }
}

impl Drop for Backup {
    fn drop(&mut self) {
        if self.verify_saved().is_err() {
            self.saved.disable_cleanup(true);
        }
    }
}

#[cfg(test)]
mod tests;
