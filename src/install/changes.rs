use super::{
    FileUpdate, Mode, SkillUpdate,
    catalog::{SourceFile, SourceSkill},
};
use crate::{
    Result,
    ownership::{
        Cleanup, Conflict, FileHash, Files, RECEIPT, Registry, obsolete_files,
        read_destination_file, receipt, receipt_bytes,
    },
};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

pub(super) struct Changes<'a> {
    skill: &'a mut SkillUpdate,
    source: &'a SourceSkill,
    policy: Mode,
    receipt: Option<Vec<u8>>,
    previous: Files,
    current: Files,
}

impl SkillUpdate {
    pub(super) fn changes<'a>(
        &'a mut self,
        source: &'a SourceSkill,
        policy: Mode,
    ) -> Result<Changes<'a>> {
        let receipt = read_destination_file(&self.destination, Path::new(RECEIPT))?;
        let previous = Files::new();
        let current = Files::new();
        Ok(Changes { skill: self, source, policy, receipt, previous, current })
    }
}

impl Changes<'_> {
    pub(super) fn prepare(mut self, registry: &Registry, cleanup: &mut Cleanup) -> Result<()> {
        self.previous = self.load(registry)?;
        self.collect()?;
        self.prune(cleanup)?;
        self.write_receipt()
    }

    fn load(&self, registry: &Registry) -> Result<Files> {
        match &self.receipt {
            Some(bytes) => self.recorded_files(bytes),
            None => self.unrecorded(registry),
        }
    }

    fn recorded_files(&self, bytes: &[u8]) -> Result<Files> {
        let root = &self.skill.destination;
        let owned = receipt(bytes, &self.source.name, root)?.managed_files();
        owned.ok_or_else(|| Conflict::UnknownOwner(root.clone()).into())
    }

    fn unrecorded(&self, registry: &Registry) -> Result<Files> {
        if self.skill.is_new() || self.policy == Mode::Force {
            return Ok(Files::new());
        }
        self.legacy(registry)
    }

    fn legacy(&self, registry: &Registry) -> Result<Files> {
        let root = &self.skill.destination;
        self.require_owner(root, registry)?;
        let known = registry.legacy.get(&self.source.name);
        Ok(known.cloned().unwrap_or_default())
    }

    fn require_owner(&self, root: &Path, registry: &Registry) -> Result<()> {
        if !self.source.matches_entry(root, registry)? {
            return Err(Conflict::UnknownOwner(root.to_owned()).into());
        }
        Ok(())
    }

    fn collect(&mut self) -> Result<()> {
        let mut files = self.source.files.iter();
        files.try_for_each(|(path, file)| self.add_file(path, file))
    }

    fn add_file(&mut self, path: &Path, file: &SourceFile) -> Result<()> {
        let key = filename(path)?;
        let update = FileUpdate::read(&self.skill.destination, path, file)?;
        self.authorize(&key, &update)?;
        self.include(key, update)
    }

    fn include(&mut self, key: String, update: FileUpdate) -> Result<()> {
        let digest = FileHash::of(&update.contents);
        self.current.insert(key, BTreeSet::from([digest]));
        self.record(update);
        Ok(())
    }

    fn authorize(&self, key: &str, update: &FileUpdate) -> Result<()> {
        if self.policy == Mode::Force || self.recognizes_current(key, update) {
            return Ok(());
        }
        self.verify_existing(key, update.previous.as_deref())
    }

    fn recognizes_current(&self, key: &str, update: &FileUpdate) -> bool {
        let recorded = self.receipt.is_some() && self.previous.contains_key(key);
        let migrating_entry = self.receipt.is_none() && key == "SKILL.md";
        update.matches_source() && (recorded || migrating_entry)
    }

    fn verify_existing(&self, key: &str, data: Option<&[u8]>) -> Result<()> {
        let Some(previous) = data else {
            return Ok(());
        };
        self.verify_hash(key, FileHash::of(previous))
    }

    fn verify_hash(&self, key: &str, digest: FileHash) -> Result<()> {
        let path = self.skill.destination.join(key);
        let unmanaged = || Conflict::Unmanaged(path.clone());
        let hashes = self.previous.get(key).ok_or_else(unmanaged)?;
        verify(hashes, digest, path)
    }

    fn record(&mut self, update: FileUpdate) {
        if update.matches_source() {
            return self.skill.watch(update);
        }
        self.skill.files.push(update);
    }

    fn prune(&mut self, cleanup: &mut Cleanup) -> Result<()> {
        let obsolete = obsolete_files(&self.skill.destination, &self.previous, &self.current)?;
        self.current.extend(cleanup.prune(obsolete));
        Ok(())
    }

    fn write_receipt(&mut self) -> Result<()> {
        let permissions = self.source.entry()?.permissions.clone();
        let bytes = receipt_bytes(&self.skill.name, &self.current)?;
        let file = SourceFile { bytes, permissions };
        self.record_receipt(file)
    }

    fn record_receipt(&mut self, file: SourceFile) -> Result<()> {
        let previous = self.receipt.take();
        self.record(FileUpdate::new(RECEIPT.into(), &file, previous));
        Ok(())
    }
}

fn verify(hashes: &BTreeSet<FileHash>, digest: FileHash, path: PathBuf) -> Result<()> {
    if hashes.contains(&digest) {
        return Ok(());
    }
    Err(Conflict::Modified(path).into())
}

fn filename(path: &Path) -> Result<String> {
    let name = path.to_str().ok_or("Geçersiz dosya adı")?;
    Ok(name.replace(std::path::MAIN_SEPARATOR, "/"))
}

impl SkillUpdate {
    fn watch(&mut self, update: FileUpdate) {
        let digest = FileHash::of(&update.contents);
        self.unchanged.insert(update.relative, digest);
    }
}

impl FileUpdate {
    fn read(root: &Path, path: &Path, source: &SourceFile) -> Result<Self> {
        let previous = read_destination_file(root, path)?;
        Ok(Self::new(path.to_owned(), source, previous))
    }

    fn new(relative: PathBuf, source: &SourceFile, previous: Option<Vec<u8>>) -> Self {
        let contents = source.bytes.clone();
        let source_permissions = source.permissions.clone();
        Self { relative, contents, previous, source_permissions }
    }

    fn matches_source(&self) -> bool {
        self.previous.as_ref() == Some(&self.contents)
    }
}
