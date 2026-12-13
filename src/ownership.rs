mod cleanup;
mod receipt;
mod retirement;

use crate::Result;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};
use thiserror::Error;

pub(crate) use cleanup::obsolete_files;
pub(crate) use receipt::{
    ENTRY, FileHash, Files, RECEIPT, Retired, SkillId, matches_recorded_entry, receipt,
    receipt_bytes, retired,
};
pub(crate) use retirement::Registry;

#[derive(Debug, Error, PartialEq, Eq)]
pub(crate) enum Conflict {
    #[error("{}: dosya güncelleme sırasında değişti", .0.display())]
    Changed(PathBuf),
    #[error("{}: geçersiz dosya veya bağlantı", .0.display())]
    InvalidFile(PathBuf),
    #[error("{}: dosya yerel olarak değiştirildi, üzerine yazmak için install --force kullanın", .0.display())]
    Modified(PathBuf),
    #[error("{}: kullanıcı dosyası korunuyor, üzerine yazmak için install --force kullanın", .0.display())]
    Unmanaged(PathBuf),
    #[error("{}: skill sahipliği doğrulanamadı; dosyalar korundu", .0.display())]
    UnknownOwner(PathBuf),
}

pub(crate) fn read_destination_file(directory: &Path, relative: &Path) -> Result<Option<Vec<u8>>> {
    if !regular_file(directory, relative)? {
        return Ok(None);
    }
    Ok(Some(fs::read(directory.join(relative))?))
}

fn regular_file(directory: &Path, relative: &Path) -> Result<bool> {
    let target = directory.join(relative);
    let mut prefix = directory.to_owned();
    let mut paths = relative.components().map(|part| advance(&mut prefix, part));
    paths.try_fold(true, |ok, p| Ok(ok && check_component(&p, &target)?))
}

fn advance(prefix: &mut PathBuf, part: std::path::Component<'_>) -> PathBuf {
    prefix.push(part);
    prefix.clone()
}

fn check_component(path: &Path, target: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(meta) => validate_type(path, target, meta),
        Err(error) => missing(error),
    }
}

fn validate_type(path: &Path, target: &Path, meta: fs::Metadata) -> Result<bool> {
    if (path == target && meta.is_file()) || (path != target && meta.is_dir()) {
        return Ok(true);
    }
    Err(Conflict::InvalidFile(path.to_owned()).into())
}

fn missing(error: std::io::Error) -> Result<bool> {
    if error.kind() == ErrorKind::NotFound {
        return Ok(false);
    }
    Err(error.into())
}

#[derive(Default)]
pub(crate) struct Cleanup {
    files: BTreeMap<PathBuf, Removal>,
    links: BTreeMap<PathBuf, retirement::RetiredLink>,
    evidence: BTreeMap<PathBuf, retirement::Evidence>,
    directories: BTreeSet<PathBuf>,
    protected: BTreeSet<PathBuf>,
}

struct Removal {
    directory: PathBuf,
    relative: PathBuf,
    previous: Vec<u8>,
}

impl Cleanup {
    pub(crate) fn files(&self) -> impl Iterator<Item = &PathBuf> {
        self.files.keys()
    }

    pub(crate) fn links(&self) -> impl Iterator<Item = &PathBuf> {
        self.links.keys()
    }

    pub(crate) fn directories(&self) -> impl DoubleEndedIterator<Item = &PathBuf> {
        self.directories.iter()
    }

    pub(crate) fn protected(&self) -> impl Iterator<Item = &PathBuf> {
        self.protected.iter()
    }

    pub(crate) fn check(&self) -> Result<()> {
        self.files.values().try_for_each(Removal::check)?;
        let mut links = self.links.iter();
        links.try_for_each(|(path, link)| link.check(path))?;
        self.check_ownership()
    }

    fn check_ownership(&self) -> Result<()> {
        let mut proofs = self.evidence.iter();
        proofs.try_for_each(|(path, proof)| proof.check(path))
    }

    fn remove(&mut self, file: Removal) {
        let path = file.directory.join(&file.relative);
        self.directories.extend(file.parents(&path));
        self.files.insert(path, file);
    }
}

impl Removal {
    fn parents<'a>(&'a self, path: &'a Path) -> impl Iterator<Item = PathBuf> + 'a {
        let folders = path.ancestors().skip(1);
        folders
            .take_while(|dir| dir.starts_with(&self.directory))
            .map(Path::to_owned)
    }

    fn check(&self) -> Result<()> {
        let current = read_destination_file(&self.directory, &self.relative)?;
        let root = fs::canonicalize(&self.directory)?;
        unchanged(&self.directory, &root, &self.directory)?;
        unchanged(&self.path(), current.as_ref(), Some(&self.previous))
    }

    fn path(&self) -> PathBuf {
        self.directory.join(&self.relative)
    }
}

pub(crate) fn unchanged<T: PartialEq>(path: &Path, actual: T, expected: T) -> Result<()> {
    if actual != expected {
        return Err(Conflict::Changed(path.to_owned()).into());
    }
    Ok(())
}

#[cfg(test)]
mod tests;
