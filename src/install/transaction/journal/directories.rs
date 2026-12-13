use super::{FileUpdate, Result, parent, remove_empty, root};
use crate::ownership::Conflict;
use same_file::Handle;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

#[derive(Default)]
pub(super) struct Directories(BTreeMap<PathBuf, Handle>);

impl Directories {
    pub(super) fn watch(&mut self, path: &Path) -> Result<()> {
        self.remember(path.to_owned(), path)
    }

    fn remember(&mut self, destination: PathBuf, current: &Path) -> Result<()> {
        let handle = Handle::from_path(current)?;
        self.record(destination, handle)
    }

    fn record(&mut self, path: PathBuf, handle: Handle) -> Result<()> {
        let check = |id| compare(&path, id, &handle);
        self.0.get(&path).map_or(Ok(()), check)?;
        self.0.insert(path, handle);
        Ok(())
    }

    pub(super) fn staged(
        &mut self,
        staging: &Path,
        skill: &super::SkillUpdate,
    ) -> Result<Vec<PathBuf>> {
        let folders = staged_directories(&skill.files)?;
        let target = &skill.destination;
        let stage = |dir: PathBuf| self.stage(target.join(&dir), staging.join(dir));
        folders.into_iter().map(stage).collect()
    }

    fn stage(&mut self, destination: PathBuf, current: PathBuf) -> Result<PathBuf> {
        self.remember(destination.clone(), &current)?;
        Ok(destination)
    }

    pub(super) fn verify(&self, path: &Path) -> Result<()> {
        root::verify(path)?;
        let mut ancestors = path.ancestors();
        ancestors.try_for_each(|dir| self.verify_watched(dir))
    }

    fn verify_watched(&self, path: &Path) -> Result<()> {
        let expected = self.0.get(path);
        let check = |id| compare(path, id, &Handle::from_path(path)?);
        expected.map_or(Ok(()), check)
    }

    pub(super) fn recreate(&mut self, path: PathBuf, permissions: fs::Permissions) -> Result<()> {
        self.verify(parent(&path)?)?;
        fs::create_dir(&path)?;
        self.0.insert(path.clone(), Handle::from_path(&path)?);
        Ok(fs::set_permissions(path, permissions)?)
    }

    pub(super) fn remove(&self, path: &Path) -> Result<()> {
        self.verify(path)?;
        remove_empty(path).map(drop)
    }
}

fn staged_directories(files: &[FileUpdate]) -> Result<BTreeSet<PathBuf>> {
    let directories = files.iter().map(|file| parent(&file.relative));
    let parents = directories.collect::<Result<Vec<_>>>()?;
    let ancestors = parents.into_iter().flat_map(Path::ancestors);
    Ok(ancestors.map(Path::to_owned).collect())
}

pub(super) fn compare(path: &Path, expected: &Handle, current: &Handle) -> Result<()> {
    if expected != current {
        return Err(Conflict::Changed(path.to_owned()).into());
    }
    Ok(())
}
