use super::{InstallArgs, run_install};
use std::{
    fs,
    path::{Path, PathBuf},
};

struct Checkout {
    _root: tempfile::TempDir,
    source: PathBuf,
    installed: PathBuf,
}

impl Checkout {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("source checkout");
        let installed = root.path().join("installed skills");
        let repository = Path::new(env!("CARGO_MANIFEST_DIR"));
        copy_tree(&repository.join("skills"), &source.join("skills"));
        fs::copy(repository.join("Cargo.toml"), source.join("Cargo.toml")).unwrap();
        Self {
            _root: root,
            source,
            installed,
        }
    }

    fn install_args(&self) -> InstallArgs {
        InstallArgs {
            source: Some(self.source.clone()),
            skills_dirs: vec![self.installed.clone()],
            force: false,
        }
    }

    fn assert_rejected_before_install(&self, cause: &str) {
        let error = run_install(self.install_args()).unwrap_err().to_string();
        assert!(error.contains(cause), "expected {cause} in {error}");
        assert!(!self.installed.exists(), "target created for {cause}");
    }
}

#[test]
fn force_cannot_bypass_package_identity_even_with_a_matching_binary() {
    let checkout = Checkout::new();
    fs::write(
        checkout.source.join("Cargo.toml"),
        "[package]\nname = 'another-project'\nversion = '1.0.0'\n\n[[bin]]\nname = 'clean-skillcraft'\n",
    ).unwrap();
    let mut args = checkout.install_args();
    args.force = true;

    let error = run_install(args).unwrap_err().to_string();

    assert!(error.contains("Cargo.toml"), "{error}");
    assert!(!checkout.installed.exists());
}

#[test]
fn malformed_manifest_cannot_create_an_installation() {
    let checkout = Checkout::new();
    fs::write(
        checkout.source.join("Cargo.toml"),
        "[package]\nname = 'clean-skillcraft'\n[",
    )
    .unwrap();

    checkout.assert_rejected_before_install("Cargo.toml");
}

#[test]
fn missing_generated_output_cannot_retire_an_installed_skill() {
    let checkout = Checkout::new();
    run_install(checkout.install_args()).unwrap();
    let skill = "clean-code-tests/SKILL.md";
    let installed = checkout.installed.join(skill);
    let original = fs::read(&installed).unwrap();
    fs::remove_file(checkout.source.join("skills").join(skill)).unwrap();

    let result = run_install(checkout.install_args());

    assert_eq!(fs::read(&installed).ok(), Some(original));
    assert!(
        checkout
            .installed
            .join("clean-code-tests/.clean-skillcraft-source.json")
            .is_file()
    );
    let error = result.unwrap_err().to_string();
    assert!(error.contains("clean-code-tests"), "{error}");
}

#[test]
fn stale_generated_output_blocks_the_entire_install() {
    let checkout = Checkout::new();
    fs::write(
        checkout.source.join("skills/clean-code-tests/SKILL.md"),
        "---\nname: clean-code-tests\n---\nStale rules",
    )
    .unwrap();

    checkout.assert_rejected_before_install("clean-code-tests");
}

#[test]
fn missing_direct_source_skill_blocks_installation() {
    let checkout = Checkout::new();
    fs::remove_file(checkout.source.join("skills/simple/SKILL.md")).unwrap();

    checkout.assert_rejected_before_install("simple");
}

#[test]
fn malformed_frontmatter_on_a_direct_skill_blocks_installation() {
    let checkout = Checkout::new();
    fs::write(
        checkout.source.join("skills/codebase-research/SKILL.md"),
        "invalid",
    )
    .unwrap();

    checkout.assert_rejected_before_install("codebase-research");
}

#[test]
fn direct_source_skill_names_must_match_their_directories() {
    for name in ["codebase-research", "simple"] {
        let checkout = Checkout::new();
        let path = checkout.source.join("skills").join(name).join("SKILL.md");
        let original = fs::read_to_string(&path).unwrap();
        let renamed = original.replacen(&format!("name: {name}"), "name: different-skill", 1);
        fs::write(&path, renamed).unwrap();

        checkout.assert_rejected_before_install(name);
    }
}

fn copy_tree(source: &Path, destination: &Path) {
    fs::create_dir_all(destination).unwrap();
    for item in fs::read_dir(source).unwrap() {
        let item = item.unwrap();
        let target = destination.join(item.file_name());
        if item.file_type().unwrap().is_dir() {
            copy_tree(&item.path(), &target);
        } else {
            fs::copy(item.path(), target).unwrap();
        }
    }
}
