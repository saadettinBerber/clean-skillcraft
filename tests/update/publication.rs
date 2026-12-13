use super::{Fixture, PendingFiles, RECEIPT, run};
use std::fs;

#[test]
fn a_successful_installer_that_keeps_the_old_binary_rolls_back_skills() {
    let (fixture, before) = Fixture::pending_with_snapshot();

    let output = fixture.attempt_update(&[], "UPDATE_SKIP_WRITE");

    fixture.assert_failed_command(output, ("install", "CLI kurulumu doğrulanamadı"));
    fixture.assert_skills_rolled_back(before);
}

impl Fixture {
    fn assert_skills_rolled_back(&self, before: PendingFiles) {
        let during = fs::read(self.path("skill-at-install")).unwrap();
        let expected = self.source().join("skills/rust-developer/SKILL.md");
        assert_eq!(during, fs::read(expected).unwrap());
        assert_eq!(self.pending_files(), before);
    }
}

#[test]
fn one_root_can_receive_both_the_cli_and_managed_skills() {
    let fixture = Fixture::new();

    update_shared_root(&fixture);

    fixture.assert_built_cli_at(&fixture.installed_cli());
    assert_managed_skill(&fixture);
}

fn update_shared_root(fixture: &Fixture) {
    let root = fixture.path("installation");
    run(fixture.update_base().arg("--skills-dir").arg(root));
}

fn assert_managed_skill(fixture: &Fixture) {
    let skill = fixture.path("installation/simple");
    let original = fs::read(fixture.source().join("skills/simple/SKILL.md")).unwrap();
    assert_eq!(fs::read(skill.join("SKILL.md")).unwrap(), original);
    assert!(skill.join(RECEIPT).is_file());
}

#[cfg(unix)]
mod permissions {
    use super::super::{Fixture, assert_failure_at, binary};
    use std::{fs, os::unix::fs::PermissionsExt, path::Path};

    #[test]
    fn failed_execute_bit_repair_restores_original_mode_and_skills() {
        let (fixture, before) = pending_repair();

        let output = fixture.attempt_update(&[], "UPDATE_FAIL_AFTER_REPLACE");

        assert_repair_reverted(&fixture, output);
        fixture.assert_skills_rolled_back(before);
    }

    fn pending_repair() -> (Fixture, super::super::PendingFiles) {
        let pending = Fixture::pending_with_snapshot();
        install_non_executable_copy(&pending.0);
        pending
    }

    fn install_non_executable_copy(fixture: &Fixture) {
        let built = binary(&fixture.path("tools"), "built-cli");
        fs::copy(built, fixture.installed_cli()).unwrap();
        fs::set_permissions(fixture.installed_cli(), fs::Permissions::from_mode(0o644)).unwrap();
    }

    fn assert_repair_reverted(fixture: &Fixture, output: std::process::Output) {
        assert_failure_at(output, &fixture.commands(), ("install", "cargo başarısız"));
        assert_executable_at_failure(fixture);
        fixture.assert_built_cli_at(&fixture.installed_cli());
        assert_eq!(mode(&fixture.installed_cli()), 0o644);
    }

    fn assert_executable_at_failure(fixture: &Fixture) {
        let repaired = fixture.path("cli-at-failure");
        fixture.assert_built_cli_at(&repaired);
        assert_ne!(mode(&repaired) & 0o111, 0);
    }

    fn mode(path: &Path) -> u32 {
        fs::metadata(path).unwrap().permissions().mode() & 0o777
    }
}
