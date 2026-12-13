use super::{Checkout, run_install};
use crate::ownership::{ENTRY, RECEIPT};
use std::fs;

const SKILL: &str = "sample-review";
const SAMPLE_ENTRY: &[u8] = b"---\nname: sample-review\n---\nSample review";
const GUIDE: &[u8] = b"Guide contents";
const GUIDE_SHA256: &str = "d02cf3ecd9d1d98139269e6db79b3ba06057744c4b00b8bf6ad33460bf2ada17";

#[cfg(unix)]
#[test]
fn dangling_source_entry_cannot_retire_an_installed_skill() {
    let checkout = installed_sample();
    let before = checkout.sample_snapshot();

    checkout.break_source_entry();

    checkout.assert_invalid_source_preserves_sample(before);
}

#[test]
fn forced_case_only_rename_keeps_the_guide_and_updates_its_receipt() {
    let checkout = installed_sample();

    checkout.rename_guide("Guide.md");
    run_install(checkout.forced()).unwrap();

    checkout.assert_single_guide_after_case_change();
}

#[test]
fn a_distinct_rename_removes_the_obsolete_guide() {
    let checkout = installed_sample();

    checkout.rename_guide("manual.md");
    run_install(checkout.forced()).unwrap();

    checkout.assert_replaced_guide();
}

#[test]
fn a_distinct_hard_link_keeps_only_the_managed_name_after_rename() {
    let checkout = sample_with_hard_link();

    checkout.rename_guide("manual.md");
    run_install(checkout.forced()).unwrap();

    checkout.assert_replaced_guide();
}

fn sample_with_hard_link() -> Checkout {
    let checkout = installed_sample();
    let skill = checkout.installed().join(SKILL);
    fs::hard_link(skill.join("guide.md"), skill.join("manual.md")).unwrap();
    checkout
}

fn installed_sample() -> Checkout {
    let checkout = Checkout::new();
    checkout.add_sample();
    run_install(checkout.args()).unwrap();
    checkout
}

impl Checkout {
    fn add_sample(&self) {
        let skill = self.skill(SKILL);
        fs::create_dir(&skill).unwrap();
        fs::write(skill.join(ENTRY), SAMPLE_ENTRY).unwrap();
        fs::write(skill.join("guide.md"), GUIDE).unwrap();
    }

    #[cfg(unix)]
    fn break_source_entry(&self) {
        let path = self.skill(SKILL).join(ENTRY);
        fs::remove_file(&path).unwrap();
        std::os::unix::fs::symlink("missing", path).unwrap();
    }

    #[cfg(unix)]
    fn sample_snapshot(&self) -> [Vec<u8>; 3] {
        let skill = self.installed().join(SKILL);
        [ENTRY, RECEIPT, "guide.md"].map(|name| fs::read(skill.join(name)).unwrap())
    }

    #[cfg(unix)]
    fn assert_invalid_source_preserves_sample(&self, before: [Vec<u8>; 3]) {
        let result = run_install(self.forced());
        super::assert_failure(result, &self.skill(SKILL).join(ENTRY).display().to_string());
        assert_eq!(self.sample_snapshot(), before);
    }

    fn rename_guide(&self, name: &str) {
        let skill = self.skill(SKILL);
        fs::rename(skill.join("guide.md"), skill.join("staging")).unwrap();
        fs::rename(skill.join("staging"), skill.join(name)).unwrap();
    }

    fn assert_single_guide_after_case_change(&self) {
        self.assert_managed_guide("Guide.md");
        let entries = fs::read_dir(self.installed().join(SKILL)).unwrap();
        let guides: Vec<_> = entries.filter_map(guide_name).collect();
        assert_eq!(guides.len(), 1, "{guides:?}");
    }

    fn assert_replaced_guide(&self) {
        self.assert_managed_guide("manual.md");
        let obsolete = self.installed().join(SKILL).join("guide.md");
        assert!(!obsolete.try_exists().unwrap(), "{obsolete:?}");
    }

    fn assert_managed_guide(&self, name: &str) {
        let path = self.installed().join(SKILL).join(name);
        let data = fs::read(&path).unwrap_or_else(|err| panic!("{path:?}: {err}"));
        assert_eq!(data, GUIDE);
        self.assert_receipt_renamed(name);
    }

    fn assert_receipt_renamed(&self, name: &str) {
        let data = fs::read(self.installed().join(SKILL).join(RECEIPT)).unwrap();
        let receipt: serde_json::Value = serde_json::from_slice(&data).unwrap();
        assert_eq!(receipt["files"][name], serde_json::json!([GUIDE_SHA256]));
        assert!(receipt["files"].get("guide.md").is_none(), "{receipt}");
    }
}

fn guide_name(entry: std::io::Result<fs::DirEntry>) -> Option<std::ffi::OsString> {
    let name = entry.unwrap().file_name();
    (name == "guide.md" || name == "Guide.md").then_some(name)
}
