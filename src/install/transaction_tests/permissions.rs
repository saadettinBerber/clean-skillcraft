use super::{Installed, Plan, skill_text};
use crate::{Result, ownership::Conflict};
use std::{fs, os::unix::fs::PermissionsExt, path::Path};

#[test]
fn concurrent_permission_change_on_updated_entry_preserves_the_edit_and_backup() {
    let fixture = Installed::original();
    let entry = existing_entry(&fixture);

    let error = fail_after_chmod(fixture.update(), &entry);

    assert_updated_entry(&entry, &error);
}

fn existing_entry(fixture: &Installed) -> std::path::PathBuf {
    let entry = fixture.roots()[0].join("alpha/SKILL.md");
    set_mode(&entry, 0o644).unwrap();
    entry
}

fn assert_updated_entry(entry: &Path, error: &str) {
    assert_edit(entry, "alpha", error);
    let (_, backup) = error.split_once("yedek: ").expect(error);
    let original = fs::read_to_string(backup).expect(error);
    assert_eq!(original, skill_text("alpha", "original"));
}

#[test]
fn concurrent_permission_change_preserves_a_new_entry() {
    let fixture = Installed::original();
    let entry = fixture.roots()[0].join("gamma/SKILL.md");

    let error = fail_after_chmod(plan_with_new_entry(&fixture), &entry);

    assert_edit(&entry, "gamma", &error);
}

fn plan_with_new_entry(fixture: &Installed) -> Plan {
    fixture.write_skill("gamma", "new");
    set_mode(&fixture.skill("gamma/SKILL.md"), 0o644).unwrap();
    fixture.update()
}

fn fail_after_chmod(plan: Plan, entry: &Path) -> String {
    let abort = || change_mode_and_abort(entry);
    plan.commit(abort).unwrap_err().to_string()
}

fn change_mode_and_abort(entry: &Path) -> Result<()> {
    assert_eq!(mode(entry), 0o644);
    set_mode(entry, 0o600)?;
    Err("aborted".into())
}

fn mode(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

fn set_mode(entry: &Path, mode: u32) -> Result<()> {
    Ok(fs::set_permissions(
        entry,
        fs::Permissions::from_mode(mode),
    )?)
}

fn assert_edit(entry: &Path, skill: &str, error: &str) {
    assert_eq!(mode(entry), 0o600);
    let current = fs::read_to_string(entry).unwrap();
    assert_eq!(current, skill_text(skill, "new"));
    assert_conflict(entry, error);
}

fn assert_conflict(entry: &Path, error: &str) {
    let conflict = Conflict::Changed(entry.canonicalize().unwrap()).to_string();
    assert!(error.contains("aborted"), "{error}");
    assert!(error.contains(&conflict), "{error}");
}
