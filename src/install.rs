use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use clap::Args as ClapArgs;
use tempfile::{NamedTempFile, tempdir_in};

use crate::Result;
use crate::ownership::{
    self, Cleanup, Files, RECEIPT, Retired, hash, read_destination_file, valid_id,
};

#[derive(ClapArgs)]
pub struct InstallArgs {
    /// clean-skillcraft source checkout.
    #[arg(long, value_name = "DIR")]
    source: Option<PathBuf>,
    /// Target skill directories (defaults to ~/.agents/skills).
    #[arg(long = "skills-dir", value_name = "DIR")]
    skills_dirs: Vec<PathBuf>,
    /// Adopt existing unverified skill directories by updating managed files and writing a receipt.
    #[arg(long)]
    force: bool,
}

pub struct Plan {
    skills: Vec<SkillUpdate>,
    cleanup: Cleanup,
}

struct SourceSkill {
    name: String,
    directory: PathBuf,
    files: BTreeMap<PathBuf, SourceFile>,
}

struct SourceFile {
    bytes: Vec<u8>,
    permissions: fs::Permissions,
}

struct SkillUpdate {
    name: String,
    destination: PathBuf,
    installations: BTreeSet<PathBuf>,
    linked: bool,
    new: bool,
    files: Vec<FileUpdate>,
}

struct FileUpdate {
    relative: PathBuf,
    contents: Vec<u8>,
    previous: Option<Vec<u8>>,
    source_permissions: fs::Permissions,
}

pub fn run_install(args: InstallArgs) -> Result<()> {
    let source = source_directory(args.source.as_deref())?;
    let roots = if args.skills_dirs.is_empty() {
        vec![default_install_root()?]
    } else {
        args.skills_dirs
    };
    plan(&source, &roots, false, args.force)?.apply(false)
}

pub fn user_home() -> Result<PathBuf> {
    #[cfg(windows)]
    let key = "USERPROFILE";
    #[cfg(not(windows))]
    let key = "HOME";
    env::var_os(key)
        .map(PathBuf::from)
        .ok_or_else(|| format!("{key} ortam değişkeni tanımlı değil").into())
}

pub fn source_directory(explicit: Option<&Path>) -> Result<PathBuf> {
    if let Some(path) = explicit {
        let canonical = fs::canonicalize(path)?;
        if !is_source_root(&canonical) {
            return Err(format!("clean-skillcraft kaynak reposu değil: {}", path.display()).into());
        }
        return Ok(canonical);
    }
    if let Some(path) = env::current_dir()?
        .ancestors()
        .find(|path| is_source_root(path))
    {
        return Ok(fs::canonicalize(path)?);
    }
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    if is_source_root(manifest_dir) {
        return Ok(fs::canonicalize(manifest_dir)?);
    }
    Err("Kaynak repo bulunamadı; --source /yol/clean-skillcraft kullanın.".into())
}

fn default_install_root() -> Result<PathBuf> {
    Ok(user_home()?.join(".agents/skills"))
}

fn is_source_root(path: &Path) -> bool {
    path.join("Cargo.toml").is_file() && path.join("skills").is_dir()
}

pub fn plan(source: &Path, roots: &[PathBuf], only_existing: bool, force: bool) -> Result<Plan> {
    let source = fs::canonicalize(source)?;
    let source_skills = collect_source_skills(&source)?;
    let active: BTreeSet<String> = source_skills.keys().cloned().collect();
    let legacy = ownership::retired(&source)?;
    let mut cleanup = Cleanup::default();
    let mut destinations: BTreeMap<PathBuf, (PathBuf, usize)> = BTreeMap::new();
    let mut skills: Vec<SkillUpdate> = Vec::new();

    for root in roots {
        let retired_installation = cleanup.retired_root(root, &source, &active, &legacy)?;
        let mut installations = Vec::new();
        for (name, skill) in &source_skills {
            let installation = std::path::absolute(root.join(name))?;
            let destination = installed_destination(&installation)?;
            installations.push((skill, installation, destination));
        }
        if only_existing
            && !retired_installation
            && installations.iter().all(|(_, _, target)| target.is_none())
        {
            continue;
        }
        fs::create_dir_all(root)?;
        let canonical_root = fs::canonicalize(root)?;
        for (skill, installation, existing) in installations {
            let new = existing.is_none();
            let destination = existing.unwrap_or_else(|| canonical_root.join(&skill.name));
            if let Some((previous_source, index)) = destinations.get(&destination) {
                if previous_source != &skill.directory {
                    return Err(format!(
                        "{}: birden fazla kurulum yolu aynı hedefe gidiyor",
                        destination.display()
                    )
                    .into());
                }
                skills[*index].installations.insert(installation);
                continue;
            }
            destinations.insert(destination.clone(), (skill.directory.clone(), skills.len()));
            let update = plan_skill(
                &source,
                skill,
                installation,
                destination,
                new,
                force,
                &legacy,
                &mut cleanup,
            )?;
            skills.push(update);
        }
    }
    Ok(Plan { skills, cleanup })
}

