mod journal;

use super::{Applied, FileUpdate, Plan, SkillUpdate, ensure_missing};
use crate::{Result, locking::LockedRoot, ownership::Cleanup};
use journal::Journal;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
use tempfile::{NamedTempFile, tempdir_in};

impl Plan {
    pub(crate) fn apply(self) -> Result<Applied> {
        self.commit(|| Ok(()))?;
        Ok(Applied(self))
    }

    pub(crate) fn apply_update(
        mut self,
        locked: &LockedRoot,
        finish: impl FnOnce() -> Result<()>,
    ) -> Result<Applied> {
        locked.verify()?;
        self.roots.retain(|root| root != locked.path());
        self.commit(finish)?;
        Ok(Applied(self))
    }

    pub(super) fn commit(&self, finish: impl FnOnce() -> Result<()>) -> Result<()> {
        Journal::run(|directories| {
            directories.prepare_roots(&self.roots)?;
            self.commit_locked(finish)
        })
    }

    fn commit_locked(&self, finish: impl FnOnce() -> Result<()>) -> Result<()> {
        let _locks = crate::locking::lock_roots(&self.roots)?;
        self.check()?;
        Journal::run(|journal| self.publish(journal).and_then(|()| finish()))
    }

    fn publish<'a>(&'a self, journal: &mut Journal<'a>) -> Result<()> {
        self.skills.iter().try_for_each(|s| s.publish(journal))?;
        self.cleanup.check()?;
        self.cleanup.retire(journal)
    }
}

impl SkillUpdate {
    fn publish<'a>(&'a self, journal: &mut Journal<'a>) -> Result<()> {
        if self.is_new() {
            return self.publish_new(journal);
        }
        self.files.iter().try_for_each(|f| journal.write(self, f))
    }

    fn publish_new<'a>(&'a self, journal: &mut Journal<'a>) -> Result<()> {
        let staging = tempdir_in(parent(&self.destination)?)?;
        self.stage_all(staging.path())?;
        ensure_missing(&self.destination)?;
        journal.install(staging, self)
    }

    fn stage_all(&self, path: &Path) -> Result<()> {
        self.files.iter().try_for_each(|file| file.stage(path))
    }
}

impl FileUpdate {
    fn stage(&self, directory: &Path) -> Result<()> {
        let path = directory.join(&self.relative);
        fs::create_dir_all(parent(&path)?)?;
        self.persist(&path)
    }

    fn persist(&self, path: &Path) -> Result<()> {
        self.publish(self.prepare(path)?, path)
    }

    fn publish(&self, file: NamedTempFile, path: &Path) -> Result<()> {
        let result = self.save(file, path);
        result.map_err(|err| format!("{}: {err}", path.display()).into())
    }

    fn save(&self, file: NamedTempFile, path: &Path) -> std::io::Result<()> {
        match self.previous {
            Some(_) => file.persist(path).map(drop).map_err(Into::into),
            None => file.persist_noclobber(path).map(drop).map_err(Into::into),
        }
    }

    fn prepare(&self, path: &Path) -> Result<NamedTempFile> {
        let mut file = NamedTempFile::new_in(parent(path)?)?;
        file.write_all(&self.contents)?;
        file.as_file().set_permissions(self.permissions(path)?)?;
        Ok(file.as_file().sync_all().map(|()| file)?)
    }

    fn permissions(&self, path: &Path) -> Result<fs::Permissions> {
        match self.previous {
            Some(_) => Ok(fs::metadata(path)?.permissions()),
            None => Ok(self.source_permissions.clone()),
        }
    }
}

impl Cleanup {
    fn retire(&self, journal: &mut Journal<'_>) -> Result<()> {
        let mut entries = self.links().chain(self.files());
        let retire = |p: &PathBuf| journal.retire(p, self.backup_parent(p)?);
        entries.try_for_each(retire)?;
        self.directories().rev().try_for_each(|d| journal.prune(d))
    }

    fn backup_parent<'a>(&self, path: &'a Path) -> Result<&'a Path> {
        let mut parents = parent(path)?.ancestors();
        let available = parents.find(|p| self.directories().all(|dir| dir != p));
        available.ok_or_else(|| "Yedekleme dizini yok".into())
    }
}

fn parent(path: &Path) -> Result<&Path> {
    path.parent().ok_or_else(|| "Üst dizin yok".into())
}
