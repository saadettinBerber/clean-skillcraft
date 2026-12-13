use super::{Directories, Failure, Result, directories, ensure_missing, parent, root};
use crate::ownership::{Conflict, FileHash, unchanged};
use same_file::Handle;
use std::{
    collections::{BTreeMap, btree_map::Entry},
    ffi::OsString,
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
    slot: Slot,
}

struct Slot {
    saved: TempPath,
    storage: Rc<Storage>,
    state: State,
}

enum State {
    Reserved(Handle),
    Stored(Contents),
}

#[derive(PartialEq)]
enum Contents {
    File(FileHash),
    Link(OsString),
}

impl Backups {
    pub(super) fn retire(&mut self, path: &Path, base: &Path) -> Result<Backup> {
        self.reserve(base)?
            .fill(path, |src, dst| fs::rename(src, dst))
    }

    pub(super) fn copy(&mut self, path: &Path, base: &Path) -> Result<Backup> {
        let slot = self.reserve(base)?;
        let backup = slot.fill(path, |src, dst| fs::copy(src, dst))?;
        backup.slot.verify()?;
        Ok(backup)
    }

    fn reserve(&mut self, base: &Path) -> Result<Slot> {
        let storage = self.storage(base)?;
        let (file, saved) = storage.slot()?.into_parts();
        let state = State::Reserved(Handle::from_file(file)?);
        Ok(Slot { saved, storage, state })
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

    fn slot(&self) -> Result<NamedTempFile> {
        self.verify()?;
        Ok(NamedTempFile::new_in(&self.directory)?)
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
            return Ok(Self::Link(fs::read_link(path)?.into_os_string()));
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
        self.slot.verify()?;
        Ok(fs::rename(&self.slot.saved, &self.path)?)
    }

    fn keep(mut self, error: Failure) -> Failure {
        self.slot.saved.disable_cleanup(true);
        let recovery = self.recovery_message();
        format!("{}: {error}, {recovery}", self.path.display()).into()
    }

    fn recovery_message(&self) -> String {
        match self.slot.verify() {
            Ok(()) => format!("yedek: {}", self.slot.saved.display()),
            Err(cause) => format!("yedek doğrulanamadı ({cause})"),
        }
    }
}

impl Slot {
    fn fill<T>(
        mut self,
        path: &Path,
        save: impl FnOnce(&Path, &Path) -> std::io::Result<T>,
    ) -> Result<Backup> {
        let original = Contents::read(path)?;
        save(path, self.verified_path()?)?;
        self.state = State::Stored(original);
        Ok(Backup { path: path.into(), slot: self })
    }

    fn verified_path(&self) -> Result<&Path> {
        self.verify()?;
        Ok(&self.saved)
    }

    fn verify(&self) -> Result<()> {
        self.storage.verify()?;
        self.verify_entry()
    }

    fn verify_entry(&self) -> Result<()> {
        match &self.state {
            State::Reserved(id) => self.verify_reservation(id),
            State::Stored(old) => unchanged(&self.saved, &Contents::read(&self.saved)?, old),
        }
    }

    fn verify_reservation(&self, id: &Handle) -> Result<()> {
        root::verify(&self.saved)?;
        directories::compare(&self.saved, id, &Handle::from_path(&self.saved)?)
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        if self.verify().is_err() {
            self.saved.disable_cleanup(true);
        }
    }
}

#[cfg(test)]
mod tests;
