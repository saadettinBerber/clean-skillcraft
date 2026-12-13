use super::{
    Cleanup, FileHash, Files, RECEIPT, Removal, Retired, SkillId, obsolete_files,
    read_destination_file, receipt,
};
use crate::Result;
use std::{
    collections::BTreeSet,
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

pub(crate) struct Registry {
    pub(crate) source: PathBuf,
    pub(crate) active: BTreeSet<SkillId>,
    pub(crate) legacy: Retired,
}

struct Candidate<'a> {
    registry: &'a Registry,
    name: SkillId,
    path: PathBuf,
}

struct OwnedFiles {
    files: Files,
    receipt: Option<Vec<u8>>,
}

impl Cleanup {
    pub(crate) fn retired_root(&mut self, root: &Path, registry: &Registry) -> Result<bool> {
        if !root.try_exists()? {
            return Ok(false);
        }
        self.scan(&fs::canonicalize(root)?, registry)
    }

    fn scan(&mut self, root: &Path, registry: &Registry) -> Result<bool> {
        let entries = fs::read_dir(root)?;
        let mut retired = entries.map(|entry| self.retire_entry(entry?, registry));
        retired.try_fold(false, |owned, result| Ok(result? || owned))
    }

    fn retire_entry(&mut self, entry: fs::DirEntry, registry: &Registry) -> Result<bool> {
        match registry.candidate(&entry)? {
            Some(candidate) => self.retire_candidate(candidate, entry.file_type()?),
            None => Ok(false),
        }
    }

    fn retire_candidate(&mut self, candidate: Candidate<'_>, kind: fs::FileType) -> Result<bool> {
        if candidate.retire(self, kind)? {
            return Ok(true);
        }
        self.preserve(candidate.path)
    }

    fn link(&mut self, path: PathBuf, target: PathBuf) -> Result<bool> {
        self.links.insert(path, target);
        Ok(true)
    }

    fn preserve(&mut self, path: PathBuf) -> Result<bool> {
        self.protected.insert(path);
        Ok(false)
    }
}

impl Registry {
    fn candidate(&self, entry: &fs::DirEntry) -> Result<Option<Candidate<'_>>> {
        let path = entry.path();
        let name = entry.file_name().into_string().ok();
        let retired = name.filter(|id| self.retired(id, &path));
        retired.map(|id| self.named(id, path)).transpose()
    }

    fn retired(&self, name: &str, path: &Path) -> bool {
        !self.active.contains(name)
            && (self.legacy.contains_key(name) || path.join(RECEIPT).is_file())
    }

    fn named(&self, id: String, path: PathBuf) -> Result<Candidate<'_>> {
        let name = SkillId::try_from(id)?;
        Ok(Candidate { registry: self, name, path })
    }
}

impl Candidate<'_> {
    fn retire(&self, cleanup: &mut Cleanup, kind: fs::FileType) -> Result<bool> {
        if kind.is_symlink() {
            return self.retire_link(cleanup, fs::read_link(&self.path)?);
        }
        Ok(kind.is_dir() && self.retire_directory(cleanup)?)
    }

    fn retire_directory(&self, cleanup: &mut Cleanup) -> Result<bool> {
        let Some(owned) = self.owned_files(&self.path)? else {
            return Ok(false);
        };
        owned.remove(&self.path, cleanup)
    }

    fn retire_link(&self, cleanup: &mut Cleanup, link: PathBuf) -> Result<bool> {
        if !self.link_is_owned()? {
            return Ok(false);
        }
        cleanup.link(self.path.clone(), link)
    }

    fn link_is_owned(&self) -> Result<bool> {
        match resolve_link(&self.path, 40) {
            Ok(target) => self.owns_target(&target),
            Err(_) => Ok(false),
        }
    }

    fn owns_target(&self, path: &Path) -> Result<bool> {
        let retired_path = self.registry.source.join("skills").join(&self.name);
        Ok(path == retired_path || (path.is_dir() && self.owned_files(path)?.is_some()))
    }

    fn owned_files(&self, path: &Path) -> Result<Option<OwnedFiles>> {
        let receipt = read_destination_file(path, Path::new(RECEIPT))?;
        let files = self.previous(receipt.as_deref())?;
        let entry = read_destination_file(path, Path::new("SKILL.md"))?;
        Ok(OwnedFiles::verified(files, receipt, entry.as_deref()))
    }

    fn previous(&self, bytes: Option<&[u8]>) -> Result<Option<Files>> {
        match bytes {
            Some(data) => Ok(Some(receipt(data, &self.name)?)),
            None => Ok(self.registry.legacy.get(&self.name).cloned()),
        }
    }
}

impl OwnedFiles {
    fn verified(
        files: Option<Files>,
        receipt: Option<Vec<u8>>,
        entry: Option<&[u8]>,
    ) -> Option<Self> {
        let owned = Self { files: files?, receipt };
        owned.matches(entry).then_some(owned)
    }

    fn matches(&self, entry: Option<&[u8]>) -> bool {
        match entry {
            Some(data) => self.matches_entry(data),
            None => self.receipt.is_some(),
        }
    }

    fn matches_entry(&self, data: &[u8]) -> bool {
        let digest = FileHash::of(data);
        self.files
            .get("SKILL.md")
            .is_some_and(|hashes| hashes.contains(&digest))
    }

    fn remove(self, path: &Path, cleanup: &mut Cleanup) -> Result<bool> {
        let obsolete = obsolete_files(path, &self.files, &Files::new())?;
        let retained = cleanup.prune(obsolete);
        let receipt = self.receipt.filter(|_| retained.is_empty());
        remove_receipt(cleanup, path, receipt)
    }
}

fn remove_receipt(cleanup: &mut Cleanup, path: &Path, data: Option<Vec<u8>>) -> Result<bool> {
    if let Some(previous) = data {
        cleanup.remove(Removal { directory: path.to_owned(), relative: RECEIPT.into(), previous });
    }
    Ok(true)
}

fn resolve_link(path: &Path, remaining: u8) -> Result<PathBuf> {
    let parent = fs::canonicalize(path.parent().ok_or("Bağlantı klasörü yok")?)?;
    let path = parent.join(path.file_name().ok_or("Bağlantı adı yok")?);
    let follow = |next: PathBuf| resolve_link(&parent.join(next), remaining - 1);
    link_target(&path, remaining)?.map_or(Ok(path), follow)
}

fn link_target(path: &Path, remaining: u8) -> Result<Option<PathBuf>> {
    if remaining == 0 {
        return Err("Skill bağlantılarında döngü var.".into());
    }
    parse_link(fs::read_link(path))
}

fn parse_link(result: std::io::Result<PathBuf>) -> Result<Option<PathBuf>> {
    match result {
        Ok(target) => Ok(Some(target)),
        Err(error) => link_error(error),
    }
}

fn link_error(error: std::io::Error) -> Result<Option<PathBuf>> {
    if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::InvalidInput) {
        return Ok(None);
    }
    Err(error.into())
}
