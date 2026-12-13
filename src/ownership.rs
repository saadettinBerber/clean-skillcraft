use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::Result;

pub const RECEIPT: &str = ".clean-skillcraft-source.json";
pub const SOURCE_ID: &str = "saadettinBerber/clean-skillcraft";

pub type Files = BTreeMap<String, BTreeSet<String>>;
pub type Retired = BTreeMap<String, Files>;

pub fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub fn valid_id(id: &str) -> Result<()> {
    if id.is_empty()
        || id.len() > 120
        || !id
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    {
        return Err(
            format!("Geçersiz skill kimliği '{id}': küçük harf, rakam veya '-' olmalı.").into(),
        );
    }
    Ok(())
}

pub fn read_destination_file(directory: &Path, relative: &Path) -> Result<Option<Vec<u8>>> {
    let mut path = directory.to_path_buf();
    let mut components = relative.components().peekable();
    while let Some(component) = components.next() {
        path.push(component);
        let metadata = match fs::symlink_metadata(&path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.into()),
        };
        if components.peek().is_some() {
            if !metadata.is_dir() {
                return Err(
                    format!("{}: symlink olmayan dizin bekleniyordu", path.display()).into(),
                );
            }
        } else if !metadata.is_file() {
            return Err(format!(
                "{}: symlink olmayan normal dosya bekleniyordu",
                path.display()
            )
            .into());
        }
    }
    Ok(Some(fs::read(path)?))
}

fn validate_files(files: &Files) -> Result<()> {
    for (path, hashes) in files {
        if path.is_empty()
            || path == RECEIPT
            || path.contains(['\\', ':'])
            || path
                .split('/')
                .any(|part| part.is_empty() || part == "." || part == "..")
            || hashes.is_empty()
            || hashes
                .iter()
                .any(|hash| hash.len() != 64 || !hash.bytes().all(|c| c.is_ascii_hexdigit()))
        {
            return Err("Geçersiz sahiplik kaydı.".into());
        }
    }
    Ok(())
}

fn read_receipt_with(
    directory: &Path,
    name: &str,
    receipt_name: &str,
    expected_source: &str,
) -> Result<Option<Files>> {
    let Some(bytes) = read_destination_file(directory, Path::new(receipt_name))? else {
        return Ok(None);
    };
    let value: Value = serde_json::from_slice(&bytes)?;
    if value["source"] != expected_source || value["skill"] != name {
        return Err(format!(
            "{}: kurulum başka pakete ait veya sahiplik kaydı geçersiz",
            directory.display()
        )
        .into());
    }
    let files: Files = serde_json::from_value(value["files"].clone())?;
    validate_files(&files)?;
    Ok(Some(files))
}

pub fn receipt(directory: &Path, name: &str) -> Result<Option<Files>> {
    read_receipt_with(directory, name, RECEIPT, SOURCE_ID)
}

pub fn receipt_bytes(name: &str, files: &Files) -> Result<Vec<u8>> {
    Ok(serde_json::to_vec_pretty(&json!({
        "source": SOURCE_ID,
        "skill": name,
        "files": files
    }))?)
}

pub fn retired(source: &Path) -> Result<Retired> {
    let bytes = match fs::read(source.join("skills/legacy.json")) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Retired::new()),
        Err(error) => return Err(error.into()),
    };
    let value: Value = serde_json::from_slice(&bytes)?;
    if value["source"] != SOURCE_ID {
        return Err("Eski skill listesi clean-skillcraft'a ait değil.".into());
    }
    let skills: Retired = serde_json::from_value(value["skills"].clone())?;
    for (name, files) in &skills {
        valid_id(name)?;
        validate_files(files)?;
        if !files.contains_key("SKILL.md") {
            return Err("Eski skill kimlik özeti eksik.".into());
        }
    }
    Ok(skills)
}

struct Removal {
    directory: PathBuf,
    relative: PathBuf,
    previous: Vec<u8>,
}

#[derive(Default)]
pub struct Cleanup {
    files: BTreeMap<PathBuf, Removal>,
    links: BTreeMap<PathBuf, PathBuf>,
    directories: BTreeSet<PathBuf>,
    protected: BTreeSet<PathBuf>,
}

impl Cleanup {
    /// Keep modified obsolete entries and their skill's support files; never touch unmanaged files.
    pub fn prune(&mut self, directory: &Path, previous: &Files, current: &Files) -> Result<Files> {
        let mut retained = Files::new();
        let mut protected_skills = Vec::new();
        for (relative, expected) in previous {
            if !current.contains_key(relative)
                && Path::new(relative)
                    .file_name()
                    .is_some_and(|name| name == "SKILL.md")
                && let Some(bytes) = read_destination_file(directory, Path::new(relative))?
                && !expected.contains(&hash(&bytes))
            {
                protected_skills.push(
                    Path::new(relative)
                        .parent()
                        .expect("skill document has a parent"),
                );
            }
        }
        for (relative, expected) in previous {
            if current.contains_key(relative) {
                continue;
            }
            let relative_path = Path::new(relative);
            let Some(bytes) = read_destination_file(directory, relative_path)? else {
                continue;
            };
            if expected.contains(&hash(&bytes))
                && !protected_skills
                    .iter()
                    .any(|skill| relative_path.starts_with(skill))
            {
                self.remove_file(directory, relative_path, bytes)?;
            } else {
                self.protected.insert(directory.join(relative_path));
                retained.insert(relative.clone(), expected.clone());
            }
        }
        Ok(retained)
    }

