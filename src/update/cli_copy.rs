use crate::{
    Result,
    ownership::{FileHash, unchanged},
};
use same_file::Handle;
use std::{
    fs::{self, File, Permissions},
    io::Write,
    path::{Path, PathBuf},
};

pub(super) struct CliCopy {
    path: PathBuf,
    identity: Handle,
    hash: FileHash,
    permissions: Permissions,
}

impl CliCopy {
    pub(super) fn write(
        (mut file, path): (File, PathBuf),
        bytes: &[u8],
        permissions: Permissions,
    ) -> Result<Self> {
        let identity = read_handle(&file, &path)?;
        file.write_all(bytes)?;
        file.set_permissions(permissions.clone())?;
        Ok(Self { path, identity, hash: FileHash::of(bytes), permissions })
    }

    pub(super) fn path(&self) -> &Path {
        &self.path
    }

    pub(super) fn matches(&self, bytes: &[u8]) -> bool {
        self.hash == FileHash::of(bytes)
    }

    pub(super) fn permissions_changed(&self, installed: &Path) -> Result<bool> {
        Ok(self.permissions != fs::metadata(installed)?.permissions())
    }

    pub(super) fn verify(&self) -> Result<()> {
        let meta = fs::symlink_metadata(&self.path)?;
        unchanged(
            &self.path,
            meta.is_file() && meta.permissions() == self.permissions,
            true,
        )?;
        unchanged(&self.path, &Handle::from_path(&self.path)?, &self.identity)?;
        unchanged(&self.path, self.matches(&fs::read(&self.path)?), true)
    }

    pub(super) fn remove(&self) -> Result<()> {
        self.verify()?;
        Ok(fs::remove_file(&self.path)?)
    }

    pub(super) fn restore(self, target: &Path) -> Result<()> {
        self.verify()?;
        let keep = |err| format!("{err}. Yedek: {}", self.path.display());
        Ok(fs::rename(&self.path, target).map_err(keep)?)
    }
}

fn read_handle(file: &File, path: &Path) -> Result<Handle> {
    let reader = Handle::from_path(path)?;
    let writer = Handle::from_file(file.try_clone()?)?;
    unchanged(path, &reader, &writer)?;
    Ok(reader)
}
