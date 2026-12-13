use super::{
    Cleanup, ENTRY, FileHash, Files, RECEIPT, Removal, Retired, SkillId, matches_recorded_entry,
    obsolete_files, read_destination_file, receipt, unchanged,
};
use crate::Result;
use std::{
    collections::BTreeSet,
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

#[derive(PartialEq)]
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
    directory: PathBuf,
    files: Files,
    evidence: Evidence,
}

pub(super) struct Evidence {
    receipt: Option<Vec<u8>>,
    entry: Option<FileHash>,
}

const LINK_LIMIT: u8 = 40;

pub(super) struct RetiredLink {
    direct: PathBuf,
    resolved: PathBuf,
}

impl RetiredLink {
    pub(super) fn check(&self, path: &Path) -> Result<()> {
        unchanged(path, &fs::read_link(path)?, &self.direct)?;
        unchanged(path, &resolve_link(path, LINK_LIMIT)?, &self.resolved)
    }
}

impl Evidence {
    pub(super) fn check(&self, directory: &Path) -> Result<()> {
        unchanged(directory, fs::canonicalize(directory)?.as_path(), directory)?;
        let receipt = read_destination_file(directory, Path::new(RECEIPT))?;
        unchanged(&directory.join(RECEIPT), &receipt, &self.receipt)?;
        self.check_entry(directory)
    }

    fn check_entry(&self, directory: &Path) -> Result<()> {
        let entry = read_destination_file(directory, Path::new(ENTRY))?;
        let hash = entry.as_deref().map(FileHash::of);
        unchanged(&directory.join(ENTRY), hash.as_ref(), self.entry.as_ref())
    }
}

impl Cleanup {
    pub(crate) fn plan_retirements(&mut self, root: &Path, registry: &Registry) -> Result<bool> {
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
        let owned = candidate.retire(self, kind)?;
        self.protected.extend((!owned).then_some(candidate.path));
        Ok(owned)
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
        owned.schedule_removal(cleanup).map(|()| true)
    }

    fn retire_link(&self, cleanup: &mut Cleanup, direct: PathBuf) -> Result<bool> {
        let Ok(resolved) = resolve_link(&self.path, LINK_LIMIT) else {
            return Ok(false);
        };
        self.schedule_link(cleanup, RetiredLink { direct, resolved })
    }

    fn schedule_link(&self, cleanup: &mut Cleanup, link: RetiredLink) -> Result<bool> {
        let owned = self.owns_target(&link.resolved, cleanup)?;
        let removal = owned.then(|| (self.path.clone(), link));
        cleanup.links.extend(removal);
        Ok(owned)
    }

    fn owns_target(&self, path: &Path, cleanup: &mut Cleanup) -> Result<bool> {
        let retired = self.registry.source.join("skills").join(&self.name);
        Ok(path == retired || (path.is_dir() && self.record_owner(path, cleanup)?))
    }

    fn record_owner(&self, path: &Path, cleanup: &mut Cleanup) -> Result<bool> {
        let record = self.owned_files(path)?.map(OwnedFiles::into_evidence);
        let managed = record.is_some();
        cleanup.evidence.extend(record);
        Ok(managed)
    }

    fn owned_files(&self, path: &Path) -> Result<Option<OwnedFiles>> {
        let receipt = read_destination_file(path, Path::new(RECEIPT))?;
        let files = self.previous(path, receipt.as_deref())?;
        files.map_or(Ok(None), |files| OwnedFiles::verified(path, files, receipt))
    }

    fn previous(&self, path: &Path, bytes: Option<&[u8]>) -> Result<Option<Files>> {
        match bytes {
            Some(data) => Ok(receipt(data, &self.name, path)?.managed_files()),
            None => Ok(self.registry.legacy.get(&self.name).cloned()),
        }
    }
}

impl OwnedFiles {
    fn verified(path: &Path, files: Files, receipt: Option<Vec<u8>>) -> Result<Option<Self>> {
        let entry = read_destination_file(path, Path::new(ENTRY))?;
        let evidence = Evidence { receipt, entry: entry.as_deref().map(FileHash::of) };
        let owned = Self { directory: path.to_owned(), files, evidence };
        Ok(owned.matches_entry().then_some(owned))
    }

    fn matches_entry(&self) -> bool {
        match &self.evidence.entry {
            Some(hash) => matches_recorded_entry(&self.files, hash),
            None => self.evidence.receipt.is_some(),
        }
    }

    fn schedule_removal(self, cleanup: &mut Cleanup) -> Result<()> {
        let obsolete = obsolete_files(&self.directory, &self.files, &Files::new())?;
        let retained = cleanup.prune(obsolete);
        self.finish_retirement(cleanup, retained);
        Ok(())
    }

    fn finish_retirement(self, cleanup: &mut Cleanup, retained: Files) {
        if let Some(file) = self.receipt_removal(&retained) {
            cleanup.remove(file);
        }
        cleanup.evidence.insert(self.directory, self.evidence);
    }

    fn into_evidence(self) -> (PathBuf, Evidence) {
        (self.directory, self.evidence)
    }

    fn receipt_removal(&self, retained: &Files) -> Option<Removal> {
        let receipt = self.evidence.receipt.as_ref()?;
        retained.is_empty().then(|| self.remove_receipt(receipt))
    }

    fn remove_receipt(&self, data: &[u8]) -> Removal {
        let directory = self.directory.clone();
        Removal { directory, relative: RECEIPT.into(), previous: data.to_vec() }
    }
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