    pub fn remove_file(
        &mut self,
        directory: &Path,
        relative: &Path,
        previous: Vec<u8>,
    ) -> Result<()> {
        let directory = fs::canonicalize(directory)?;
        let path = directory.join(relative);
        let mut parent = path.parent();
        while let Some(dir) = parent {
            if !dir.starts_with(&directory) {
                break;
            }
            self.directories.insert(dir.to_path_buf());
            parent = dir.parent();
        }
        self.files.insert(
            path,
            Removal {
                directory,
                relative: relative.to_path_buf(),
                previous,
            },
        );
        Ok(())
    }

    pub fn retired_root(
        &mut self,
        root: &Path,
        source: &Path,
        active: &BTreeSet<String>,
        legacy: &Retired,
    ) -> Result<bool> {
        let entries = match fs::read_dir(root) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(false),
            Err(error) => return Err(error.into()),
        };
        let root = fs::canonicalize(root)?;
        let mut owned = false;
        for entry in entries {
            let entry = entry?;
            let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            if active.contains(&name) {
                continue;
            }
            let path = root.join(&name);
            if !legacy.contains_key(&name) && !path.join(RECEIPT).is_file() {
                continue;
            }
            valid_id(&name)?;
            let kind = fs::symlink_metadata(&path)?.file_type();
            if kind.is_symlink() {
                let link = fs::read_link(&path)?;
                let target = resolve_link(&path);
                let known_source = target
                    .as_ref()
                    .is_ok_and(|target| *target == source.join("skills").join(&name));
                let known_copy = if let Ok(target) = &target {
                    target.is_dir() && known_files(target, &name, legacy)?.is_some()
                } else {
                    false
                };
                if known_source || known_copy {
                    self.links.insert(path, link);
                    owned = true;
                } else {
                    self.protected.insert(path);
                }
            } else if kind.is_dir() {
                if let Some(files) = known_files(&path, &name, legacy)? {
                    owned = true;
                    let retained = self.prune(&path, &files, &Files::new())?;
                    if retained.is_empty()
                        && let Some(bytes) = read_destination_file(&path, Path::new(RECEIPT))?
                    {
                        self.remove_file(&path, Path::new(RECEIPT), bytes)?;
                    }
                } else {
                    self.protected.insert(path);
                }
            } else {
                self.protected.insert(path);
            }
        }
        Ok(owned)
    }

    pub fn check(&self) -> Result<()> {
        for removal in self.files.values() {
            if fs::canonicalize(&removal.directory)? != removal.directory
                || read_destination_file(&removal.directory, &removal.relative)?.as_deref()
                    != Some(removal.previous.as_slice())
            {
                return Err(format!(
                    "{}: silinecek dosya güncelleme sırasında değişti",
                    removal.directory.join(&removal.relative).display()
                )
                .into());
            }
        }
        for (path, target) in &self.links {
            if fs::read_link(path)? != *target {
                return Err(format!("{}: silinecek bağlantı değişti", path.display()).into());
            }
        }
        Ok(())
    }

    pub fn apply(self) -> Result<()> {
        self.check()?;
        for path in self.links.keys() {
            #[cfg(windows)]
            {
                use std::os::windows::fs::FileTypeExt;
                if fs::symlink_metadata(path)?.file_type().is_symlink_dir() {
                    fs::remove_dir(path)?;
                    println!("Eski skill bağlantısı kaldırıldı: {}", path.display());
                    continue;
                }
            }
            fs::remove_file(path)?;
            println!("Eski skill bağlantısı kaldırıldı: {}", path.display());
        }
        for path in self.files.keys() {
            fs::remove_file(path)?;
            println!("Eski skill dosyası kaldırıldı: {}", path.display());
        }
        for directory in self.directories.iter().rev() {
            match fs::remove_dir(directory) {
                Ok(()) => {}
                Err(error)
                    if matches!(
                        error.kind(),
                        ErrorKind::DirectoryNotEmpty | ErrorKind::NotFound
                    ) => {}
                Err(error) => return Err(error.into()),
            }
        }
        for path in self.protected {
            println!(
                "Değiştirilmiş veya sahipliği doğrulanamayan dosya korundu: {}",
                path.display()
            );
        }
        Ok(())
    }
}

fn known_files(directory: &Path, name: &str, legacy: &Retired) -> Result<Option<Files>> {
    let recorded = receipt(directory, name)?;
    let files = recorded.as_ref().or_else(|| legacy.get(name));
    let Some(files) = files else {
        return Ok(None);
    };
    match read_destination_file(directory, Path::new("SKILL.md"))? {
        Some(bytes)
            if files
                .get("SKILL.md")
                .is_some_and(|hashes| hashes.contains(&hash(&bytes))) =>
        {
            Ok(Some(files.clone()))
        }
        None if recorded.is_some() => Ok(Some(files.clone())),
        _ => Ok(None),
    }
}

// Canonicalize the parent too: an obsolete source leaf may already be gone after git pull.
fn resolve_link(path: &Path) -> Result<PathBuf> {
    let mut path = path.to_path_buf();
    let mut seen = BTreeSet::new();
    loop {
        if !seen.insert(path.clone()) {
            return Err("Skill bağlantılarında döngü var.".into());
        }
        match fs::read_link(&path) {
            Ok(target) => {
                path = if target.is_absolute() {
                    target
                } else {
                    path.parent().ok_or("Bağlantı klasörü yok")?.join(target)
                }
            }
            Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::InvalidInput) => {
                return Ok(
                    fs::canonicalize(path.parent().ok_or("Bağlantı klasörü yok")?)?
                        .join(path.file_name().ok_or("Bağlantı adı yok")?),
                );
            }
            Err(error) => return Err(error.into()),
        }
    }
}

#[cfg(test)]
mod tests;
