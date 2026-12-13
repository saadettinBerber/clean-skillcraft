use super::{Fixture, RECEIPT, run};
use std::fs;

#[test]
fn a_successful_installer_that_keeps_the_old_binary_rolls_back_skills() {
    let (fixture, before) = Fixture::pending_with_snapshot();

    let output = fixture.attempt_update(&[], "UPDATE_SKIP_WRITE");

    fixture.assert_failed_command(output, ("install", "CLI kurulumu doğrulanamadı"));
    assert_eq!(fixture.pending_files(), before);
}

#[test]
fn one_root_can_receive_both_the_cli_and_managed_skills() {
    let fixture = Fixture::new();
    let root = fixture.path("installation");

    run(fixture.update_base().arg("--skills-dir").arg(&root));

    fixture.assert_built_cli_at(&fixture.installed_cli());
    assert_managed_skill(&fixture);
}

fn assert_managed_skill(fixture: &Fixture) {
    let skill = fixture.path("installation/simple");
    let original = fixture.source().join("skills/simple/SKILL.md");
    assert_eq!(
        fs::read(skill.join("SKILL.md")).unwrap(),
        fs::read(original).unwrap()
    );
    assert!(skill.join(RECEIPT).is_file());
}

#[cfg(unix)]
mod permissions {
    use super::super::{Fixture, assert_failure_at, binary};
    use std::{fs, os::unix::fs::PermissionsExt, path::Path};

    #[test]
    fn failed_execute_bit_repair_restores_original_mode_and_skills() {
        let (fixture, before) = Fixture::pending_with_snapshot();
        install_non_executable_copy(&fixture);

        let output = fixture.attempt_update(&[], "UPDATE_FAIL_AFTER_REPLACE");

        assert_failure_at(output, &fixture.commands(), ("install", "cargo başarısız"));
        assert_repair_reverted(&fixture);
        assert_eq!(fixture.pending_files(), before);
    }

    fn install_non_executable_copy(fixture: &Fixture) {
        let built = binary(&fixture.path("tools"), "built-cli");
        fs::copy(built, fixture.installed_cli()).unwrap();
        fs::set_permissions(fixture.installed_cli(), fs::Permissions::from_mode(0o644)).unwrap();
    }

    fn assert_repair_reverted(fixture: &Fixture) {
        let repaired = fixture.path("cli-at-failure");
        fixture.assert_built_cli_at(&repaired);
        assert_ne!(mode(&repaired) & 0o111, 0);
        fixture.assert_built_cli_at(&fixture.installed_cli());
        assert_eq!(mode(&fixture.installed_cli()), 0o644);
    }

    fn mode(path: &Path) -> u32 {
        fs::metadata(path).unwrap().permissions().mode() & 0o777
    }
}
