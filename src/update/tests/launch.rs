use crate::{
    Result,
    update::{cargo, check_generated, pull},
};
use std::io;
use tempfile::tempdir;

#[test]
fn pull_reports_the_program_action_and_launch_failure() {
    let root = tempdir().unwrap();

    let result = pull(&root.path().join("missing checkout"));

    assert_launch_failure(result, "git pull");
}

#[test]
fn metadata_reports_the_program_action_and_launch_failure() {
    let root = tempdir().unwrap();

    let result = cargo::validate_package(&root.path().join("missing checkout"));

    assert_launch_failure(result, "cargo metadata");
}

#[test]
fn build_reports_the_program_action_and_launch_failure() {
    let root = tempdir().unwrap();

    let result = cargo::build(&root.path().join("missing checkout"));

    assert_launch_failure(result, "cargo build");
}

#[test]
fn install_reports_the_program_action_and_launch_failure() {
    let root = tempdir().unwrap();

    let result = cargo::install(&root.path().join("missing checkout"), root.path());

    assert_launch_failure(result, "cargo install");
}

#[test]
fn a_missing_built_cli_identifies_the_generate_step() {
    let root = tempdir().unwrap();
    let binary = root.path().join("missing-cli");

    let result = check_generated(&binary, root.path());

    assert_launch_failure(result, "missing-cli generate");
}

#[test]
fn generate_reports_launch_failure_even_when_the_binary_exists() {
    let root = tempdir().unwrap();
    let binary = std::env::current_exe().unwrap();

    let result = check_generated(&binary, &root.path().join("missing checkout"));

    assert_launch_failure(result, &format!("{} generate", binary.display()));
}

fn assert_launch_failure<T>(result: Result<T>, command: &str) {
    let error = result.map(drop).unwrap_err();
    let message = error.to_string();
    assert!(message.contains(command), "{message}");
    assert_io_source(error.as_ref());
}

fn assert_io_source(error: &dyn std::error::Error) {
    let source = error.source().unwrap().downcast_ref::<io::Error>().unwrap();
    assert!(error.to_string().contains(&source.to_string()), "{error}");
}
