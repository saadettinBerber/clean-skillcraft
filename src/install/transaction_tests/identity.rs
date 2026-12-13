use super::{Installed, Plan, skill_text};
use crate::{Result, ownership::Conflict};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[test]
fn rollback_preserves_a_replacement_directory_with_a_matching_entry() {
    let fixture = Installed::original();
    let gamma = fixture.roots()[0].join("gamma");

    let error = abort_after_swap(with_support(&fixture), &gamma, seed_gamma);

    assert_gamma_intact(&gamma, &error);
}

#[test]
fn rollback_preserves_a_swapped_subdirectory_of_a_new_skill() {
    let fixture = Installed::original();
    let support = fixture.roots()[0].join("gamma/support");

    let error = abort_after_swap(with_support(&fixture), &support, seed_guide);

    assert_guide_intact(&support, &error);
}

#[test]
fn rollback_preserves_the_replacement_and_reports_the_original_skill_backup() {
    let fixture = Installed::original();
    let alpha = fixture.roots()[0].join("alpha");

    let error = abort_after_swap(fixture.update(), &alpha, seed_alpha);

    assert_alpha_intact(&alpha, &error);
}

#[test]
fn rollback_leaves_a_replacement_of_a_newly_created_root() {
    let fixture = Installed::original();
    let root = fixture.0.path().join("additional");

    let error = swap_new_root(&fixture, &root);

    assert_replacement_root(&root, &error);
}

#[test]
fn rollback_leaves_a_replacement_of_a_retired_skill_empty() {
    let fixture = Installed::original();
    let beta = fixture.roots()[0].join("beta");

    let error = abort_after_replacement(fixture.update(), &beta);

    assert_retired_backup(&beta, &error);
}

fn with_support(fixture: &Installed) -> Plan {
    fs::create_dir_all(fixture.skill("gamma/support")).unwrap();
    seed_guide(&fixture.skill("gamma/support")).unwrap();
    fixture.update()
}

fn swap_new_root(fixture: &Installed, root: &Path) -> String {
    let plan = fixture.plan(&[root.to_owned()]);
    abort_after_swap(plan, root, |_| Ok(()))
}

type Seed = fn(&Path) -> Result<()>;

fn abort_after_swap(plan: Plan, path: &Path, seed: Seed) -> String {
    let failure = plan.commit(|| swap_directory(path, seed)).unwrap_err();
    failure.to_string()
}

fn swap_directory(path: &Path, seed: Seed) -> Result<()> {
    replace_directory(path, seed)?;
    Err("CLI install failed".into())
}

fn replace_directory(path: &Path, seed: Seed) -> Result<()> {
    fs::rename(path, path.with_file_name("moved"))?;
    fs::create_dir(path)?;
    seed(path)
}

fn seed_gamma(gamma: &Path) -> Result<()> {
    fs::write(gamma.join("SKILL.md"), skill_text("gamma", "new"))?;
    fs::create_dir(gamma.join("support"))?;
    Ok(())
}

fn seed_alpha(alpha: &Path) -> Result<()> {
    fs::write(alpha.join("SKILL.md"), skill_text("alpha", "new"))?;
    Ok(())
}

fn seed_guide(support: &Path) -> Result<()> {
    fs::write(support.join("guide.md"), b"guide")?;
    Ok(())
}

fn assert_gamma_intact(path: &Path, error: &str) {
    assert!(path.join("support").is_dir(), "{error}");
    let entry = fs::read_to_string(path.join("SKILL.md")).unwrap();
    assert_eq!(entry, skill_text("gamma", "new"));
    assert_conflict(path, error);
}

fn assert_alpha_intact(path: &Path, error: &str) {
    let entry = fs::read_to_string(path.join("SKILL.md")).unwrap();
    assert_eq!(entry, skill_text("alpha", "new"));
    assert_conflict(path, error);
    assert_original_backup("alpha", error);
}

fn assert_guide_intact(path: &Path, error: &str) {
    assert_eq!(fs::read(path.join("guide.md")).unwrap(), b"guide");
    assert_conflict(path, error);
}

fn assert_replacement_root(path: &Path, error: &str) {
    assert!(path.is_dir(), "{error}");
    assert_conflict(path, error);
}

fn assert_conflict(path: &Path, error: &str) {
    let expected = Conflict::Changed(path.canonicalize().unwrap()).to_string();
    assert!(error.contains("CLI install failed"), "{error}");
    assert!(error.contains(&expected), "{error}");
}

fn read_backup(report: &str) -> String {
    let path = report.split("; geri alma hatası: ").next().unwrap();
    fs::read_to_string(path).unwrap_or_else(|error| panic!("{path}: {error}"))
}

fn abort_after_replacement(plan: Plan, path: &Path) -> String {
    let failure = plan.commit(|| replace_retired_skill(path)).unwrap_err();
    failure.to_string()
}

fn replace_retired_skill(path: &Path) -> Result<()> {
    assert!(!path.exists());
    fs::create_dir(path)?;
    Err("CLI install failed".into())
}

fn assert_retired_backup(path: &Path, error: &str) {
    assert_eq!(fs::read_dir(path).unwrap().count(), 0, "{error}");
    assert_conflict(path, error);
    assert_original_backup("beta", error);
}

fn assert_original_backup(skill: &str, error: &str) {
    let original = skill_text(skill, "original");
    let mut backups = error.split("yedek: ").skip(1).map(read_backup);
    assert!(backups.any(|data| data == original), "{error}");
}

#[test]
fn a_moved_installation_root_does_not_report_stale_backup_paths() {
    let fixture = Installed::original();
    let root = fixture.roots()[0].clone();

    let error = abort_after_swap(fixture.update(), &root, |_| Ok(()));

    assert_unavailable(&root, &error);
}

