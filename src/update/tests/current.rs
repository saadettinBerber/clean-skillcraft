use super::{COMPLETE, assert_installed_skill, create_bin, shared_root_plan};
use crate::{
    Result,
    locking::lock,
    ownership::Conflict,
    update::{Binary, Status},
};
use std::{
    fs,
    path::{Path, PathBuf},
};
use tempfile::tempdir;

#[test]
fn deletion_of_a_current_cli_during_publication_rolls_back_skills() {
    let directory = tempdir().unwrap();
    let cli = CurrentCli::install(directory.path());

    cli.assert_rollback_after(|path| fs::remove_file(path).unwrap());

    assert!(!cli.path.try_exists().unwrap());
}

#[test]
fn edits_to_a_current_cli_survive_the_skill_rollback() {
    let directory = tempdir().unwrap();
    let cli = CurrentCli::install(directory.path());

    cli.assert_rollback_after(|path| fs::write(path, b"another version").unwrap());

    assert_eq!(fs::read(&cli.path).unwrap(), b"another version");
}

#[cfg(unix)]
#[test]
fn losing_execute_permission_on_a_current_cli_rolls_back_skills() {
    let directory = tempdir().unwrap();
    let cli = CurrentCli::install(directory.path());

    cli.assert_rollback_after(|path| super::permissions::set_mode(path, 0o644));

    assert_eq!(super::permissions::mode(&cli.path), 0o644);
}

struct CurrentCli {
    root: PathBuf,
    path: PathBuf,
    status: Status,
}

impl CurrentCli {
    fn install(directory: &Path) -> Self {
        let root = directory.canonicalize().unwrap();
        let path = install_binary(&root);
        let status = Status::classify(&path, COMPLETE.to_vec()).unwrap();
        Self { root, path, status }
    }

    fn assert_rollback_after(&self, change: impl FnOnce(&Path)) {
        let error = self.publish_with(change).map(drop).unwrap_err();
        let expected = Conflict::Changed(self.path.clone());
        assert_eq!(error.downcast_ref(), Some(&expected), "{error}");
        assert!(!self.root.join("simple").try_exists().unwrap());
    }

    fn publish_with(&self, change: impl FnOnce(&Path)) -> Result<crate::install::Applied> {
        let root = lock(self.root.clone())?;
        let cli = Binary { source: &self.root, root: &root };
        let plan = shared_root_plan(&self.root);
        plan.apply_update(&root, || self.finish(cli, change))
    }

    fn finish(&self, cli: Binary<'_>, change: impl FnOnce(&Path)) -> Result<()> {
        assert_installed_skill(&self.root);
        assert!(matches!(&self.status, Status::Current(bytes) if bytes == COMPLETE));
        change(&self.path);
        cli.apply(&self.status, &self.path)
    }
}

fn install_binary(root: &Path) -> PathBuf {
    let path = create_bin(root).join("tool");
    write_executable(&path);
    path
}

fn write_executable(path: &Path) {
    fs::write(path, COMPLETE).unwrap();
    #[cfg(unix)]
    super::permissions::set_mode(path, 0o755);
}
