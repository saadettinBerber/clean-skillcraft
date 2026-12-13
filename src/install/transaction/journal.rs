mod directories;

use super::{FileUpdate, Result, SkillUpdate, ensure_missing, parent};
use crate::{install::root, ownership::read_destination_file};
use directories::Directories;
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
        let undo = |file: &'a FileUpdate| self.record(file.undo(&skill.destination, None));
        skill.files.iter().for_each(undo);
    }

    fn track_directory(&mut self, path: PathBuf) {
        self.record(move |dirs| dirs.remove(&path));
    }

    pub(super) fn write(&mut self, skill: &'a SkillUpdate, file: &'a FileUpdate) -> Result<()> {
        let root = &skill.destination;
        self.prepare_file(root, file)?;
        let record = |backup| self.record(file.undo(root, backup));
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
        let path = path.to_owned();
        Ok(Self { path, storage })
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
        root::verify(self.storage.path())?;
        Ok(fs::rename(self.saved(), &self.path)?)
    }

    fn keep(self, error: Failure) -> Failure {
        let original = self.storage.keep().join("original");
        let target = self.path.display();
        format!("{target}: {error}, yedek: {}", original.display()).into()
    }
}

impl FileUpdate {
    fn replace(&self, root: &Path) -> Result<Option<Backup>> {
        let path = root.join(&self.relative);
        let temporary = self.prepare(&path)?;
        let backup = self.backup(root, &path)?;
        self.publish(temporary, &path).map(|()| backup)
    }

    fn backup(&self, root: &Path, path: &Path) -> Result<Option<Backup>> {
        self.check(root)?;
        let original = self.previous.as_ref();
        let backup = original.map(|_| copy_original(root, path)).transpose()?;
        self.check(root).map(|()| backup)
    }

    fn undo<'a>(
        &'a self,
        root: &'a Path,
        backup: Option<Backup>,
    ) -> impl FnOnce(&mut Directories) -> Result<()> + 'a {
        move |dirs| {
            let check = self.check_undo(dirs, root);
            restore_file(&root.join(&self.relative), backup, check)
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
