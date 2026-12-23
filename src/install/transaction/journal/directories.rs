use super::{FileUpdate, Result, parent, remove_empty, root};
use crate::ownership::Conflict;
use same_file::Handle;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

#[derive(Default)]
pub(super) struct Directories(BTreeMap<PathBuf, Watched>);

enum Watched {
    Identity(DirId),
    Replaced,
}

#[derive(PartialEq, Eq)]
struct DirId {
    #[cfg(unix)]
    dev: u64,
    #[cfg(unix)]
    ino: u64,
    #[cfg(not(unix))]
    handle: Handle,
}

impl DirId {
    #[cfg(unix)]
    fn from_path(path: &Path) -> Result<Self> {
        use std::os::unix::fs::MetadataExt;
        let meta = fs::metadata(path)?;
        Ok(Self { dev: meta.dev(), ino: meta.ino() })
    }

    #[cfg(not(unix))]
    fn from_path(path: &Path) -> Result<Self> {
        Ok(Self { handle: Handle::from_path(path)? })
    }
}

impl Watched {
    fn verify(&self, path: &Path, current: &DirId) -> Result<()> {
        match self {
            Self::Identity(expected) if expected == current => Ok(()),
            Self::Identity(_) | Self::Replaced => Err(Conflict::Changed(path.to_owned()).into()),
        }
    }
}

impl Directories {
    pub(super) fn watch(&mut self, path: &Path) -> Result<()> {
        self.remember(path.to_owned(), path)
    }

    fn remember(&mut self, destination: PathBuf, current: &Path) -> Result<()> {
        let id = DirId::from_path(current)?;
        self.record(destination, id)
    }

    fn record(&mut self, path: PathBuf, id: DirId) -> Result<()> {
        if let Some(expected) = self.0.get(&path) {
            expected.verify(&path, &id)?;
        }
        self.0.insert(path, Watched::Identity(id));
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
        match self.0.get(path) {
            None => Ok(()),
            Some(Watched::Replaced) => Err(Conflict::Changed(path.to_owned()).into()),
            Some(expected @ Watched::Identity(_)) => {
                expected.verify(path, &DirId::from_path(path)?)
            }
        }
    }

    pub(super) fn recreate(&mut self, path: PathBuf, permissions: fs::Permissions) -> Result<()> {
        self.verify(parent(&path)?)?;
        if let Err(error) = fs::create_dir(&path) {
            if error.kind() == ErrorKind::AlreadyExists {
                self.0.insert(path.clone(), Watched::Replaced);
                return Err(Conflict::Changed(path).into());
            }
            return Err(error.into());
        }
        self.0
            .insert(path.clone(), Watched::Identity(DirId::from_path(&path)?));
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
