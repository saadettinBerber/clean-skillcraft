use super::{Installed, Plan, skill_text};
use crate::{Result, ownership::Conflict};
use std::{fs, path::Path};

#[test]
fn rollback_preserves_a_replacement_directory_with_matching_files() {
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
fn rollback_preserves_a_replacement_directory_of_an_updated_skill() {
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
    fs::rename(path, path.with_file_name("moved"))?;
    fs::create_dir(path)?;
    seed(path)?;
    Err("CLI install failed".into())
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

#[test]
fn rollback_reports_a_readable_backup_when_an_updated_skill_moves() {
    let fixture = Installed::original();
    let alpha = fixture.roots()[0].join("alpha");

    let error = abort_after_swap(fixture.update(), &alpha, seed_alpha);

    assert_original_backed_up(&alpha, &error);
}

fn assert_original_backed_up(alpha: &Path, error: &str) {
    assert_alpha_intact(alpha, error);
    let original = skill_text("alpha", "original");
    let mut backups = error.split("yedek: ").skip(1).map(read_backup);
    assert!(backups.any(|data| data == original), "{error}");
}

fn read_backup(report: &str) -> String {
    let path = report.split("; geri alma hatası: ").next().unwrap();
    fs::read_to_string(path).unwrap_or_else(|error| panic!("{path}: {error}"))
}

#[test]
fn rollback_leaves_a_replacement_of_a_retired_skill_empty() {
    let fixture = Installed::original();
    let beta = fixture.roots()[0].join("beta");

    let error = abort_after_replacement(fixture.update(), &beta);

    assert_retired_backup(&beta, &error);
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
    assert_beta_backup(error);
}

fn assert_beta_backup(error: &str) {
    let original = skill_text("beta", "original");
    let mut backups = error.split("yedek: ").skip(1).map(read_backup);
    assert!(backups.any(|data| data == original), "{error}");
}