fn assert_unavailable(root: &Path, error: &str) {
    assert!(error.contains("CLI install failed"), "{error}");
    assert!(error.contains("yedek doğrulanamadı"), "{error}");
    assert!(!error.contains("yedek: "), "{error}");
    assert_eq!(fs::read_dir(root).unwrap().count(), 0);
}

#[test]
fn rollback_refuses_a_matching_copy_in_a_replaced_backup_directory() {
    let fixture = Installed::original();
    let root = fixture.roots()[0].clone();

    let (backup, error) = abort_with_swapped_backup(fixture.update(), &root);

    assert_foreign_backup_untouched(&root, &backup, &error);
}

fn abort_with_swapped_backup(plan: Plan, root: &Path) -> (PathBuf, String) {
    let mut backup = PathBuf::new();
    let abort = || replace_backup(root, &mut backup).and(Err("CLI install failed".into()));
    let error = plan.commit(abort).unwrap_err().to_string();
    (backup, error)
}

fn replace_backup(root: &Path, backup: &mut PathBuf) -> Result<()> {
    *backup = backup_for(root, "alpha");
    replace_backup_directory(backup)
}

fn backup_for(root: &Path, skill: &str) -> PathBuf {
    let original = skill_text(skill, "original");
    let mut files = backup_files(root);
    let matches = |p: &PathBuf| fs::read_to_string(p).ok().as_ref() == Some(&original);
    files.find(matches).unwrap()
}

pub(super) fn backup_files(root: &Path) -> impl Iterator<Item = PathBuf> {
    let entries = fs::read_dir(root).unwrap();
    let directories = entries.map(|e| e.unwrap().path()).filter(|p| p.is_dir());
    let files = directories.flat_map(|dir| fs::read_dir(dir).unwrap());
    files.map(|entry| entry.unwrap().path())
}

fn replace_backup_directory(saved: &Path) -> Result<()> {
    let directory = saved.parent().unwrap();
    let original = fs::read(saved)?;
    replace_directory(directory, |_| Ok(()))?;
    Ok(fs::write(saved, original)?)
}

fn assert_foreign_backup_untouched(root: &Path, backup: &Path, error: &str) {
    let alpha = fs::read_to_string(root.join("alpha/SKILL.md")).unwrap();
    assert_eq!(alpha, skill_text("alpha", "new"));
    assert!(error.contains("yedek doğrulanamadı"), "{error}");
    assert_matching_backup(backup);
}

fn assert_matching_backup(backup: &Path) {
    let original = fs::read_to_string(backup).unwrap();
    assert_eq!(original, skill_text("alpha", "original"), "{backup:?}");
}

#[test]
fn successful_commit_does_not_clean_up_a_foreign_backup_directory() {
    let fixture = Installed::original();
    let root = fixture.roots()[0].clone();

    let backup = commit_after_backup_swap(fixture.update(), &root);

    assert_matching_backup(&backup);
}

fn commit_after_backup_swap(plan: Plan, root: &Path) -> PathBuf {
    let mut backup = PathBuf::new();
    let replace = || replace_backup(root, &mut backup);
    plan.commit(replace).unwrap();
    backup
}

#[test]
fn a_directory_cannot_replace_the_backup_of_a_retired_entry() {
    let fixture = Installed::original();
    let root = fixture.roots()[0].clone();

    let error = abort_with_invalid_original(fixture.update(), &root);

    assert_rejected_original(&root, &error);
}

fn abort_with_invalid_original(plan: Plan, root: &Path) -> String {
    let swap = || replace_original(&backup_for(root, "beta"));
    plan.commit(swap).unwrap_err().to_string()
}

fn replace_original(saved: &Path) -> Result<()> {
    fs::remove_file(saved)?;
    fs::create_dir(saved)?;
    Err("CLI install failed".into())
}

fn assert_rejected_original(root: &Path, error: &str) {
    assert!(!root.join("beta/SKILL.md").try_exists().unwrap());
    assert!(error.contains("yedek doğrulanamadı"), "{error}");
    assert!(!error.contains("yedek: "), "{error}");
}

#[test]
fn a_changed_backup_is_neither_restored_nor_reported_as_recoverable() {
    let fixture = Installed::original();
    let root = fixture.roots()[0].clone();

    let (saved, result) = edit_saved_entry(fixture.update(), &root, fail_install);

    assert_changed_backup(&root, &saved, result.unwrap_err().to_string());
}

fn fail_install() -> Result<()> {
    Err("CLI install failed".into())
}

fn assert_changed_backup(root: &Path, saved: &Path, error: String) {
    assert_rejected_original(root, &error);
    assert!(error.contains("CLI install failed"), "{error}");
    assert_eq!(fs::read(saved).unwrap(), b"changed");
}

#[test]
fn successful_install_preserves_a_changed_backup_file() {
    let fixture = Installed::original();
    let root = fixture.roots()[0].clone();

    let (saved, result) = edit_saved_entry(fixture.update(), &root, || Ok(()));

    assert_saved_edit(saved, result);
}

fn assert_saved_edit(saved: PathBuf, result: Result<()>) {
    result.unwrap();
    assert_eq!(fs::read(&saved).unwrap(), b"changed", "{saved:?}");
}

fn edit_saved_entry(plan: Plan, root: &Path, finish: fn() -> Result<()>) -> (PathBuf, Result<()>) {
    let mut saved = PathBuf::new();
    let edit = || edit_original(root, &mut saved).and_then(|()| finish());
    let result = plan.commit(edit);
    (saved, result)
}

fn edit_original(root: &Path, saved: &mut PathBuf) -> Result<()> {
    *saved = backup_for(root, "beta");
    fs::write(saved, b"changed")?;
    Ok(())
}