#[allow(clippy::too_many_arguments)]
fn plan_skill(
    source: &Path,
    skill: &SourceSkill,
    installation: PathBuf,
    destination: PathBuf,
    new: bool,
    force: bool,
    legacy: &Retired,
    cleanup: &mut Cleanup,
) -> Result<SkillUpdate> {
    let linked = destination == skill.directory;
    if !linked
        && (source.starts_with(&destination) || destination.starts_with(source.join("skills")))
    {
        return Err(format!(
            "{}: hedef dizin kaynak skill klasörüyle çakışıyor",
            destination.display()
        )
        .into());
    }
    if linked {
        return Ok(SkillUpdate {
            name: skill.name.clone(),
            destination,
            installations: BTreeSet::from([installation]),
            linked: true,
            new: false,
            files: Vec::new(),
        });
    }

    let previous_files = if new {
        Files::new()
    } else {
        load_previous_files(&destination, skill, legacy, force)?
    };

    let mut current_files = Files::new();
    let mut files = Vec::new();
    for (relative, source_file) in &skill.files {
        current_files.insert(
            path_key(relative),
            BTreeSet::from([hash(&source_file.bytes)]),
        );
        let previous = if new {
            None
        } else {
            read_destination_file(&destination, relative)?
        };
        if previous.as_deref() != Some(source_file.bytes.as_slice()) {
            files.push(FileUpdate {
                relative: relative.clone(),
                contents: source_file.bytes.clone(),
                previous,
                source_permissions: source_file.permissions.clone(),
            });
        }
    }
    if !new {
        let retained = cleanup.prune(&destination, &previous_files, &current_files)?;
        current_files.extend(retained);
    }

    let receipt_contents = ownership::receipt_bytes(&skill.name, &current_files)?;
    let receipt_path = PathBuf::from(RECEIPT);
    let previous_receipt = if new {
        None
    } else {
        read_destination_file(&destination, &receipt_path)?
    };
    if previous_receipt.as_deref() != Some(receipt_contents.as_slice()) {
        files.push(FileUpdate {
            relative: receipt_path,
            contents: receipt_contents,
            previous: previous_receipt,
            source_permissions: skill.files[Path::new("SKILL.md")].permissions.clone(),
        });
    }

    Ok(SkillUpdate {
        name: skill.name.clone(),
        destination,
        installations: BTreeSet::from([installation]),
        linked: false,
        new,
        files,
    })
}

fn load_previous_files(
    destination: &Path,
    skill: &SourceSkill,
    legacy: &Retired,
    force: bool,
) -> Result<Files> {
    if let Some(files) = ownership::receipt(destination, &skill.name)? {
        return Ok(files);
    }
    if force {
        return Ok(Files::new());
    }
    if let Some(bytes) = read_destination_file(destination, Path::new("SKILL.md"))? {
        let matches_source = bytes == skill.files[Path::new("SKILL.md")].bytes;
        let matches_legacy = legacy
            .get(&skill.name)
            .and_then(|files| files.get("SKILL.md"))
            .is_some_and(|hashes| hashes.contains(&hash(&bytes)));
        if matches_source || matches_legacy {
            return Ok(Files::new());
        }
    }
    Err(format!(
        "{}: skill sahipliği doğrulanamadı; dosyalar korundu",
        destination.display()
    )
    .into())
}

impl Plan {
    pub fn check(&self) -> Result<()> {
        for skill in &self.skills {
            for installation in &skill.installations {
                let destination = if skill.new {
                    ensure_missing(installation)?;
                    let parent = installation.parent().ok_or("Skill üst dizini yok")?;
                    fs::canonicalize(parent)?.join(&skill.name)
                } else {
                    fs::canonicalize(installation)?
                };
                if destination != skill.destination {
                    return Err(format!(
                        "{}: kurulu skill konumu güncelleme sırasında değişti",
                        installation.display()
                    )
                    .into());
                }
            }
            for file in &skill.files {
                if read_destination_file(&skill.destination, &file.relative)? != file.previous {
                    return Err(format!(
                        "{}: dosya güncelleme sırasında değişti",
                        skill.destination.join(&file.relative).display()
                    )
                    .into());
                }
            }
        }
        self.cleanup.check()
    }

