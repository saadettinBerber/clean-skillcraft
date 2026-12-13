use super::{
    InstallationState, Mode, Plan, SkillUpdate,
    catalog::{Catalog, SourceSkill},
    root,
};
use crate::{
    Result,
    ownership::{
        Cleanup, Conflict, ENTRY, FileHash, RECEIPT, Registry, matches_recorded_entry,
        read_destination_file, receipt,
    },
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

pub(super) struct Planner<'a> {
    catalog: &'a Catalog,
    mode: Mode,
    cleanup: Cleanup,
    roots: BTreeSet<PathBuf>,
    skills: BTreeMap<PathBuf, SkillUpdate>,
}

impl<'a> Planner<'a> {
    pub(super) fn new(catalog: &'a Catalog, mode: Mode) -> Self {
        let cleanup = Cleanup::default();
        let roots = BTreeSet::new();
        let skills = BTreeMap::new();
        Self { catalog, mode, cleanup, roots, skills }
    }

    pub(super) fn build(mut self, roots: &[PathBuf]) -> Result<Plan> {
        roots.iter().try_for_each(|root| self.add_root(root))?;
        let skills = self.skills.into_values().collect();
        let roots = self.roots.into_iter().collect();
        Ok(Plan { cleanup: self.cleanup, roots, skills })
    }

    fn add_root(&mut self, root: &Path) -> Result<()> {
        if !self.select_for_install(root)? {
            return Ok(());
        }
        self.add_skills(root)
    }

    fn add_skills(&mut self, root: &Path) -> Result<()> {
        self.roots.insert(root::resolve(root)?);
        let mut skills = self.catalog.skills.values();
        skills.try_for_each(|skill| self.add_target(root, skill))
    }

    fn select_for_install(&mut self, root: &Path) -> Result<bool> {
        let registry = &self.catalog.registry;
        let retired = self.cleanup.plan_retirements(root, registry)?;
        Ok(retired || self.mode != Mode::Discover || self.catalog.has_installation(root)?)
    }

    fn add_target(&mut self, root: &Path, skill: &SourceSkill) -> Result<()> {
        let installation = std::path::absolute(root.join(&skill.name))?;
        let target = SkillUpdate::at(&installation, skill)?;
        self.include(target, skill)
    }

    fn include(&mut self, target: SkillUpdate, skill: &SourceSkill) -> Result<()> {
        if let Some(existing) = self.skills.get_mut(&target.destination) {
            return existing.add_alias(target);
        }
        self.insert(target, skill)
    }

    fn insert(&mut self, target: SkillUpdate, skill: &SourceSkill) -> Result<()> {
        target.authorize(&self.catalog.registry)?;
        let target = self.prepare(target, skill)?;
        self.skills.insert(target.destination.clone(), target);
        Ok(())
    }

    fn prepare(&mut self, mut target: SkillUpdate, skill: &SourceSkill) -> Result<SkillUpdate> {
        if target.is_linked() {
            return Ok(target.with_linked_files(skill));
        }
        self.prepare_files(&mut target, skill).map(|()| target)
    }

    fn prepare_files(&mut self, target: &mut SkillUpdate, skill: &SourceSkill) -> Result<()> {
        let parent = target.destination.parent().ok_or("Skill üst dizini yok")?;
        self.roots.insert(parent.to_owned());
        let changes = target.changes(skill, self.mode)?;
        changes.prepare(&self.catalog.registry, &mut self.cleanup)
    }
}

impl Catalog {
    fn has_installation(&self, root: &Path) -> Result<bool> {
        let mut skills = self.skills.values();
        skills.try_fold(false, |known, skill| {
            Ok(known || skill.installed_at(root, &self.registry)?)
        })
    }
}

impl SourceSkill {
    fn installed_at(&self, root: &Path, registry: &Registry) -> Result<bool> {
        let path = root.join(&self.name);
        Ok(path.is_dir() && self.known(&path, registry)?)
    }

    fn known(&self, path: &Path, registry: &Registry) -> Result<bool> {
        let target = fs::canonicalize(path)?;
        let managed = target == self.directory;
        Ok(managed || (!path.is_symlink() && self.belongs_to_package(&target, registry)?))
    }

