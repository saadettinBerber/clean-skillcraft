mod backups;
mod directories;

use super::{FileUpdate, Result, SkillUpdate, ensure_missing, parent};
use crate::{install::root, ownership::read_destination_file};
use backups::{Backup, Backups};
use directories::Directories;
use std::{
    error::Error,
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};
use tempfile::TempDir;

type Undo<'a> = Box<dyn FnOnce(&mut Directories) -> Result<()> + 'a>;
type Failure = Box<dyn Error>;

#[derive(Default)]
pub(super) struct Journal<'a> {
    undo: Vec<Undo<'a>>,
    directories: Directories,
    backups: Backups,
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
        let root = self.prepare_file(skill, file)?;
        let published = file.replace(root, &mut self.backups)?;
        self.record(file.undo(root, published));
        Ok(())
    }

    fn prepare_file(&mut self, skill: &'a SkillUpdate, file: &FileUpdate) -> Result<&'a Path> {
        let path = skill.destination.join(&file.relative);
        self.ensure_dir(parent(&path)?)?;
        self.directories.watch(parent(&path)?)?;
        Ok(&skill.destination)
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
        let backup = self.backups.retire(path, base)?;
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

struct Published {
    backup: Option<Backup>,
    permissions: fs::Permissions,
}

impl Published {
    fn snapshot(file: &tempfile::NamedTempFile, backup: Option<Backup>) -> Result<Self> {
        let permissions = file.as_file().metadata()?.permissions();
        Ok(Self { backup, permissions })
    }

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
    fn replace(&self, root: &Path, backups: &mut Backups) -> Result<Published> {
        let path = root.join(&self.relative);
        let temporary = self.prepare(&path)?;
        let snapshot = Published::snapshot(&temporary, self.backup(root, backups)?)?;
        self.publish(temporary, &path).map(|()| snapshot)
    }

    fn backup(&self, root: &Path, backups: &mut Backups) -> Result<Option<Backup>> {
        self.check(root)?;
        let copy = |_| backups.copy(&root.join(&self.relative), parent(root)?);
        let backup = self.previous.as_ref().map(copy).transpose()?;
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

fn remove_empty(path: &Path) -> Result<bool> {
    fs::remove_dir(path).map(|()| true).or_else(if_occupied)
}

fn if_occupied(err: std::io::Error) -> Result<bool> {
    match err.kind() {
        ErrorKind::NotFound | ErrorKind::DirectoryNotEmpty => Ok(false),
        _ => Err(err.into()),
    }
}
