use super::{Cleanup, FileHash, Files, Removal, read_destination_file};
use crate::Result;
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

pub(crate) struct Obsolete<'a> {
    removal: Removal,
    name: &'a str,
    hashes: &'a BTreeSet<FileHash>,
}

pub(crate) fn obsolete_files<'a>(
    directory: &Path,
    previous: &'a Files,
    current: &Files,
) -> Result<Vec<Obsolete<'a>>> {
    let candidates = removed_names(directory, previous, current)?;
    let active = active_paths(directory, current, &candidates)?;
    let obsolete = candidates.into_iter().map(|file| file.unclaimed(&active));
    obsolete.filter_map(Result::transpose).collect()
}

fn removed_names<'a>(
    directory: &Path,
    previous: &'a Files,
    current: &Files,
) -> Result<Vec<Obsolete<'a>>> {
    let entries = previous.iter();
    let names = entries.filter(|(name, _)| !current.contains_key(*name));
    let files = names.map(|(name, hashes)| Obsolete::read(directory, name, hashes));
    files.filter_map(Result::transpose).collect()
}

fn active_paths(
    directory: &Path,
    current: &Files,
    candidates: &[Obsolete<'_>],
) -> Result<BTreeSet<PathBuf>> {
    if candidates.is_empty() {
        return Ok(BTreeSet::new());
    }
    existing_paths(directory, current)
}

fn existing_paths(directory: &Path, current: &Files) -> Result<BTreeSet<PathBuf>> {
    let resolve = |name: &String| existing_path(directory.join(name));
    let paths = current.keys().map(resolve);
    paths.filter_map(Result::transpose).collect()
}

fn existing_path(path: PathBuf) -> Result<Option<PathBuf>> {
    match fs::canonicalize(path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        result => Ok(Some(result?)),
    }
}

impl<'a> Obsolete<'a> {
    fn unclaimed(self, active: &BTreeSet<PathBuf>) -> Result<Option<Self>> {
        let path = fs::canonicalize(self.removal.path())?;
        Ok((!active.contains(&path)).then_some(self))
    }

    fn read(
        directory: &Path,
        name: &'a str,
        hashes: &'a BTreeSet<FileHash>,
    ) -> Result<Option<Self>> {
        let directory = directory.to_owned();
        let relative = PathBuf::from(name);
        let removal = Removal::read(directory, relative)?;
        Ok(removal.map(|removal| Self { removal, name, hashes }))
    }

    fn changed(&self) -> bool {
        !self.hashes.contains(&FileHash::of(&self.removal.previous))
    }

    fn protected_directory(&self) -> Option<&Path> {
        if self.removal.relative.ends_with("SKILL.md") && self.changed() {
            return self.removal.relative.parent();
        }
        None
    }

    fn keep(&self, protected: &[PathBuf]) -> bool {
        let path = &self.removal.relative;
        self.changed() || protected.iter().any(|dir| path.starts_with(dir))
    }
}

impl Removal {
    fn read(directory: PathBuf, relative: PathBuf) -> Result<Option<Self>> {
        let data = read_destination_file(&directory, &relative)?;
        Ok(data.map(|previous| Self { directory, relative, previous }))
    }
}

impl Cleanup {
    pub(crate) fn prune(&mut self, files: Vec<Obsolete<'_>>) -> Files {
        let protected = protected_directories(&files);
        let (keep, delete): (Vec<_>, _) = files.into_iter().partition(|file| file.keep(&protected));
        self.schedule(delete);
        keep.into_iter().map(|file| self.retain(file)).collect()
    }

    fn schedule(&mut self, files: Vec<Obsolete<'_>>) {
        for file in files {
            self.remove(file.removal);
        }
    }

    fn retain(&mut self, file: Obsolete<'_>) -> (String, BTreeSet<FileHash>) {
        self.protected.insert(file.removal.path());
        (file.name.to_owned(), file.hashes.clone())
    }
}

fn protected_directories(files: &[Obsolete<'_>]) -> Vec<PathBuf> {
    let protected = files.iter().filter_map(Obsolete::protected_directory);
    protected.map(Path::to_owned).collect()
}
