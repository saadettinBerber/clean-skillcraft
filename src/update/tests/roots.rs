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

#[test]
fn discovery_rejects_empty_codex_home() {
    assert_invalid_discovery("CODEX_HOME", "");
}

#[test]
fn discovery_rejects_relative_codex_home() {
    assert_invalid_discovery("CODEX_HOME", "codex");
}

#[test]
fn discovery_rejects_empty_claude_config_dir() {
    assert_invalid_discovery("CLAUDE_CONFIG_DIR", "");
}

#[test]
fn discovery_rejects_relative_claude_config_dir() {
    assert_invalid_discovery("CLAUDE_CONFIG_DIR", "claude");
}

fn assert_invalid_discovery(key: &str, path: &str) {
    let home = tempdir().unwrap();
    let lookup = |name: &str| (name == key).then(|| PathBuf::from(path));
    let error = crate::update::discovery_roots(home.path(), lookup).unwrap_err();
    assert!(error.to_string().contains(key), "{key}={path:?}: {error}");
}

#[test]
fn absent_overrides_use_platform_home_subdirectories() {
    let home = tempdir().unwrap();

    let roots = crate::update::discovery_roots(home.path(), |_| None).unwrap();

    let expected = [".agents/skills", ".codex/skills", ".claude/skills"];
    assert_eq!(roots, expected.map(|part| home.path().join(part)));
}

#[test]
fn configured_codex_home_replaces_the_default_codex_directory() {
    let home = tempdir().unwrap();
    let configured = home.path().join("custom codex");

    let roots = discover_with_codex(home.path(), &configured);

    assert_eq!(roots, custom_codex_roots(home.path()));
}

fn discover_with_codex(home: &Path, configured: &Path) -> Vec<PathBuf> {
    let lookup = |key: &str| (key == "CODEX_HOME").then(|| configured.to_owned());
    crate::update::discovery_roots(home, lookup).unwrap()
}

fn custom_codex_roots(home: &Path) -> [PathBuf; 3] {
    let expected = [".agents/skills", "custom codex/skills", ".claude/skills"];
    expected.map(|part| home.join(part))
}
