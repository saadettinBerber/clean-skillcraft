//! Compare normalized text without rewriting current outputs. Publish changed files atomically.

use super::{Result, normalize};
use std::{
    fs,
    io::{ErrorKind, Write},
    path::Path,
};
use tempfile::NamedTempFile;

#[derive(Clone, Copy)]
pub(super) enum Mode {
    Check,
    Write,
}

impl Mode {
    pub(super) fn update(self, output: &Path, text: &str) -> Result<bool> {
        if current(output)?.as_deref() == Some(text) {
            return Ok(false);
        }
        self.on_change(output, text)
    }

    fn on_change(self, output: &Path, text: &str) -> Result<bool> {
        match self {
            Self::Check => Err(stale(output).into()),
            Self::Write => publish(output, text).map(|()| true),
        }
    }
}

fn current(path: &Path) -> Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(normalize(&text))),
        Err(error) => read_failure(path, error),
    }
}

fn read_failure(path: &Path, error: std::io::Error) -> Result<Option<String>> {
    if error.kind() == ErrorKind::NotFound {
        return Ok(None);
    }
    Err(format!("{}: {error}", path.display()).into())
}

fn stale(output: &Path) -> String {
    let output = output.display();
    format!("{output} is missing or stale; run cargo run --locked -- generate")
}

fn publish(output: &Path, text: &str) -> Result<()> {
    let mut temporary = prepare(output)?;
    temporary.write_all(text.as_bytes())?;
    temporary.persist(output)?;
    Ok(())
}

fn prepare(output: &Path) -> Result<NamedTempFile> {
    let parent = output.parent().ok_or("output has no parent directory")?;
    fs::create_dir_all(parent)?;
    let temporary = NamedTempFile::new_in(parent)?;
    preserve_permissions(temporary, output)
}

fn preserve_permissions(file: NamedTempFile, output: &Path) -> Result<NamedTempFile> {
    if output.try_exists()? {
        apply_permissions(file.as_file(), output)?;
    }
    Ok(file)
}

fn apply_permissions(file: &fs::File, output: &Path) -> Result<()> {
    let permissions = output.metadata()?.permissions();
    Ok(file.set_permissions(permissions)?)
}
