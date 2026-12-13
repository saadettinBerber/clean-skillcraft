use super::{Fixture, assert_binary, binary, last_phase};
use std::{path::Path, process::Output};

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
        self.assert_conflict_at(output, &self.path("installation"));
        assert_binary(&previous, b"old cli binary");
        assert_binary(&self.installed_cli(), b"another installation");
    }

    #[cfg(unix)]
    fn assert_changed_build_rejected(&self, output: Output) {
        let built = binary(&self.path("tools"), "built-cli");
        self.assert_conflict_at(output, &built);
        assert_binary(&built, b"different build");
        assert_binary(&self.installed_cli(), b"old cli binary");
    }

    fn assert_conflict_at(&self, output: Output, path: &Path) {
        let log = self.commands();
        assert_eq!(last_phase(&log), Some("generate"), "{log}");
        self.assert_no_install();
        assert_changed_path(&output, path);
    }
}

fn assert_changed_path(output: &Output, path: &Path) {
    let error = String::from_utf8_lossy(&output.stderr);
    let expected = changed_message(path);
    assert!(!output.status.success(), "unexpected success for {path:?}");
    assert!(error.contains(&expected), "{error}");
}

fn changed_message(path: &Path) -> String {
    let path = path.canonicalize().unwrap();
    format!("{}: dosya güncelleme sırasında değişti", path.display())
}
