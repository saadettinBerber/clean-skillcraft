use crate::update::executable_root;
use std::{
    fs,
    path::{Path, PathBuf},
};
use tempfile::tempdir;

#[test]
fn cargo_json_metadata_identifies_the_installation_root() {
    assert_tracked_root(".crates2.json");
}

#[test]
fn legacy_cargo_toml_metadata_identifies_the_installation_root() {
    assert_tracked_root(".crates.toml");
}

fn assert_tracked_root(marker: &str) {
    let root = tempdir().unwrap();
    fs::write(root.path().join(marker), b"").unwrap();
    let exe = executable_in(root.path(), "bin");
    assert_eq!(executable_root(&exe).as_deref(), Some(root.path()));
}

#[test]
fn bin_without_cargo_metadata_does_not_identify_an_installation() {
    let root = tempdir().unwrap();
    let exe = executable_in(root.path(), "bin");

    assert_eq!(executable_root(&exe), None);
}

#[test]
fn cargo_metadata_does_not_select_an_executable_outside_bin() {
    let root = tempdir().unwrap();
    fs::write(root.path().join(".crates2.json"), b"").unwrap();
    let exe = executable_in(root.path(), "debug");

    assert_eq!(executable_root(&exe), None);
}

fn executable_in(root: &Path, directory: &str) -> PathBuf {
    fs::create_dir(root.join(directory)).unwrap();
    let path = root.join(directory).join("clean-skillcraft");
    fs::write(&path, b"binary").unwrap();
    path
}
