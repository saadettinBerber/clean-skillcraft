use crate::{
    Result,
    ownership::{FileHash, unchanged},
};
use same_file::Handle;
use std::{
    fs::{self, File, Permissions},
    io::{Read, Write},
    path::{Path, PathBuf},
};

type Failure = Box<dyn std::error::Error>;

pub(super) struct CliCopy {
    path: PathBuf,
    identity: Handle,
    hash: FileHash,
    permissions: Permissions,
}

impl CliCopy {
    pub(super) fn write(
        (file, path): (File, PathBuf),
        bytes: &[u8],
        permissions: Permissions,
    ) -> Result<Self> {
        let identity = Handle::from_file(file)?;
        let hash = FileHash::of(bytes);
        let copy = Self { path, identity, hash, permissions };
        copy.populate(bytes)
    }

    fn populate(mut self, bytes: &[u8]) -> Result<Self> {
        let write = self.write_contents(bytes);
        self.identity = write.map_err(|err| with_cleanup(err, self.remove_partial()))?;
        Ok(self)
    }

    fn write_contents(&self, bytes: &[u8]) -> Result<Handle> {
        let mut file = self.identity.as_file();
        file.write_all(bytes)?;
        file.set_permissions(self.permissions.clone())?;
        self.read_handle()
    }

    fn read_handle(&self) -> Result<Handle> {
        let path = &self.path;
        unchanged(path, fs::symlink_metadata(path)?.is_file(), true)?;
        let reader = Handle::from_file(File::open(path)?)?;
        unchanged(path, &reader, &self.identity).map(|()| reader)
    }

    fn remove_partial(&self) -> Result<()> {
        self.read_handle()?;
        Ok(fs::remove_file(&self.path)?)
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
        let reader = self.read_handle()?;
        self.verify_contents(reader.as_file())
    }

    fn verify_contents(&self, mut file: &File) -> Result<()> {
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        unchanged(&self.path, self.matches(&bytes), true)?;
        self.verify_path()
    }

    fn verify_path(&self) -> Result<()> {
        let current = self.read_handle()?;
        let permissions = current.as_file().metadata()?.permissions();
        unchanged(&self.path, &permissions, &self.permissions)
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

pub(super) fn with_cleanup(cause: Failure, cleanup: Result<()>) -> Failure {
    match cleanup {
        Ok(()) => cause,
        Err(err) => format!("{cause}. Temizlik başarısız: {err}").into(),
    }
}

#[cfg(test)]
mod tests;
