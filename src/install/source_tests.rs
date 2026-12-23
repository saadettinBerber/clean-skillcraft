use super::{InstallArgs, run_install};
use crate::checkout::copy_checkout;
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

fn assert_failure(result: crate::Result<super::Applied>, cause: &str) {
    let error = result.map(drop).unwrap_err().to_string();
    assert!(error.contains(cause), "expected {cause} in {error}");
}

const JAVA: &str = "java-next-step";
const RUST: &str = "rust-next-step";
const CONFIG: &str = "agents/openai.yaml";

#[test]
fn both_next_step_skills_install_their_agent_configs() {
    let checkout = Checkout::new();

    run_install(checkout.args()).unwrap();

    checkout.assert_config_installed(JAVA);
    checkout.assert_config_installed(RUST);
}

#[test]
fn missing_java_config_blocks_forced_reinstall_without_retiring_local_files() {
    Checkout::new().assert_missing_config_protects_installation(JAVA);
}

#[test]
fn missing_rust_config_blocks_forced_reinstall_without_retiring_local_files() {
    Checkout::new().assert_missing_config_protects_installation(RUST);
}

#[test]
fn directory_in_place_of_an_agent_config_is_not_a_valid_source() {
    let checkout = Checkout::new();
    let path = checkout.config(RUST);

    replace_with_directory(&path);
    checkout.assert_invalid_config(RUST);
}

#[test]
fn whitespace_only_agent_config_is_not_a_valid_source() {
    let checkout = Checkout::new();

    fs::write(checkout.config(JAVA), b"  \r\n\t").unwrap();

    checkout.assert_invalid_config(JAVA);
}

#[cfg(unix)]
#[test]
fn a_symlink_cannot_stand_in_for_an_agent_config() {
    let checkout = Checkout::new();
    fs::remove_file(checkout.config(RUST)).unwrap();
    std::os::unix::fs::symlink(checkout.config(JAVA), checkout.config(RUST)).unwrap();
    checkout.assert_invalid_config(RUST);
}

fn replace_with_directory(path: &Path) {
    fs::remove_file(path).unwrap();
    fs::create_dir(path).unwrap();
}

impl Checkout {
    fn config(&self, skill: &str) -> PathBuf {
        self.skill(skill).join(CONFIG)
    }

    fn assert_config_installed(&self, skill: &str) {
        let config = self.installed().join(skill).join(CONFIG);
        let expected = fs::read(self.config(skill)).unwrap();
        assert_eq!(fs::read(config).unwrap(), expected, "{skill}");
    }

    fn assert_missing_config_protects_installation(&self, skill: &str) {
        run_install(self.args()).unwrap();
        let before = self.installed_config_and_receipt(skill);
        self.remove_config_and_try_force(skill);
        assert_eq!(self.installed_config_and_receipt(skill), before, "{skill}");
    }

    fn installed_config_and_receipt(&self, skill: &str) -> [Vec<u8>; 2] {
        let root = self.installed().join(skill);
        [CONFIG, crate::ownership::RECEIPT].map(|name| fs::read(root.join(name)).unwrap())
    }

    fn remove_config_and_try_force(&self, skill: &str) {
        fs::remove_file(self.config(skill)).unwrap();
        let expected = Self::config_path_in_error(skill);
        assert_failure(run_install(self.forced()), &expected);
    }

    fn assert_invalid_config(&self, skill: &str) {
        let expected = Self::config_path_in_error(skill);
        self.assert_rejected_before_install(self.args(), &expected);
    }

    fn config_path_in_error(skill: &str) -> String {
        Path::new(skill).join(CONFIG).display().to_string()
    }
}

#[test]
fn generated_skill_with_cr_only_line_endings_passes_check_and_install() {
    let (checkout, expected) = checkout_with_cr_only_skill();

    crate::generate::check_all(&checkout.source()).unwrap();
    let installed = checkout.install_test_skill();
    assert_eq!(installed, expected);
}

fn checkout_with_cr_only_skill() -> (Checkout, Vec<u8>) {
    let checkout = Checkout::new();
    let expected = convert_to_cr_only(&checkout.skill(TEST_SKILL));
    (checkout, expected)
}

fn convert_to_cr_only(path: &Path) -> Vec<u8> {
    let original = fs::read_to_string(path).unwrap();
    let converted = original.replace("\r\n", "\n").replace('\n', "\r");
    fs::write(path, &converted).unwrap();
    converted.into_bytes()
}

const SAMPLE_AGENT_CONFIG: &str = "policy:\n  allow_implicit_invocation: false\n";
const SIMPLE: &str = "simple";
const BODY_MENTION_SKILL: &str = "body-mention-sample";

#[test]
fn human_only_skill_without_agent_config_blocks_installation() {
    let checkout = Checkout::new();
    checkout.mark_human_only(SIMPLE);

    checkout.assert_invalid_config(SIMPLE);
}

#[test]
fn human_only_skill_with_whitespace_agent_config_blocks_installation() {
    let checkout = Checkout::new();
    checkout.mark_human_only(SIMPLE);
    checkout.write_config(SIMPLE, "  \r\n\t");

    checkout.assert_invalid_config(SIMPLE);
}

#[test]
fn human_only_skill_installs_with_its_agent_config() {
    let checkout = Checkout::new();
    checkout.mark_human_only(SIMPLE);
    checkout.write_config(SIMPLE, SAMPLE_AGENT_CONFIG);

    run_install(checkout.args()).unwrap();

    checkout.assert_config_installed(SIMPLE);
}

#[test]
fn body_mention_of_disable_model_invocation_does_not_require_agent_config() {
    let checkout = Checkout::new();
    checkout.add_body_mention_skill();

    run_install(checkout.args()).unwrap();

    let installed = checkout.installed().join(BODY_MENTION_SKILL);
    assert!(installed.join("SKILL.md").is_file());
    assert!(!installed.join(CONFIG).exists());
}

impl Checkout {
    fn mark_human_only(&self, skill: &str) {
        let path = self.skill(skill).join("SKILL.md");
        let original = fs::read_to_string(&path).unwrap();
        let needle = format!("name: {skill}\n");
        assert!(original.contains(&needle), "missing {needle:?} in {skill}");
        let replacement = format!("{needle}disable-model-invocation: true\n");
        fs::write(path, original.replacen(&needle, &replacement, 1)).unwrap();
    }

    fn write_config(&self, skill: &str, contents: &str) {
        let path = self.config(skill);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }

    fn add_body_mention_skill(&self) {
        let directory = self.skill(BODY_MENTION_SKILL);
        fs::create_dir(&directory).unwrap();
        let contents = format!(
            "---\nname: {BODY_MENTION_SKILL}\ndescription: Body text mentions the flag.\n---\n\n\
             Example frontmatter:\n\n```yaml\ndisable-model-invocation: true\n```\n"
        );
        fs::write(directory.join("SKILL.md"), contents).unwrap();
    }
}

mod entries;
