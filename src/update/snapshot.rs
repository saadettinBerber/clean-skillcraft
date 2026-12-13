use super::cli_copy::CliCopy;
use crate::{Result, ownership::unchanged};
use same_file::Handle;
use std::{
    fs,
    path::{Path, PathBuf},
};

pub(super) fn check_snapshot(
    built: &Path,
    expected: &[u8],
    check: impl FnOnce(&Path) -> Result<()>,
) -> Result<()> {
    let workspace = Workspace::create(built)?;
    let snapshot = workspace.write(built, expected)?;
    let checked = check(snapshot.path());
    finish(checked, workspace.cleanup(snapshot))
}

struct Workspace {
    path: PathBuf,
    identity: Handle,
}

impl Workspace {
    fn create(built: &Path) -> Result<Self> {
        let parent = built.parent().ok_or("Derleme dizini eksik")?;
        let path = tempfile::tempdir_in(parent)?.keep();
        let identity = Handle::from_path(&path)?;
        Ok(Self { path, identity })
    }

    fn write(&self, built: &Path, expected: &[u8]) -> Result<CliCopy> {
        let path = self
            .path
            .join(built.file_name().ok_or("CLI dosya adı eksik")?);
        let permissions = fs::metadata(built)?.permissions();
        let file = fs::File::create_new(&path)?;
        CliCopy::write((file, path), expected, permissions)
    }

    fn verify(&self) -> Result<()> {
        unchanged(&self.path, fs::symlink_metadata(&self.path)?.is_dir(), true)?;
        unchanged(&self.path, &Handle::from_path(&self.path)?, &self.identity)
    }

    fn cleanup(self, snapshot: CliCopy) -> Result<()> {
        self.verify()?;
        snapshot.remove()?;
        self.verify()?;
        Ok(fs::remove_dir(self.path)?)
    }
}

fn finish(checked: Result<()>, cleanup: Result<()>) -> Result<()> {
    match (checked, cleanup) {
        (Err(cause), Err(err)) => {
            Err(format!("{cause}. Denetim dizini temizlenemedi: {err}").into())
        }
        (outcome, clean) => outcome.and(clean),
    }
}
