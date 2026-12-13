use crate::{Result, generate};
use std::{
    env,
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
};
use thiserror::Error;

pub(crate) struct SourceRepository(PathBuf);

#[derive(Debug, Error)]
enum SourceError {
    #[error("Kaynak repo bulunamadı. --source ile clean-skillcraft klasörünü belirtin.")]
    MissingCheckout,
    #[error("{}: clean-skillcraft paketi bekleniyordu", .0.display())]
    WrongPackage(PathBuf),
    #[error("{}: geçersiz paket bildirimi: {source}", path.display())]
    InvalidManifest {
        path: PathBuf,
        source: toml::de::Error,
    },
    #[error("{}: skill adı klasörle uyuşmuyor", .0.display())]
    WrongSkill(PathBuf),
    #[error("{}: kaynakta sembolik bağlantı kullanılamaz", .0.display())]
    LinkedSource(PathBuf),
}

impl SourceRepository {
    pub(crate) fn open(explicit: Option<&Path>) -> Result<Self> {
        let source = Self::preflight(explicit)?;
        generate::check_all(&source.0)?;
        Ok(source)
    }

    pub(crate) fn preflight(explicit: Option<&Path>) -> Result<Self> {
        let path = resolve(explicit)?;
        validate_manifest(&path.join("Cargo.toml"))?;
        validate_skills(&path.join("skills"))?;
        Ok(Self(path))
    }

    pub(crate) fn path(&self) -> &Path {
        &self.0
    }
}

fn resolve(explicit: Option<&Path>) -> Result<PathBuf> {
    match explicit {
        Some(path) => Ok(fs::canonicalize(path)?),
        None => discover(&env::current_dir()?),
    }
}

fn discover(current: &Path) -> Result<PathBuf> {
    let mut candidates = checkout_candidates(current);
    let found = candidates.find(|dir| is_checkout(dir));
    let path = found.ok_or(SourceError::MissingCheckout)?;
    Ok(fs::canonicalize(path)?)
}

fn checkout_candidates(current: &Path) -> impl Iterator<Item = &Path> {
    let fallback = Path::new(env!("CARGO_MANIFEST_DIR"));
    current.ancestors().chain([fallback])
}

fn is_checkout(dir: &Path) -> bool {
    dir.join("Cargo.toml").is_file() && dir.join("skills").is_dir()
}

fn validate_manifest(path: &Path) -> Result<()> {
    let contents = fs::read_to_string(path)?;
    let manifest = parse_manifest(path, &contents)?;
    let package = manifest.get("package").and_then(|table| table.get("name"));
    verify_package_name(path, package.and_then(toml::Value::as_str))
}

fn parse_manifest(path: &Path, contents: &str) -> Result<toml::Table> {
    let path = path.to_owned();
    let invalid = |source| SourceError::InvalidManifest { path, source };
    Ok(contents.parse::<toml::Table>().map_err(invalid)?)
}

fn verify_package_name(path: &Path, name: Option<&str>) -> Result<()> {
    if name != Some(env!("CARGO_PKG_NAME")) {
        return Err(SourceError::WrongPackage(path.to_owned()).into());
    }
    Ok(())
}

fn validate_skills(root: &Path) -> Result<()> {
    reject_link(root)?;
    fs::read_dir(root)?.try_for_each(|entry| validate_entry(&entry?))
}

fn validate_entry(entry: &fs::DirEntry) -> Result<()> {
    let directory = entry.path();
    reject_link(&directory)?;
    let path = directory.join("SKILL.md");
    check_document(&path, entry)
}

fn check_document(path: &Path, entry: &fs::DirEntry) -> Result<()> {
    if entry.file_type()?.is_dir() && has_skill_entry(path)? {
        validate_skill_name(path, &entry.file_name())?;
    }
    Ok(())
}

pub(crate) fn has_skill_entry(path: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(meta) => reject_link_type(path, meta.file_type()).map(|()| true),
        Err(error) => missing_entry(error),
    }
}

fn missing_entry(error: std::io::Error) -> Result<bool> {
    if error.kind() == std::io::ErrorKind::NotFound {
        return Ok(false);
    }
    Err(error.into())
}

fn reject_link(path: &Path) -> Result<()> {
    reject_link_type(path, fs::symlink_metadata(path)?.file_type())
}

fn reject_link_type(path: &Path, kind: fs::FileType) -> Result<()> {
    if kind.is_symlink() {
        return Err(SourceError::LinkedSource(path.to_owned()).into());
    }
    Ok(())
}

fn validate_skill_name(path: &Path, expected: &OsStr) -> Result<()> {
    let text = generate::read_text(path)?;
    let (header, _) = generate::split_skill(&text, path)?;
    verify_name(path, header, expected)
}

fn verify_name(path: &Path, header: &str, expected: &OsStr) -> Result<()> {
    let names = header.lines().filter_map(|line| line.strip_prefix("name:"));
    let matches = names.map(str::trim).map(OsStr::new).eq([expected]);
    let invalid_name = || SourceError::WrongSkill(path.to_owned());
    Ok(matches.then_some(()).ok_or_else(invalid_name)?)
}
