use super::{InstallArgs, run_install};
use std::{
    fs,
    path::{Path, PathBuf},
};

const TEST_SKILL: &str = "clean-code-tests/SKILL.md";
const TEST_RECEIPT: &str = "clean-code-tests/.clean-skillcraft-source.json";

#[test]
fn force_cannot_bypass_package_identity_even_with_a_matching_binary() {
    let checkout = Checkout::new();
    checkout.write_manifest("[package]\nname = 'another-project'\nversion = '1.0.0'\n\n[[bin]]\nname = 'clean-skillcraft'\n");
    checkout.assert_rejected_before_install(checkout.forced(), "Cargo.toml");
}

#[test]
fn malformed_manifest_cannot_create_an_installation() {
    let checkout = Checkout::new();
    checkout.write_manifest("[package]\nname = 'clean-skillcraft'\n[");
    checkout.assert_rejected_before_install(checkout.args(), "Cargo.toml");
}

#[test]
fn missing_generated_output_cannot_retire_an_installed_skill() {
    let checkout = Checkout::new();
    let original = checkout.install_test_skill();
    fs::remove_file(checkout.skill(TEST_SKILL)).unwrap();
    checkout.assert_reinstall_preserves(&original);
}

#[test]
fn stale_generated_output_blocks_the_entire_install() {
    let checkout = Checkout::new();
    let stale = "---\nname: clean-code-tests\n---\nStale rules";
    fs::write(checkout.skill(TEST_SKILL), stale).unwrap();
    checkout.assert_rejected_before_install(checkout.args(), "clean-code-tests");
}

#[test]
fn missing_direct_source_skill_blocks_installation() {
    let checkout = Checkout::new();
    fs::remove_file(checkout.skill("simple/SKILL.md")).unwrap();
    checkout.assert_rejected_before_install(checkout.args(), "simple");
}

#[test]
fn malformed_frontmatter_on_a_direct_skill_blocks_installation() {
    let checkout = Checkout::new();
    let skill = checkout.skill("codebase-research/SKILL.md");
    fs::write(skill, "invalid").unwrap();
    checkout.assert_rejected_before_install(checkout.args(), "codebase-research");
}

#[test]
fn direct_source_skill_names_must_match_their_directories() {
    for name in ["codebase-research", "simple"] {
        assert_rejects_renamed_skill(name);
    }
}

fn assert_rejects_renamed_skill(name: &str) {
    let checkout = Checkout::new();
    let path = checkout.skill(&format!("{name}/SKILL.md"));
    rename_skill(&path, name);
    checkout.assert_rejected_before_install(checkout.args(), name);
}

fn rename_skill(path: &Path, name: &str) {
    let original = fs::read_to_string(path).unwrap();
    let renamed = original.replacen(&format!("name: {name}"), "name: different-skill", 1);
    fs::write(path, renamed).unwrap();
}

struct Checkout(tempfile::TempDir);

impl Checkout {
    fn new() -> Self {
        let checkout = Self(tempfile::tempdir().unwrap());
        copy_checkout(&checkout.source());
        checkout
    }

    fn source(&self) -> PathBuf {
        self.0.path().join("source checkout")
    }

    fn installed(&self) -> PathBuf {
        self.0.path().join("installed skills")
    }

    fn skill(&self, relative: &str) -> PathBuf {
        self.source().join("skills").join(relative)
    }

    fn write_manifest(&self, contents: &str) {
        fs::write(self.source().join("Cargo.toml"), contents).unwrap();
    }

    fn args(&self) -> InstallArgs {
        let mut args = InstallArgs::default();
        args.source.replace(self.source());
        args.skills_dirs.push(self.installed());
        args
    }

    fn forced(&self) -> InstallArgs {
        let mut args = self.args();
        args.force = true;
        args
    }

    fn install_test_skill(&self) -> Vec<u8> {
        run_install(self.args()).unwrap();
        fs::read(self.installed().join(TEST_SKILL)).unwrap()
    }

    fn assert_reinstall_preserves(&self, original: &[u8]) {
        let result = run_install(self.args());
        assert_failure(result, "clean-code-tests");
        self.assert_unchanged(original);
    }

    fn assert_unchanged(&self, original: &[u8]) {
        let actual = fs::read(self.installed().join(TEST_SKILL)).unwrap();
        assert_eq!(actual, original);
        assert!(self.installed().join(TEST_RECEIPT).is_file());
    }

    fn assert_rejected_before_install(&self, args: InstallArgs, cause: &str) {
        assert_failure(run_install(args), cause);
        assert!(!self.installed().exists(), "target created for {cause}");
    }
}

fn assert_failure(result: crate::Result<()>, cause: &str) {
    let error = result.unwrap_err().to_string();
    assert!(error.contains(cause), "expected {cause} in {error}");
}

pub(super) fn copy_checkout(destination: &Path) {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"));
    copy_tree(&source.join("skills"), &destination.join("skills"));
    let manifest = destination.join("Cargo.toml");
    fs::copy(source.join("Cargo.toml"), manifest).unwrap();
}

fn copy_tree(source: &Path, destination: &Path) {
    fs::create_dir_all(destination).unwrap();
    for item in fs::read_dir(source).unwrap() {
        copy_entry(item.unwrap(), destination);
    }
}

fn copy_entry(item: fs::DirEntry, destination: &Path) {
    let target = destination.join(item.file_name());
    let kind = item.file_type().unwrap();
    let path = item.path();
    copy_item(kind, &path, &target);
}

fn copy_item(kind: fs::FileType, source: &Path, target: &Path) {
    if kind.is_dir() {
        return copy_tree(source, target);
    }
    fs::copy(source, target).unwrap();
}