    fn belongs_to_package(&self, destination: &Path, registry: &Registry) -> Result<bool> {
        if let Some(bytes) = read_destination_file(destination, Path::new(RECEIPT))? {
            return Ok(receipt(&bytes, &self.name, destination)?.is_managed());
        }
        self.matches_entry(destination, registry)
    }

    pub(super) fn matches_entry(&self, directory: &Path, registry: &Registry) -> Result<bool> {
        let Some(data) = read_destination_file(directory, Path::new(ENTRY))? else {
            return Ok(false);
        };
        Ok(data == self.entry()?.bytes || self.matches_legacy(&data, registry))
    }

    fn matches_legacy(&self, data: &[u8], registry: &Registry) -> bool {
        let files = registry.legacy.get(&self.name);
        files.is_some_and(|files| matches_recorded_entry(files, &FileHash::of(data)))
    }
}

impl SkillUpdate {
    fn at(path: &Path, source: &SourceSkill) -> Result<Self> {
        let (state, destination) = destination(path, source)?;
        let installations = BTreeSet::from([path.to_owned()]);
        let (name, unchanged) = (source.name.clone(), BTreeMap::new());
        Ok(Self { name, destination, installations, state, files: vec![], unchanged })
    }

    fn with_linked_files(mut self, skill: &SourceSkill) -> Self {
        let files = skill.files.iter();
        let hashes = files.map(|(path, file)| (path.clone(), FileHash::of(&file.bytes)));
        self.unchanged.extend(hashes);
        self
    }

    fn authorize(&self, registry: &Registry) -> Result<()> {
        if !self.is_linked() && self.overlaps(&registry.source) {
            return Err(self.error("hedef dizin kaynak skill klasörüyle çakışıyor"));
        }
        Ok(())
    }

    fn overlaps(&self, source: &Path) -> bool {
        source.starts_with(&self.destination) || self.destination.starts_with(source.join("skills"))
    }

    fn error(&self, reason: &str) -> Box<dyn std::error::Error> {
        format!("{}: {reason}", self.destination.display()).into()
    }

    fn add_alias(&mut self, skill: Self) -> Result<()> {
        self.require_same_skill(&skill)?;
        self.installations.extend(skill.installations);
        Ok(())
    }

    fn require_same_skill(&self, other: &Self) -> Result<()> {
        if self.name != other.name {
            return Err(self.error("birden fazla kurulum yolu aynı hedefe gidiyor"));
        }
        Ok(())
    }
}

fn destination(path: &Path, source: &SourceSkill) -> Result<(InstallationState, PathBuf)> {
    if path.is_symlink() {
        return source_link(path, source);
    }
    directory_destination(path, source)
}

fn source_link(path: &Path, source: &SourceSkill) -> Result<(InstallationState, PathBuf)> {
    if fs::canonicalize(path).is_ok_and(|target| target == source.directory) {
        return Ok((InstallationState::Linked, source.directory.clone()));
    }
    Err(Conflict::InvalidFile(path.to_owned()).into())
}

fn directory_destination(
    path: &Path,
    source: &SourceSkill,
) -> Result<(InstallationState, PathBuf)> {
    if !path.try_exists()? {
        return new_destination(path, source);
    }
    existing_destination(fs::canonicalize(path)?, source)
}

fn new_destination(path: &Path, source: &SourceSkill) -> Result<(InstallationState, PathBuf)> {
    let parent = path.parent().ok_or("Skill üst dizini yok")?;
    let target = root::resolve(parent)?.join(&source.name);
    Ok((InstallationState::New, target))
}

fn existing_destination(
    target: PathBuf,
    source: &SourceSkill,
) -> Result<(InstallationState, PathBuf)> {
    if !target.is_dir() {
        return Err(Conflict::InvalidFile(target).into());
    }
    Ok((installation_state(&target, source), target))
}

fn installation_state(target: &Path, source: &SourceSkill) -> InstallationState {
    if target == source.directory {
        return InstallationState::Linked;
    }
    InstallationState::Existing
}
