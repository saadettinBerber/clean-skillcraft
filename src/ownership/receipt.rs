use crate::Result;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt, fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};
use thiserror::Error;

pub(crate) const RECEIPT: &str = ".clean-skillcraft-source.json";
const SOURCE_ID: &str = "saadettinBerber/clean-skillcraft";

pub(crate) type Files = BTreeMap<String, BTreeSet<FileHash>>;
pub(crate) type Retired = BTreeMap<SkillId, Files>;

#[derive(Debug, Error)]
pub(crate) enum ReceiptError {
    #[error("Geçersiz skill adı: {0}")]
    InvalidName(String),
    #[error("Geçersiz dosya özeti")]
    InvalidHash,
    #[error("Geçersiz sahiplik kaydı: {0}")]
    InvalidPath(String),
    #[error("Sahiplik kaydı başka bir paket veya skill için oluşturulmuş: {0}")]
    Foreign(SkillId),
    #[error("Geçersiz eski skill listesi: {}", .0.display())]
    InvalidLegacy(PathBuf),
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String")]
pub(crate) struct SkillId(String);

impl TryFrom<String> for SkillId {
    type Error = ReceiptError;

    fn try_from(id: String) -> std::result::Result<Self, Self::Error> {
        if (1..=120).contains(&id.len()) && id.bytes().all(valid_name_byte) {
            return Ok(Self(id));
        }
        Err(ReceiptError::InvalidName(id))
    }
}

fn valid_name_byte(byte: u8) -> bool {
    byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-'
}

impl AsRef<Path> for SkillId {
    fn as_ref(&self) -> &Path {
        Path::new(&self.0)
    }
}

impl std::borrow::Borrow<str> for SkillId {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SkillId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String")]
pub(crate) struct FileHash(String);

impl FileHash {
    pub(crate) fn of(bytes: &[u8]) -> Self {
        let hash = Sha256::digest(bytes);
        Self(hash.iter().map(|byte| format!("{byte:02x}")).collect())
    }
}

impl TryFrom<String> for FileHash {
    type Error = ReceiptError;

    fn try_from(hash: String) -> std::result::Result<Self, Self::Error> {
        if hash.len() == 64 && hash.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Ok(Self(hash.to_ascii_lowercase()));
        }
        Err(ReceiptError::InvalidHash)
    }
}

#[derive(Serialize, Deserialize)]
struct Receipt {
    source: String,
    skill: SkillId,
    files: Files,
}

pub(crate) fn receipt(bytes: &[u8], name: &SkillId) -> Result<Files> {
    let receipt: Receipt = serde_json::from_slice(bytes)?;
    receipt.verify(name)?;
    Ok(receipt.files)
}

impl Receipt {
    fn verify(&self, name: &SkillId) -> Result<()> {
        if self.source != SOURCE_ID || &self.skill != name {
            return Err(ReceiptError::Foreign(name.clone()).into());
        }
        validate_files(&self.files)
    }
}

pub(crate) fn receipt_bytes(name: &SkillId, files: &Files) -> Result<Vec<u8>> {
    validate_files(files)?;
    let record = serde_json::json!({"source": SOURCE_ID, "skill": name, "files": files});
    Ok(serde_json::to_vec_pretty(&record)?)
}

fn validate_files(files: &Files) -> Result<()> {
    files
        .iter()
        .try_for_each(|(path, hashes)| validate_file(path, hashes))
}

fn validate_file(path: &str, hashes: &BTreeSet<FileHash>) -> Result<()> {
    if hashes.is_empty() || !valid_relative(path) {
        return Err(ReceiptError::InvalidPath(path.to_owned()).into());
    }
    Ok(())
}

fn valid_relative(path: &str) -> bool {
    path != RECEIPT
        && !path.contains(['\\', ':'])
        && path.split('/').all(|part| !matches!(part, "" | "." | ".."))
}

#[derive(Deserialize)]
struct Legacy {
    source: String,
    skills: Retired,
}

pub(crate) fn retired(source: &Path) -> Result<Retired> {
    let path = source.join("skills/legacy.json");
    let read = |bytes: Vec<u8>| parse_legacy(&bytes, &path);
    fs::read(&path).map_or_else(missing_legacy, read)
}

fn missing_legacy(error: std::io::Error) -> Result<Retired> {
    if error.kind() == ErrorKind::NotFound {
        return Ok(Retired::new());
    }
    Err(error.into())
}

fn parse_legacy(bytes: &[u8], path: &Path) -> Result<Retired> {
    let legacy: Legacy = serde_json::from_slice(bytes)?;
    legacy.verify(path)?;
    Ok(legacy.skills)
}

impl Legacy {
    fn verify(&self, path: &Path) -> Result<()> {
        if self.source != SOURCE_ID || !self.has_entries() {
            return Err(ReceiptError::InvalidLegacy(path.to_owned()).into());
        }
        self.skills.values().try_for_each(validate_files)
    }

    fn has_entries(&self) -> bool {
        self.skills
            .values()
            .all(|files| files.contains_key("SKILL.md"))
    }
}
