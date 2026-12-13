use super::{Fixture, PendingFiles, add_skill, fs, write};

const RETIRED_LEAF: &str = "verified-notes-reviewer";
const STALE: &str = "new-review/SKILL.md is missing or stale";
const CHANGED: &str = "Derleme sırasında kaynak skill dosyaları değişti.";

#[test]
fn a_new_catalog_can_retire_a_previously_generated_skill() {
    let fixture = Fixture::installed();
    fixture.retire_generated_leaf();

    fixture.update();

    fixture.assert_retired_leaf();
}

#[test]
fn stale_new_generated_skill_rejected_by_built_cli_leaves_installation_untouched() {
    let (fixture, before) = Fixture::pending_with_snapshot();
    fixture.add_stale_leaf();

    fixture.assert_check_failed(("UPDATE_STALE_OUTPUT", STALE), before);

    assert!(!fixture.skills().join("new-review").exists());
}

#[test]
fn a_source_edit_during_build_aborts_before_installation() {
    let (fixture, before) = Fixture::pending_with_snapshot();

    fixture.assert_check_failed(("UPDATE_CHANGE_SOURCE", CHANGED), before);

    assert!(!fixture.skills().join("simple/notes.md").exists());
}

impl Fixture {
    fn retire_generated_leaf(&self) {
        let source = self.source().join("skills");
        let template = format!("templates/{RETIRED_LEAF}.template.md");
        fs::remove_file(source.join(template)).unwrap();
        fs::remove_dir_all(source.join(RETIRED_LEAF)).unwrap();
    }

    fn assert_retired_leaf(&self) {
        let source = self.source().canonicalize().unwrap();
        let check = format!("generate --check --source {}", source.display());
        assert!(self.commands().lines().any(|line| line == check));
        assert!(!self.skills().join(RETIRED_LEAF).exists());
    }

    fn add_stale_leaf(&self) {
        let source = self.source().join("skills");
        add_skill(&source, "new-review");
        let template = source.join("templates/new-review.template.md");
        write(template, "Updated template");
    }

    fn assert_check_failed(&self, (fault, reason): super::ExpectedFailure, before: PendingFiles) {
        let output = self.attempt_update(&[], fault);
        self.assert_failed_command(output, ("generate", reason));
        assert_eq!(self.pending_files(), before);
    }
}
