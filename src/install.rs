mod catalog;
mod changes;
mod planning;
mod report;
mod root;
mod transaction;

pub(crate) use catalog::Catalog;

use crate::{
    Result,
    ownership::{Cleanup, Conflict, FileHash, SkillId, read_destination_file, unchanged},
    source::SourceRepository,
};
use clap::Args as ClapArgs;
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

#[derive(ClapArgs, Default)]
pub struct InstallArgs {
    /// clean-skillcraft source checkout.
    #[arg(long, value_name = "DIR")]
    source: Option<PathBuf>,
    /// Target skill directories (defaults to ~/.agents/skills).
    #[arg(long = "skills-dir", value_name = "DIR")]
    skills_dirs: Vec<PathBuf>,
    /// Adopt unverified installations and replace conflicting package files, preserving unrelated files.
    #[arg(long)]
    force: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    Install,
    Force,
    Discover,
}

pub(crate) struct Applied(Plan);

pub(crate) struct Plan {
    skills: Vec<SkillUpdate>,
    roots: Vec<PathBuf>,
    cleanup: Cleanup,
}

enum InstallationState {
    Linked,
    New,
    Existing,
}

struct SkillUpdate {
    name: SkillId,
    destination: PathBuf,
    installations: BTreeSet<PathBuf>,
    state: InstallationState,
    files: Vec<FileUpdate>,
    unchanged: BTreeMap<PathBuf, FileHash>,
}

struct FileUpdate {
    relative: PathBuf,
    contents: Vec<u8>,
    previous: Option<Vec<u8>>,
    source_permissions: fs::Permissions,
}

pub fn run_install(args: InstallArgs) -> Result<Applied> {
    let source = SourceRepository::open(args.source.as_deref())?;
    let mode = args.mode();
    let roots = install_roots(args.skills_dirs)?;
    plan(&source, &roots, mode)?.apply()
}

impl InstallArgs {
    fn mode(&self) -> Mode {
        if self.force {
            return Mode::Force;
        }
        Mode::Install
    }
}

fn install_roots(mut roots: Vec<PathBuf>) -> Result<Vec<PathBuf>> {
    if roots.is_empty() {
        roots.push(user_home()?.join(".agents/skills"));
    }
    Ok(roots)
}

pub fn user_home() -> Result<PathBuf> {
    let key = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    parse_home(key, env::var_os(key))
}

fn parse_home(key: &str, value: Option<std::ffi::OsString>) -> Result<PathBuf> {
    let missing = || format!("{key} ortam değişkeni tanımlı değil");
    absolute_home(key, PathBuf::from(value.ok_or_else(missing)?))
}

pub(crate) fn absolute_home(key: &str, home: PathBuf) -> Result<PathBuf> {
    let invalid = || format!("{key} mutlak bir dizin yolu olmalı").into();
    home.is_absolute().then_some(home).ok_or_else(invalid)
}

pub(crate) fn plan(source: &SourceRepository, roots: &[PathBuf], mode: Mode) -> Result<Plan> {
    Catalog::load(source)?.plan(roots, mode)
}

impl Catalog {
    pub(crate) fn plan(&self, roots: &[PathBuf], mode: Mode) -> Result<Plan> {
        planning::Planner::new(self, mode).build(roots)
    }
}

impl Plan {
    pub(crate) fn check(&self) -> Result<()> {
        self.skills.iter().try_for_each(SkillUpdate::check)?;
        self.cleanup.check()
    }
}

impl SkillUpdate {
    fn is_new(&self) -> bool {
        matches!(self.state, InstallationState::New)
    }

    fn is_linked(&self) -> bool {
        matches!(self.state, InstallationState::Linked)
    }

    fn check(&self) -> Result<()> {
        let mut paths = self.installations.iter();
        paths.try_for_each(|path| self.check_location(path))?;
        self.check_files()
    }

    fn check_files(&self) -> Result<()> {
        let mut files = self.files.iter();
        files.try_for_each(|file| file.check(&self.destination))?;
        let mut unchanged = self.unchanged.iter();
        unchanged.try_for_each(|(path, digest)| self.check_unchanged(path, digest))
    }

    fn check_location(&self, path: &Path) -> Result<()> {
        if self.resolve(path)? != self.destination {
            return Err(Conflict::Changed(path.to_owned()).into());
        }
        Ok(())
    }

    fn resolve(&self, path: &Path) -> Result<PathBuf> {
        if !self.is_new() {
            return self.resolve_existing(path);
        }
        self.resolve_new(path)
    }

    fn resolve_existing(&self, path: &Path) -> Result<PathBuf> {
        if !self.is_linked() && path.is_symlink() {
            return Err(Conflict::Changed(path.to_owned()).into());
        }
        Ok(fs::canonicalize(path)?)
    }

    fn resolve_new(&self, path: &Path) -> Result<PathBuf> {
        ensure_missing(path)?;
        let parent = path.parent().ok_or("Skill üst dizini yok")?;
        Ok(root::resolve(parent)?.join(&self.name))
    }

    fn check_unchanged(&self, relative: &Path, digest: &FileHash) -> Result<()> {
        let data = read_destination_file(&self.destination, relative)?;
        let current = data.as_deref().map(FileHash::of);
        let path = self.destination.join(relative);
        unchanged(&path, current.as_ref(), Some(digest))
    }
}

impl FileUpdate {
    fn check(&self, destination: &Path) -> Result<()> {
        if read_destination_file(destination, &self.relative)? != self.previous {
            return Err(Conflict::Changed(destination.join(&self.relative)).into());
        }
        Ok(())
    }
}

fn ensure_missing(path: &Path) -> Result<()> {
    if let Err(error) = fs::symlink_metadata(path) {
        return require_not_found(error);
    }
    Err(Conflict::Changed(path.to_owned()).into())
}

fn require_not_found(error: std::io::Error) -> Result<()> {
    if error.kind() == ErrorKind::NotFound {
        return Ok(());
    }
    Err(error.into())
}

#[cfg(test)]
mod home_tests;

#[cfg(test)]
mod source_tests;

#[cfg(test)]
mod transaction_tests;
