use super::{FileUpdate, Result, SkillUpdate, ensure_missing, parent};
use crate::{install::root, ownership::read_destination_file};
use std::{
    error::Error,
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};
use tempfile::{TempDir, tempdir_in};

type Undo<'a> = Box<dyn FnOnce() -> Result<()> + 'a>;
type Failure = Box<dyn Error>;

#[derive(Default)]
pub(super) struct Journal<'a>(Vec<Undo<'a>>);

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
        fs::rename(staging.path(), &skill.destination)?;
        let root = &skill.destination;
        self.track_installation(root, &skill.files);
        Ok(())
    }

    fn track_installation(&mut self, root: &'a Path, files: &'a [FileUpdate]) {
        for file in files {
            self.record(move || prune_parents(root, &file.relative));
            self.record(move || file.remove_created(root));
        }
    }

    pub(super) fn write(&mut self, skill: &'a SkillUpdate, file: &'a FileUpdate) -> Result<()> {
        let root = &skill.destination;
        self.ensure_dir(parent(&root.join(&file.relative))?)?;
        let record_backup = |backup| self.record(move || file.restore(root, backup));
        file.replace(root).map(record_backup)
    }

    fn record(&mut self, restore: impl FnOnce() -> Result<()> + 'a) {
        self.0.push(Box::new(restore));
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
        self.record(move || remove_created_dir(&path));
        Ok(())
    }

    pub(super) fn retire(&mut self, path: &Path, base: &Path) -> Result<()> {
        let backup = Backup::new(path, base)?;
        fs::rename(path, backup.saved())?;
        self.record(move || backup.recover());
        Ok(())
    }

    pub(super) fn prune(&mut self, path: &Path) -> Result<()> {
        let permissions = fs::metadata(path)?.permissions();
        let original = path.to_owned();
        let restore = move || recreate(original, permissions);
        self.record_pruned(path, restore)
    }

    fn record_pruned(
        &mut self,
        path: &Path,
        restore: impl FnOnce() -> Result<()> + 'a,
    ) -> Result<()> {
        if remove_empty(path)? {
            self.record(restore);
        }
        Ok(())
    }

    fn rollback(self, cause: Failure) -> Failure {
        let steps = self.0.into_iter().rev();
        let failures = steps.filter_map(|restore| restore().err());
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

    fn recover(self) -> Result<()> {
        let available = ensure_missing(&self.path);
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
        let backup = original.map(|_| copy_original(path)).transpose()?;
        self.check(root).map(|()| backup)
    }

    fn restore(&self, root: &Path, backup: Option<Backup>) -> Result<()> {
        match backup {
            Some(original) => original.restore(self.unchanged(root)),
            None => self.remove_created(root),
        }
    }

    fn unchanged(&self, root: &Path) -> Result<()> {
        root::verify(root)?;
        let current = read_destination_file(root, &self.relative)?;
        let path = root.join(&self.relative);
        crate::ownership::unchanged(&path, current.as_ref(), Some(&self.contents))
    }

    fn remove_created(&self, root: &Path) -> Result<()> {
        self.unchanged(root)?;
        Ok(fs::remove_file(root.join(&self.relative))?)
    }
}

fn copy_original(path: &Path) -> Result<Backup> {
    let backup = Backup::new(path, parent(path)?)?;
    fs::copy(path, backup.saved())?;
    Ok(backup)
}

fn prune_parents(root: &Path, relative: &Path) -> Result<()> {
    let mut dirs = parent(relative)?.ancestors();
    dirs.try_for_each(|dir| remove_created_dir(&root.join(dir)))
}

fn remove_created_dir(path: &Path) -> Result<()> {
    root::verify(path)?;
    remove_empty(path).map(drop)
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

fn recreate(path: PathBuf, permissions: fs::Permissions) -> Result<()> {
    root::verify(parent(&path)?)?;
    fs::create_dir(&path)?;
    Ok(fs::set_permissions(path, permissions)?)
}
