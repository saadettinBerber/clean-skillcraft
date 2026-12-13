use crate::{checkout::copy_checkout, source::SourceRepository};
use std::fs;
use tempfile::{TempDir, tempdir};

#[test]
fn update_accepts_a_checkout_that_retired_a_generated_skill() {
    let checkout = without_reviewer();

    let source = SourceRepository::preflight(Some(checkout.path())).unwrap();

    assert_eq!(source.path(), checkout.path().canonicalize().unwrap());
}

#[test]
fn install_still_checks_the_running_catalog() {
    let checkout = without_reviewer();

    let result = SourceRepository::open(Some(checkout.path()));

    let error = result.map(drop).unwrap_err().to_string();
    assert!(error.contains("verified-notes-reviewer"), "{error}");
}

#[test]
fn update_rejects_a_different_package_before_building() {
    let checkout = another_package();

    let result = SourceRepository::preflight(Some(checkout.path()));

    assert_package_error(result.map(drop).unwrap_err().to_string());
}

fn assert_package_error(error: String) {
    assert!(error.contains("Cargo.toml"), "{error}");
    assert!(error.contains("clean-skillcraft"), "{error}");
}

fn without_reviewer() -> TempDir {
    let checkout = source_checkout();
    let skills = checkout.path().join("skills");
    remove_reviewer(&skills);
    checkout
}

fn remove_reviewer(skills: &std::path::Path) {
    let template = skills.join("templates/verified-notes-reviewer.template.md");
    fs::remove_file(template).unwrap();
    fs::remove_dir_all(skills.join("verified-notes-reviewer")).unwrap();
}

fn another_package() -> TempDir {
    let checkout = source_checkout();
    let manifest = checkout.path().join("Cargo.toml");
    fs::write(manifest, "[package]\nname = 'other-package'\n").unwrap();
    checkout
}

fn source_checkout() -> TempDir {
    let checkout = tempdir().unwrap();
    copy_checkout(checkout.path());
    checkout
}
