use super::Conflict;
use crate::Result;
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

pub(super) fn resolve(root: &Path) -> Result<PathBuf> {
    let path = std::path::absolute(root)?;
    let ancestor = path.ancestors().find(occupied).ok_or("Hedef kökü yok")?;
    let missing = path.strip_prefix(ancestor)?;
    complete(ancestor, missing)
}

fn occupied(path: &&Path) -> bool {
    let metadata = fs::symlink_metadata(path);
    !matches!(metadata, Err(error) if error.kind() == ErrorKind::NotFound)
}

fn complete(ancestor: &Path, missing: &Path) -> Result<PathBuf> {
    if missing.iter().any(|part| part == "..") {
        return Err(Conflict::InvalidFile(ancestor.join(missing)).into());
    }
    Ok(fs::canonicalize(ancestor)?.join(missing))
}

pub(super) fn verify(path: &Path) -> Result<()> {
    if resolve(path)? != path {
        return Err(Conflict::Changed(path.to_owned()).into());
    }
    Ok(())
}
