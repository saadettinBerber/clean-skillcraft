mod directories;

use super::{FileUpdate, Result, SkillUpdate, ensure_missing, parent};
use crate::{install::root, ownership::read_destination_file};
use directories::Directories;
use same_file::Handle;
use std::{
    error::Error,
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};
use tempfile::{TempDir, tempdir_in};

type Undo<'a> = Box<dyn FnOnce(&mut Directories) -> Result<()> + 'a>;
type Failure = Box<dyn Error>;

#[derive(Default)]
pub(super) struct Journal<'a> {
    undo: Vec<Undo<'a>>,
    directories: Directories,
}

struct Backup {
    path: PathBuf,
    storage: TempDir,
    identity: Handle,
    kind: fs::FileType,
}

impl<'a> Journal<'a> {
    pub(super) fn run(action: impl FnOnce(&mut Self) -> Result<()>) -> Result<()> {
        let mut journal = Self::default();
        action(&mut journal).map_err(|error| journal.rollback(error))
    }

    pub(super) fn prepare_roots(&mut self, roots: &[PathBuf]) -> Result<()> {
        roots.iter().try_for_each(|path| self.ensure_dir(path))
    }

    pub(super) fn install(&mut self, staging: TempDir, skill: &'a SkillUpdate) -> Result<()> {
        let folders = self.directories.staged(staging.path(), skill)?;
        fs::rename(staging.path(), &skill.destination)?;
        self.track_installation(skill, folders);
        Ok(())
    }

    fn track_installation(&mut self, skill: &'a SkillUpdate, folders: Vec<PathBuf>) {
        let track = |path| self.track_directory(path);
        folders.into_iter().for_each(track);
        let undo = |file: &'a FileUpdate| self.record(file.undo_new(&skill.destination));
        skill.files.iter().for_each(undo);
    }

    fn track_directory(&mut self, path: PathBuf) {
        self.record(move |dirs| dirs.remove(&path));
    }

    pub(super) fn write(&mut self, skill: &'a SkillUpdate, file: &'a FileUpdate) -> Result<()> {
        let root = &skill.destination;
        self.prepare_file(root, file)?;
        let record = |published| self.record(file.undo(root, published));
        file.replace(root).map(record)
    }

    fn prepare_file(&mut self, root: &Path, file: &FileUpdate) -> Result<()> {
        let path = root.join(&file.relative);
        self.ensure_dir(parent(&path)?)?;
        self.directories.watch(parent(&path)?)
    }

    fn record(&mut self, restore: impl FnOnce(&mut Directories) -> Result<()> + 'a) {
        self.undo.push(Box::new(restore));
    }

    fn ensure_dir(&mut self, dir: &Path) -> Result<()> {
        if !dir.try_exists()? {
            self.create_dir(dir.to_owned())?;
        }
        root::verify(dir)
    }

    fn create_dir(&mut self, path: PathBuf) -> Result<()> {
        self.ensure_dir(parent(&path)?)?;
        fs::create_dir(&path)?;
        let created = self.directories.watch(&path);
        created.map(|()| self.track_directory(path))
    }

    pub(super) fn retire(&mut self, path: &Path, base: &Path) -> Result<()> {
        self.directories.watch(parent(path)?)?;
        let backup = move_original(path, base)?;
        self.record(move |dirs| backup.recover(dirs));
        Ok(())
    }

    pub(super) fn prune(&mut self, path: &Path) -> Result<()> {
        self.directories.watch(parent(path)?)?;
        self.directories.watch(path)?;
        let permissions = fs::metadata(path)?.permissions();
        self.record_pruned(path.to_owned(), permissions)
    }

    fn record_pruned(&mut self, path: PathBuf, permissions: fs::Permissions) -> Result<()> {
        if remove_empty(&path)? {
            self.record(move |dirs| dirs.recreate(path, permissions));
        }
        Ok(())
    }

    fn rollback(mut self, cause: Failure) -> Failure {
        let steps = self.undo.into_iter().rev();
        let failures = steps.filter_map(|restore| restore(&mut self.directories).err());
        failures.fold(cause, combine_errors)
    }
}

fn combine_errors(cause: Failure, failure: Failure) -> Failure {
    format!("{cause}; geri alma hatası: {failure}").into()
}

impl Backup {
    fn new(path: &Path, base: &Path) -> Result<Self> {
        let storage = tempdir_in(base)?;
        let kind = fs::symlink_metadata(path)?.file_type();
        let identity = Handle::from_path(storage.path())?;
        Ok(Self { path: path.into(), storage, identity, kind })
    }

    fn saved(&self) -> PathBuf {
        self.storage.path().join("original")
    }

    fn recover(self, dirs: &Directories) -> Result<()> {
        let check = parent(&self.path).and_then(|dir| dirs.verify(dir));
        let available = check.and_then(|()| ensure_missing(&self.path));
        self.restore(available)
    }

    fn restore(self, check: Result<()>) -> Result<()> {
        let result = check.and_then(|()| self.restore_file());
        result.map_err(|err| self.keep(err))
    }

    fn restore_file(&self) -> Result<()> {
        root::verify(parent(&self.path)?)?;
        self.verify_saved()?;
        Ok(fs::rename(self.saved(), &self.path)?)
    }

    fn verify_storage(&self) -> Result<()> {
        let path = self.storage.path();
        root::verify(path)?;
        directories::compare(path, &self.identity, &Handle::from_path(path)?)
    }