    pub fn apply(self, is_update: bool) -> Result<()> {
        self.check()?;
        let mut staged = Vec::new();
        let mut new_skills = Vec::new();
        for skill in &self.skills {
            let staging = if skill.new {
                let parent = skill
                    .destination
                    .parent()
                    .ok_or("Skill klasörünün üst dizini yok")?;
                Some(tempdir_in(parent)?)
            } else {
                None
            };
            let directory = staging
                .as_ref()
                .map_or(skill.destination.as_path(), |dir| dir.path());
            for file in &skill.files {
                let destination = directory.join(&file.relative);
                let parent = destination
                    .parent()
                    .ok_or("Skill dosyasının üst dizini yok")?;
                fs::create_dir_all(parent)?;
                let mut temporary = NamedTempFile::new_in(parent)?;
                temporary.write_all(&file.contents)?;
                let permissions = match &file.previous {
                    Some(_) => fs::metadata(&destination)?.permissions(),
                    None => file.source_permissions.clone(),
                };
                temporary.as_file().set_permissions(permissions)?;
                temporary.as_file().sync_all()?;
                staged.push((temporary, destination));
            }
            if let Some(staging) = staging {
                new_skills.push((staging, &skill.destination));
            }
        }

        for (temporary, destination) in staged {
            temporary
                .persist(&destination)
                .map_err(|error| format!("{}: {}", destination.display(), error.error))?;
        }
        for (staging, destination) in new_skills {
            ensure_missing(destination)?;
            fs::rename(staging.path(), destination)?;
        }
        self.cleanup.apply()?;

        if self.skills.is_empty() && is_update {
            println!("Skill kurulumu bulunamadı; önce `clean-skillcraft install` çalıştırın.");
        }
        for skill in self.skills {
            let status = if skill.linked {
                "kaynağa bağlı, güncel".to_owned()
            } else if skill.new {
                format!("{} dosya kuruldu", skill.files.len())
            } else if skill.files.is_empty() {
                "güncel".to_owned()
            } else {
                format!("{} dosya güncellendi", skill.files.len())
            };
            println!(
                "Skill {}: {status} ({})",
                skill.name,
                skill.destination.display()
            );
        }
        Ok(())
    }
}

fn collect_source_skills(source: &Path) -> Result<BTreeMap<String, SourceSkill>> {
    let skills_root = source.join("skills");
    let mut collected = BTreeMap::new();
    for entry in fs::read_dir(&skills_root)? {
        let entry = entry?;
        let directory = entry.path();
        if !entry.file_type()?.is_dir() || !directory.join("SKILL.md").is_file() {
            continue;
        }
        let name = entry
            .file_name()
            .to_str()
            .ok_or("Geçersiz skill klasör adı")?
            .to_owned();
        valid_id(&name)?;
        let mut files = BTreeMap::new();
        read_skill_files(&directory, &directory, &mut files)?;
        collected.insert(
            name.clone(),
            SourceSkill {
                name,
                directory: fs::canonicalize(&directory)?,
                files,
            },
        );
    }
    if collected.is_empty() {
        return Err("Kaynak repoda kurulacak skill bulunamadı.".into());
    }
    Ok(collected)
}

fn read_skill_files(
    base: &Path,
    directory: &Path,
    files: &mut BTreeMap<PathBuf, SourceFile>,
) -> Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        let kind = entry.file_type()?;
        if kind.is_dir() {
            read_skill_files(base, &path, files)?;
        } else if kind.is_file() {
            let relative = path.strip_prefix(base)?.to_path_buf();
            files.insert(
                relative,
                SourceFile {
                    bytes: fs::read(&path)?,
                    permissions: fs::metadata(&path)?.permissions(),
                },
            );
        } else {
            return Err(
                format!("{}: kaynak normal dosya veya klasör olmalı", path.display()).into(),
            );
        }
    }
    Ok(())
}

fn ensure_missing(path: &Path) -> Result<()> {
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
        Ok(_) => Err(format!(
            "{}: yol zaten mevcut olduğu için yeni kurulum yapılamadı",
            path.display()
        )
        .into()),
    }
}

fn installed_destination(path: &Path) -> Result<Option<PathBuf>> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    if !metadata.is_symlink() && !metadata.is_dir() {
        return Err(format!("{}: kurulu skill bir dizin olmalı", path.display()).into());
    }
    if !metadata.is_symlink() {
        match fs::symlink_metadata(path.join("SKILL.md")) {
            Ok(_) => {}
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.into()),
        }
    }
    let destination = fs::canonicalize(path)?;
    if !destination.is_dir() {
        return Err(format!("{}: kurulu skill bir dizin olmalı", path.display()).into());
    }
    Ok(Some(destination))
}

fn path_key(relative: &Path) -> String {
    relative.to_string_lossy().replace('\\', "/")
}

#[cfg(test)]
mod source_tests;

#[cfg(test)]
mod transaction_tests;
