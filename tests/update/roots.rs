use super::{Fixture, binary, run};
#[cfg(unix)]
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

const EXPLICIT: &str = "installation";
const INSTALL_ROOT: &str = "cargo-install";
const CARGO_HOME: &str = "cargo-home";
const DEFAULT: &str = "home/.cargo";
const CANDIDATES: [&str; 5] = [
    EXPLICIT,
    INSTALL_ROOT,
    CARGO_HOME,
    DEFAULT,
    "alternate/.cargo",
];

#[test]
fn explicit_root_wins_over_both_cargo_environment_variables() {
    let fixture = Fixture::new();
    let mut update = fixture.update_command();

    run(fixture.cargo_overrides(&mut update));

    fixture.assert_only_cli_at(EXPLICIT);
}

#[test]
fn cargo_install_root_wins_over_cargo_home() {
    let fixture = Fixture::new();
    let mut update = fixture.update_without_root();

    run(fixture.cargo_overrides(&mut update));

    fixture.assert_only_cli_at(INSTALL_ROOT);
}

#[test]
fn cargo_home_supplies_the_installation_root_for_an_untracked_executable() {
    let fixture = Fixture::new();
    let mut update = fixture.update_without_root();

    run(update.env("CARGO_HOME", fixture.path(CARGO_HOME)));

    fixture.assert_only_cli_at(CARGO_HOME);
}

#[test]
fn default_cargo_installation_uses_the_platform_home() {
    let fixture = Fixture::new();

    run(&mut fixture.update_without_root());

    fixture.assert_only_cli_at(DEFAULT);
}

impl Fixture {
    fn update_without_root(&self) -> Command {
        let mut command = self.command("update");
        command.arg("--skills-dir").arg(self.skills());
        command
    }

    fn cargo_overrides<'a>(&self, update: &'a mut Command) -> &'a mut Command {
        update.env("CARGO_INSTALL_ROOT", self.path(INSTALL_ROOT));
        update.env("CARGO_HOME", self.path(CARGO_HOME))
    }

    fn assert_only_cli_at(&self, expected: &str) {
        let installed = binary(&self.path(expected).join("bin"), "clean-skillcraft");
        self.assert_built_cli_at(&installed);
        let unused = CANDIDATES.into_iter().filter(|path| *path != expected);
        unused.for_each(|path| assert!(!self.path(path).try_exists().unwrap(), "{path}"));
    }
}

#[cfg(unix)]
#[test]
fn a_second_update_repairs_missing_execute_permissions_on_an_identical_cli() {
    let fixture = Fixture::new();
    fixture.install_without_execute_permissions();

    fixture.update();

    fixture.assert_executable();
}

#[cfg(unix)]
impl Fixture {
    fn install_without_execute_permissions(&self) {
        self.update();
        let permissions = fs::Permissions::from_mode(0o644);
        fs::set_permissions(self.installed_cli(), permissions).unwrap();
    }

    fn assert_executable(&self) {
        let metadata = fs::metadata(self.installed_cli()).unwrap();
        assert_ne!(metadata.permissions().mode() & 0o100, 0);
        self.assert_built_cli_at(&self.installed_cli());
    }
}

#[test]
fn empty_codex_home_cannot_adopt_working_directory_skills() {
    assert_rejected_discovery("CODEX_HOME");
}

#[test]
fn empty_claude_config_dir_cannot_adopt_working_directory_skills() {
    assert_rejected_discovery("CLAUDE_CONFIG_DIR");
}

fn assert_rejected_discovery(key: &str) {
    let fixture = Fixture::working_directory_with_matching_entry();

    let output = fixture.discover_with_empty_home(key);

    fixture.assert_discovery_aborted(key, output);
    assert!(fixture.commands().is_empty());
}

impl Fixture {
    fn working_directory_with_matching_entry() -> Self {
        let fixture = Self::new();
        fixture.seed_working_skill();
        fixture
    }

    fn seed_working_skill(&self) {
        let relative = "skills/simple/SKILL.md";
        let content = std::fs::read(self.source().join(relative)).unwrap();
        super::write(self.path(relative), content);
    }

    fn discover_with_empty_home(&self, key: &str) -> std::process::Output {
        let mut update = self.update_base();
        update.current_dir(self.0.path()).arg("--pull");
        update.env(key, "").output().unwrap()
    }

    fn assert_discovery_aborted(&self, key: &str, output: std::process::Output) {
        assert_variable_error(key, output);
        assert!(!self.path("skills/simple").join(super::RECEIPT).exists());
        assert!(!self.path("skills/java-developer").exists());
        assert!(!self.path(EXPLICIT).exists());
    }
}

fn assert_variable_error(key: &str, output: std::process::Output) {
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "{key}: unexpected success");
    assert!(error.contains(key), "{key}: {error}");
}

#[test]
fn empty_selected_cargo_install_root_is_rejected() {
    assert_rejected_cargo_override("CARGO_INSTALL_ROOT");
}

#[test]
fn empty_selected_cargo_home_is_rejected() {
    assert_rejected_cargo_override("CARGO_HOME");
}

fn assert_rejected_cargo_override(key: &str) {
    let fixture = Fixture::new();
    let mut update = fixture.update_without_root();

    let output = update.env(key, "").output().unwrap();

    assert_variable_error(key, output);
}

#[test]
fn explicit_relative_dirs_bypass_unused_environment_overrides() {
    let fixture = Fixture::new();
    let mut update = fixture.with_relative_targets();

    run(update.env("CODEX_HOME", "").env("CARGO_INSTALL_ROOT", ""));

    fixture.assert_relative_targets();
}

impl Fixture {
    fn with_relative_targets(&self) -> Command {
        let mut update = self.command("update");
        update.current_dir(self.0.path());
        update.args(["--root", EXPLICIT, "--skills-dir", "relative-skills"]);
        update
    }

    fn assert_relative_targets(&self) {
        self.assert_only_cli_at(EXPLICIT);
        assert!(self.path("relative-skills/simple/SKILL.md").is_file());
    }
}

#[test]
fn configured_codex_home_updates_only_the_selected_codex_installation() {
    let fixture = Fixture::with_two_codex_installations();

    let mut update = fixture.update_base();
    run(update.env("CODEX_HOME", fixture.path("custom codex")));

    fixture.assert_only_custom_codex_updated();
}

impl Fixture {
    fn with_two_codex_installations() -> Self {
        let fixture = Self::new();
        fixture.copy_entry("custom codex/skills", "rust-developer");
        fixture.copy_entry("home/.codex/skills", "rust-developer");
        fixture
    }

    fn assert_custom_codex_managed(&self) {
        let selected = self.path("custom codex/skills/rust-developer");
        self.assert_java_skill("custom codex/skills");
        assert!(selected.join(super::RECEIPT).is_file());
    }

    fn assert_only_custom_codex_updated(&self) {
        let default = self.path("home/.codex/skills");
        self.assert_custom_codex_managed();
        self.assert_alternate_skill_untouched(&default.join("rust-developer"));
        assert!(!default.join("java-developer").exists());
    }
}
