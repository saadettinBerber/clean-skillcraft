use super::cli_copy::{CliCopy, with_cleanup};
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
    let checked = workspace.check(&snapshot, check);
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
        Self::claim(path)
    }

    fn claim(path: PathBuf) -> Result<Self> {
        let failed = |err| format!("Denetim dizini doğrulanamadı ({}): {err}", path.display());
        let identity = Handle::from_path(&path).map_err(failed)?;
        Ok(Self { path, identity })
    }

    fn write(&self, built: &Path, expected: &[u8]) -> Result<CliCopy> {
        let write = self.create_snapshot(built, expected);
        write.map_err(|err| with_cleanup(err, self.close()))
    }

    fn create_snapshot(&self, built: &Path, expected: &[u8]) -> Result<CliCopy> {
        let name = built.file_name().ok_or("CLI dosya adı eksik")?;
        let permissions = fs::metadata(built)?.permissions();
        let file = self.create_file(self.path.join(name))?;
        CliCopy::write(file, expected, permissions)
    }

    fn create_file(&self, path: PathBuf) -> Result<(fs::File, PathBuf)> {
        self.verify()?;
        Ok((fs::File::create_new(&path)?, path))
    }

    fn check(&self, snapshot: &CliCopy, check: impl FnOnce(&Path) -> Result<()>) -> Result<()> {
        self.verify()?;
        snapshot.verify()?;
        check(snapshot.path())
    }

    fn verify(&self) -> Result<()> {
        unchanged(&self.path, fs::symlink_metadata(&self.path)?.is_dir(), true)?;
        unchanged(&self.path, &Handle::from_path(&self.path)?, &self.identity)
    }

    fn cleanup(self, snapshot: CliCopy) -> Result<()> {
        self.verify()?;
        let removed = snapshot.remove();
        drop(snapshot);
        finish(removed, self.close())
    }

    fn close(&self) -> Result<()> {
        self.verify()?;
        let failed = |err| format!("{}: {err}", self.path.display());
        Ok(fs::remove_dir(&self.path).map_err(failed)?)
    }
}

fn finish(checked: Result<()>, cleanup: Result<()>) -> Result<()> {
    match checked {
        Ok(()) => cleanup,
        Err(cause) => Err(with_cleanup(cause, cleanup)),
    }
}
