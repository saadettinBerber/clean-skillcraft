use super::{Fixture, assert_binary, binary, last_phase};
use std::process::Output;

#[test]
fn replacing_the_installation_during_build_preserves_both_clis_and_pending_skills() {
    let (fixture, before) = Fixture::pending_with_snapshot();

    let output = fixture.attempt_update(&[], "UPDATE_REPLACE_INSTALLATION");

    fixture.assert_replaced_installation_preserved(output);
    assert_eq!(fixture.pending_files(), before);
}

#[cfg(unix)]
#[test]
fn replacing_the_built_cli_during_generate_stops_before_install_and_preserves_pending_skills() {
    let (fixture, before) = Fixture::pending_with_snapshot();

    let output = fixture.attempt_update(&[], "UPDATE_REPLACE_BUILD");

    fixture.assert_changed_build_rejected(output);
    assert_eq!(fixture.pending_files(), before);
}

impl Fixture {
    fn assert_replaced_installation_preserved(&self, output: Output) {
        let previous = binary(&self.path("previous/bin"), "clean-skillcraft");
        self.assert_aborted_before_install(output, &["build", "generate"]);
        assert_binary(&previous, b"old cli binary");
        assert_binary(&self.installed_cli(), b"another installation");
    }

    #[cfg(unix)]
    fn assert_changed_build_rejected(&self, output: Output) {
        let built = binary(&self.path("tools"), "built-cli");
        self.assert_aborted_before_install(output, &["generate"]);
        assert_binary(&built, b"different build");
        assert_binary(&self.installed_cli(), b"old cli binary");
    }

    fn assert_aborted_before_install(&self, output: Output, allowed: &[&str]) {
        let log = self.commands();
        assert!(!output.status.success(), "unexpected success: {log}");
        assert!(allowed.contains(&last_phase(&log).unwrap()), "{log}");
        self.assert_no_install();
    }
}
