use super::{Fixture, binary, fs, run};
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
        assert_eq!(fs::read(installed).unwrap(), self.built_cli());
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
        assert_eq!(fs::read(self.installed_cli()).unwrap(), self.built_cli());
    }
}
