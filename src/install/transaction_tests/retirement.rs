use super::{Installed, Plan, skill_text};
use crate::ownership::{Conflict, RECEIPT};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[test]
fn retirement_stops_when_a_retained_receipt_changes_owner() {
    let fixture = Installed::original();
    let (beta, pending) = fixture.retire_edited_skill();

    let foreign = change_owner(&beta.join(RECEIPT));

    assert_preserved(&beta, pending, &foreign);
}

impl Installed {
    fn retire_edited_skill(&self) -> (PathBuf, Plan) {
        fs::write(self.skill("beta/guide.md"), b"package").unwrap();
        self.plan(&self.roots()).apply().unwrap();
        let beta = self.edit_guide();
        (beta, self.update())
    }

    fn edit_guide(&self) -> PathBuf {
        let beta = self.roots()[0].join("beta").canonicalize().unwrap();
        fs::write(beta.join("guide.md"), b"local").unwrap();
        beta
    }
}

fn change_owner(receipt: &Path) -> Vec<u8> {
    let foreign = foreign_receipt(&fs::read(receipt).unwrap());
    fs::write(receipt, &foreign).unwrap();
    foreign
}

fn foreign_receipt(bytes: &[u8]) -> Vec<u8> {
    let mut data: serde_json::Value = serde_json::from_slice(bytes).unwrap();
    data["source"] = "different/package".into();
    serde_json::to_vec(&data).unwrap()
}

fn assert_preserved(beta: &Path, pending: Plan, foreign: &[u8]) {
    assert_changed(pending, &beta.join(RECEIPT));
    assert_eq!(fs::read(beta.join(RECEIPT)).unwrap(), foreign);
    assert_eq!(fs::read(beta.join("guide.md")).unwrap(), b"local");
    assert_original_entry(beta);
}

#[cfg(unix)]
mod links {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn retirement_keeps_a_skill_link_when_an_intermediate_link_changes() {
        let fixture = Installed::original();
        let (link, pending) = fixture.retire_link();

        fixture.redirect_to_alpha();

        fixture.assert_link_preserved(&link, pending);
    }

    #[test]
    fn retirement_preserves_a_skill_link_whose_target_gained_a_trailing_slash() {
        let fixture = Installed::original();
        let (link, pending) = fixture.retire_link();
        let target = append_slash(&link);
        assert_target_preserved(pending, &link, &target);
    }

    fn append_slash(link: &Path) -> std::ffi::OsString {
        let mut target = fs::read_link(link).unwrap().into_os_string();
        target.push("/");
        replace_link(link, &target);
        target
    }

    fn replace_link(link: &Path, target: &std::ffi::OsStr) {
        fs::remove_file(link).unwrap();
        symlink(target, link).unwrap();
    }

    fn assert_target_preserved(pending: Plan, link: &Path, target: &std::ffi::OsStr) {
        assert_changed(pending, link);
        assert_eq!(fs::read_link(link).unwrap().as_os_str(), target);
        assert_original_entry(link);
    }

    #[test]
    fn rollback_refuses_a_changed_link_target_in_a_backup() {
        let fixture = Installed::original();
        let (link, pending) = fixture.retire_link();

        let result = pending.commit(|| replace_saved_link(&fixture));

        assert_link_not_restored(&link, result.unwrap_err().to_string());
    }

    fn replace_saved_link(fixture: &Installed) -> crate::Result<()> {
        let link = saved_link(fixture);
        fs::remove_file(&link)?;
        symlink("other", &link)?;
        Err("CLI install failed".into())
    }

    fn saved_link(fixture: &Installed) -> PathBuf {
        let [root, _] = fixture.roots();
        let mut paths = super::super::identity::backup_files(&root);
        paths.find(|path| path.is_symlink()).unwrap()
    }

    fn assert_link_not_restored(link: &Path, error: String) {
        assert!(!link.is_symlink());
        assert!(error.contains("yedek doğrulanamadı"), "{error}");
        assert!(!error.contains("yedek: "), "{error}");
    }

    impl Installed {
        fn redirect(&self) -> PathBuf {
            self.0.path().join("redirect")
        }

        fn retire_link(&self) -> (PathBuf, Plan) {
            let [first, second] = self.roots();
            let link = self.link_beta(&first, &second);
            fs::remove_dir_all(self.skill("beta")).unwrap();
            (link, self.plan(&[first]))
        }

        fn link_beta(&self, first: &Path, second: &Path) -> PathBuf {
            let link = first.canonicalize().unwrap().join("beta");
            fs::remove_dir_all(&link).unwrap();
            self.link_via_redirect(&link, &second.join("beta"));
            link
        }

        fn link_via_redirect(&self, link: &Path, target: &Path) {
            symlink(target, self.redirect()).unwrap();
            symlink(self.redirect(), link).unwrap();
        }

        fn redirect_to_alpha(&self) {
            fs::remove_file(self.redirect()).unwrap();
            symlink(self.roots()[1].join("alpha"), self.redirect()).unwrap();
        }

        fn assert_link_preserved(&self, link: &Path, pending: Plan) {
            assert_changed(pending, link);
            assert_eq!(fs::read_link(link).unwrap(), self.redirect());
            assert_original_entry(&self.roots()[1].join("beta"));
        }
    }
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
