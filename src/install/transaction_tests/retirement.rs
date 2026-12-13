use super::{Installed, Plan, skill_text};
use crate::ownership::{Conflict, RECEIPT};
use std::{fs, path::Path};

#[test]
fn retirement_stops_when_a_retained_receipt_changes_owner() {
    let fixture = Installed::original();
    let beta = fixture.beta_with_local_edit();
    let receipt = beta.join(RECEIPT);
    let pending = fixture.update();

    let foreign = change_owner(&receipt);
    assert_changed(pending, &receipt);

    assert_eq!(fs::read(&receipt).unwrap(), foreign);
    assert_eq!(fs::read(beta.join("guide.md")).unwrap(), b"local");
    assert_original_entry(&beta);
}

impl Installed {
    fn beta_with_local_edit(&self) -> std::path::PathBuf {
        fs::write(self.skill("beta/guide.md"), b"package").unwrap();
        self.plan(&self.roots()).apply().unwrap();
        let beta = self.roots()[0].join("beta").canonicalize().unwrap();
        fs::write(beta.join("guide.md"), b"local").unwrap();
        beta
    }
}

fn change_owner(receipt: &Path) -> Vec<u8> {
    let bytes = fs::read(receipt).unwrap();
    let mut data: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    data["source"] = "different/package".into();
    let foreign = serde_json::to_vec(&data).unwrap();
    fs::write(receipt, &foreign).unwrap();
    foreign
}

#[cfg(unix)]
#[test]
fn retirement_keeps_a_skill_link_when_an_intermediate_link_changes() {
    use std::os::unix::fs::symlink;

    let fixture = Installed::original();
    let [first, second] = fixture.roots();
    let link = first.canonicalize().unwrap().join("beta");
    let redirect = fixture.0.path().join("redirect");
    fs::remove_dir_all(&link).unwrap();
    symlink(second.join("beta"), &redirect).unwrap();
    symlink(&redirect, &link).unwrap();
    fs::remove_dir_all(fixture.skill("beta")).unwrap();
    let pending = fixture.plan(&[first]);

    fs::remove_file(&redirect).unwrap();
    symlink(second.join("alpha"), &redirect).unwrap();
    assert_changed(pending, &link);

    assert_eq!(fs::read_link(link).unwrap(), redirect);
    assert_original_entry(&second.join("beta"));
}

fn assert_changed(pending: Plan, path: &Path) {
    let error = pending.apply().map(drop).unwrap_err();
    let expected = Conflict::Changed(path.to_owned());
    assert_eq!(error.downcast_ref::<Conflict>(), Some(&expected), "{error}");
}

fn assert_original_entry(beta: &Path) {
    let entry = fs::read_to_string(beta.join("SKILL.md")).unwrap();
    assert_eq!(entry, skill_text("beta", "original"));
}
