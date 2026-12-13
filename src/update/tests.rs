#[path = "../../tests/fixtures/cargo_messages.rs"]
mod cargo_messages;

use super::{Metadata, executable, replace_cli};
use crate::{Result, locking::lock_roots};
use std::{
    fs,
    path::{Path, PathBuf},
};
use tempfile::tempdir;

#[test]
fn failed_replacement_restores_cli_even_after_partial_write() {
    let dir = tempdir().unwrap();
    let cli = dir.path().join("tool");
    fs::write(&cli, b"previous").unwrap();
    assert_restored(&cli);
}

fn assert_restored(cli: &Path) {
    let error = replace_cli(cli, || fail_after_write(cli)).unwrap_err();
    assert!(error.to_string().contains("failed install"));
    assert_eq!(fs::read(cli).unwrap(), b"previous");
}

#[test]
fn failed_first_install_leaves_no_partial_binary() {
    let dir = tempdir().unwrap();
    let cli = dir.path().join("tool");
    assert!(replace_cli(&cli, || fail_after_write(&cli)).is_err());
    assert!(!cli.exists());
}

fn fail_after_write(cli: &Path) -> Result<()> {
    fs::write(cli, b"partial")?;
    Err("failed install".into())
}

#[test]
fn a_second_writer_cannot_lock_the_same_root_until_release() {
    let dir = tempdir().unwrap();
    let roots = [dir.path().to_owned()];
    check_overlap(&roots);
    lock_roots(&roots).unwrap();
}

fn check_overlap(roots: &[PathBuf]) {
    let _first = lock_roots(roots).unwrap();
    assert!(lock_roots(roots).is_err());
}

#[test]
fn a_root_listed_twice_needs_only_one_lock() {
    let dir = tempdir().unwrap();
    let paths = [dir.path().to_owned(), dir.path().join(".")];
    assert_eq!(lock_roots(&paths).unwrap().len(), 1);
}

#[test]
fn cargo_metadata_must_identify_the_selected_checkout() {
    let manifest = Path::new("local checkout/Cargo.toml");
    let data: Metadata = serde_json::from_str(&cargo_messages::metadata(manifest)).unwrap();
    data.validate(manifest).unwrap();
    assert!(data.validate(Path::new("member/Cargo.toml")).is_err());
}

#[test]
fn cargo_artifacts_select_only_the_requested_executable() {
    let binary = Path::new("build dir/clean-skillcraft");
    let message = cargo_messages::artifact(binary);
    let output = format!("{OTHER_MESSAGES}\n{message}\n");
    assert_eq!(executable(output.as_bytes()).unwrap(), binary);
}

const OTHER_MESSAGES: &str = r#"
{"reason":"compiler-artifact","target":{"name":"dependency","kind":["bin"]},"executable":"other"}
{"reason":"compiler-artifact","target":{"name":"clean-skillcraft","kind":["example"]},"executable":"example"}
{"reason":"build-finished","success":true}
"#;

#[test]
fn cargo_success_without_a_binary_is_rejected() {
    assert!(executable(OTHER_MESSAGES.as_bytes()).is_err());
}

#[test]
fn cargo_root_can_also_be_the_skill_root() {
    let temp = tempdir().unwrap();
    let source = crate::source::SourceRepository::open(None).unwrap();
    let root = temp.path().canonicalize().unwrap();
    install_with_shared_root(&source, &root);
}

fn install_with_shared_root(source: &crate::source::SourceRepository, root: &Path) {
    let roots = [root.to_owned()];
    let plan = crate::install::plan(source, &roots, crate::install::Mode::Update).unwrap();
    let lock = crate::locking::lock(root.to_owned()).unwrap();
    publish_current(source.path(), &lock, plan);
}

fn publish_current(source: &Path, root: &crate::locking::LockedRoot, plan: crate::install::Plan) {
    let cli = super::Binary { source, root };
    fs::create_dir_all(root.path().join("bin")).unwrap();
    fs::write(cli.installed(), b"already current").unwrap();
    cli.commit(plan, &cli.installed()).unwrap();
}
