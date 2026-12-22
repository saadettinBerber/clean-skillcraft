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
    let (fixture, before) = Fixture::with_stale_leaf();

    let output = fixture.attempt_update(&[], "UPDATE_STALE_OUTPUT");

    fixture.assert_failed_command(output, ("generate", STALE));
    fixture.assert_not_published(before, "new-review");
}

#[test]
fn a_source_edit_during_build_aborts_before_installation() {
    let (fixture, before) = Fixture::pending_with_snapshot();

    let output = fixture.attempt_update(&[], "UPDATE_CHANGE_SOURCE");

    fixture.assert_failed_command(output, ("generate", CHANGED));
    fixture.assert_not_published(before, "simple/notes.md");
}

impl Fixture {
    fn retire_generated_leaf(&self) {
        let template = self.source().join(format!(
            "skill-sources/templates/{RETIRED_LEAF}.template.md"
        ));
        fs::remove_file(template).unwrap();
        fs::remove_dir_all(self.source().join("skills").join(RETIRED_LEAF)).unwrap();
    }

    fn assert_retired_leaf(&self) {
        let source = self.source().canonicalize().unwrap();
        let check = format!("generate --check --source {}", source.display());
        assert!(self.commands().lines().any(|line| line == check));
        assert!(!self.skills().join(RETIRED_LEAF).exists());
    }

    fn with_stale_leaf() -> (Self, PendingFiles) {
        let (fixture, before) = Self::pending_with_snapshot();
        fixture.add_stale_leaf();
        (fixture, before)
    }

    fn add_stale_leaf(&self) {
        add_skill(&self.source().join("skills"), "new-review");
        let template = self
            .source()
            .join("skill-sources/templates/new-review.template.md");
        write(template, "Updated template");
    }

    fn assert_not_published(&self, before: PendingFiles, relative: &str) {
        assert_eq!(self.pending_files(), before);
        assert!(!self.skills().join(relative).exists());
    }
}
