use crate::{
    Result,
    ownership::{self, ENTRY, RECEIPT, Registry, SkillId},
    source::{SourceRepository, has_skill_entry},
};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

#[derive(PartialEq)]
pub(crate) struct Catalog {
    pub(super) registry: Registry,
    pub(super) skills: BTreeMap<SkillId, SourceSkill>,
}

#[derive(PartialEq)]
pub(super) struct SourceSkill {
    pub(super) name: SkillId,
    pub(super) directory: PathBuf,
    pub(super) files: BTreeMap<PathBuf, SourceFile>,
}

#[derive(PartialEq)]
pub(super) struct SourceFile {
    pub(super) bytes: Vec<u8>,
    pub(super) permissions: fs::Permissions,
}

const NEXT_STEP_SKILLS: [&str; 2] = ["java-next-step", "rust-next-step"];
const AGENT_CONFIG: &str = "agents/openai.yaml";

#[derive(Debug, thiserror::Error)]
#[error("{}: gerekli ajan yapılandırması eksik veya boş", .0.display())]
struct InvalidAgentConfig(PathBuf);

impl Catalog {
    pub(crate) fn source(&self) -> &Path {
        &self.registry.source
    }

    pub(crate) fn verify_snapshot(&self, source: &SourceRepository) -> Result<()> {
        if &Self::load(source)? != self {
            return Err("Derleme sırasında kaynak skill dosyaları değişti.".into());
        }
        Ok(())
    }

    pub(crate) fn load(source: &SourceRepository) -> Result<Self> {
        let skills = collect_skills(&source.path().join("skills"))?;
        let registry = registry(source.path().to_owned(), &skills)?;
        Ok(Self { registry, skills })
    }
}

fn registry(source: PathBuf, skills: &BTreeMap<SkillId, SourceSkill>) -> Result<Registry> {
    let legacy = ownership::retired(&source)?;
    let active = skills.keys().cloned().collect();
    Ok(Registry { source, legacy, active })
}

fn collect_skills(directory: &Path) -> Result<BTreeMap<SkillId, SourceSkill>> {
    let entries = fs::read_dir(directory)?;
    let skills = entries.map(|entry| SourceSkill::load(entry?));
    let files = skills.filter_map(Result::transpose);
    index(directory, files.collect::<Result<_>>()?)
}

fn index(directory: &Path, skills: Vec<SourceSkill>) -> Result<BTreeMap<SkillId, SourceSkill>> {
    let indexed = skills.into_iter().map(SourceSkill::named).collect();
    validate_agent_configs(directory, &indexed)?;
    Ok(indexed)
}

fn validate_agent_configs(root: &Path, skills: &BTreeMap<SkillId, SourceSkill>) -> Result<()> {
    for name in NEXT_STEP_SKILLS {
        require_agent_config(&root.join(name), skills.get(name))?;
    }
    Ok(())
}

fn require_agent_config(directory: &Path, skill: Option<&SourceSkill>) -> Result<()> {
    let config = skill.and_then(|skill| skill.files.get(Path::new(AGENT_CONFIG)));
    let valid = config.is_some_and(SourceFile::has_text);
    let invalid = || InvalidAgentConfig(directory.join(AGENT_CONFIG)).into();
    valid.then_some(()).ok_or_else(invalid)
}

impl SourceSkill {
    fn named(self) -> (SkillId, Self) {
        (self.name.clone(), self)
    }

    fn load(entry: fs::DirEntry) -> Result<Option<Self>> {
        if !entry.file_type()?.is_dir() || !has_skill_entry(&entry.path().join(ENTRY))? {
            return Ok(None);
        }
        Self::read(entry).map(Some)
    }

    fn read(entry: fs::DirEntry) -> Result<Self> {
        let name = skill_id(&entry)?;
        let directory = fs::canonicalize(entry.path())?;
        let mut skill = Self { name, directory, files: BTreeMap::new() };
        skill.collect(Path::new("")).map(|()| skill)
    }

    fn collect(&mut self, relative: &Path) -> Result<()> {
        let mut entries = fs::read_dir(self.directory.join(relative))?;
        entries.try_for_each(|entry| self.visit(relative, entry?))
    }

    fn visit(&mut self, parent: &Path, entry: fs::DirEntry) -> Result<()> {
        let relative = parent.join(entry.file_name());
        self.add(relative, entry.file_type()?)
    }

    fn add(&mut self, relative: PathBuf, kind: fs::FileType) -> Result<()> {
        if kind.is_dir() {
            return self.collect(&relative);
        }
        self.add_file(relative, kind)
    }

    fn add_file(&mut self, relative: PathBuf, kind: fs::FileType) -> Result<()> {
        self.validate(&relative, kind)?;
        let file = SourceFile::read(&self.directory.join(&relative))?;
        self.files.insert(relative, file);
        Ok(())
    }

    fn validate(&self, relative: &Path, kind: fs::FileType) -> Result<()> {
        if kind.is_file() && relative != Path::new(RECEIPT) {
            return Ok(());
        }
        Err(invalid_source(&self.directory.join(relative)))
    }

    pub(super) fn entry(&self) -> Result<&SourceFile> {
        self.files
            .get(Path::new(ENTRY))
            .ok_or_else(|| format!("{}: SKILL.md eksik", self.directory.display()).into())
    }
}

fn skill_id(entry: &fs::DirEntry) -> Result<SkillId> {
    let name = entry.file_name().into_string();
    Ok(SkillId::try_from(
        name.map_err(|_| "Geçersiz skill klasör adı")?,
    )?)
}

fn invalid_source(path: &Path) -> Box<dyn std::error::Error> {
    format!("{}: geçersiz kaynak dosyası", path.display()).into()
}

impl SourceFile {
    fn has_text(&self) -> bool {
        std::str::from_utf8(&self.bytes).is_ok_and(|text| !text.trim().is_empty())
    }

    fn read(path: &Path) -> Result<Self> {
        Ok(Self { bytes: fs::read(path)?, permissions: fs::metadata(path)?.permissions() })
    }
}