    fn verify_saved(&self) -> Result<()> {
        self.verify_storage()?;
        let original = self.saved();
        self.check_kind(fs::symlink_metadata(&original)?)?;
        verify_readable(&original)
    }

    fn check_kind(&self, metadata: fs::Metadata) -> Result<()> {
        if metadata.file_type() != self.kind {
            return Err(crate::ownership::Conflict::InvalidFile(self.saved()).into());
        }
        Ok(())
    }

    fn safe_cleanup(&self) -> Result<()> {
        self.verify_storage()?;
        let metadata = fs::symlink_metadata(self.saved());
        let present = metadata.map_or_else(missing_original, |m| Ok(Some(m)))?;
        present.map_or(Ok(()), |m| self.check_kind(m))
    }

    fn keep(mut self, error: Failure) -> Failure {
        self.storage.disable_cleanup(true);
        let recovery = self.recovery_message();
        format!("{}: {error}, {recovery}", self.path.display()).into()
    }

    fn recovery_message(&self) -> String {
        match self.verify_saved() {
            Ok(()) => format!("yedek: {}", self.saved().display()),
            Err(cause) => format!("yedek doğrulanamadı ({cause})"),
        }
    }
}

impl Drop for Backup {
    fn drop(&mut self) {
        if self.safe_cleanup().is_err() {
            self.storage.disable_cleanup(true);
        }
    }
}

fn missing_original(error: std::io::Error) -> Result<Option<fs::Metadata>> {
    match error.kind() {
        ErrorKind::NotFound => Ok(None),
        _ => Err(error.into()),
    }
}

fn verify_readable(path: &Path) -> Result<()> {
    if fs::symlink_metadata(path)?.is_symlink() {
        return Ok(fs::read_link(path).map(drop)?);
    }
    Ok(fs::File::open(path).map(drop)?)
}

struct Published {
    backup: Option<Backup>,
    permissions: fs::Permissions,
}

impl Published {
    fn verify_permissions(&self, path: &Path) -> Result<()> {
        if fs::metadata(path)?.permissions() != self.permissions {
            return Err(crate::ownership::Conflict::Changed(path.to_owned()).into());
        }
        Ok(())
    }

    fn restore(self, path: &Path, check: Result<()>) -> Result<()> {
        let safe = check.and_then(|()| self.verify_permissions(path));
        restore_file(path, self.backup, safe)
    }
}

impl FileUpdate {
    fn replace(&self, root: &Path) -> Result<Published> {
        let path = root.join(&self.relative);
        let temporary = self.prepare(&path)?;
        let state = self.snapshot(root, &temporary)?;
        self.publish(temporary, &path).map(|()| state)
    }

    fn snapshot(&self, root: &Path, temporary: &tempfile::NamedTempFile) -> Result<Published> {
        let permissions = temporary.as_file().metadata()?.permissions();
        let backup = self.backup(root, &root.join(&self.relative))?;
        Ok(Published { backup, permissions })
    }

    fn backup(&self, root: &Path, path: &Path) -> Result<Option<Backup>> {
        self.check(root)?;
        let original = self.previous.as_ref();
        let backup = original.map(|_| copy_original(root, path)).transpose()?;
        self.check(root).map(|()| backup)
    }

    fn undo_new<'a>(&'a self, root: &'a Path) -> impl FnOnce(&mut Directories) -> Result<()> + 'a {
        let permissions = self.source_permissions.clone();
        self.undo(root, Published { backup: None, permissions })
    }

    fn undo<'a>(
        &'a self,
        root: &'a Path,
        published: Published,
    ) -> impl FnOnce(&mut Directories) -> Result<()> + 'a {
        move |dirs| {
            let check = self.check_undo(dirs, root);
            published.restore(&root.join(&self.relative), check)
        }
    }

    fn check_undo(&self, dirs: &Directories, root: &Path) -> Result<()> {
        let path = root.join(&self.relative);
        dirs.verify(parent(&path)?)?;
        self.unchanged(root)
    }

    fn unchanged(&self, root: &Path) -> Result<()> {
        let current = read_destination_file(root, &self.relative)?;
        let path = root.join(&self.relative);
        crate::ownership::unchanged(&path, current.as_ref(), Some(&self.contents))
    }
}

fn restore_file(path: &Path, backup: Option<Backup>, check: Result<()>) -> Result<()> {
    match backup {
        Some(original) => original.restore(check),
        None => check.and_then(|()| Ok(fs::remove_file(path)?)),
    }
}

fn move_original(path: &Path, base: &Path) -> Result<Backup> {
    let backup = Backup::new(path, base)?;
    fs::rename(path, backup.saved())?;
    Ok(backup)
}

fn copy_original(skill: &Path, path: &Path) -> Result<Backup> {
    let backup = Backup::new(path, parent(skill)?)?;
    fs::copy(path, backup.saved())?;
    Ok(backup)
}

fn remove_empty(path: &Path) -> Result<bool> {
    fs::remove_dir(path).map(|()| true).or_else(if_occupied)
}

fn if_occupied(err: std::io::Error) -> Result<bool> {
    match err.kind() {
        ErrorKind::NotFound | ErrorKind::DirectoryNotEmpty => Ok(false),
        _ => Err(err.into()),
    }
}
