use super::{RECEIPT, plan};
use std::{fs, path::Path};

#[test]
fn late_destination_conflict_restores_the_previous_installation() {
    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("source");
    let root = directory.path().join("skills");
    let nested_root = root.join("alpha");
    write_skill(&source, "alpha", "original");
    write_skill(&source, "beta", "original");
    plan(&source, std::slice::from_ref(&root), false, false)
        .unwrap()
        .apply(false)
        .unwrap();
    let original = fs::read_to_string(nested_root.join("SKILL.md")).unwrap();
    let receipt = fs::read_to_string(nested_root.join(RECEIPT)).unwrap();
    write_skill(&source, "alpha", "new");
    fs::write(source.join("skills/alpha/beta"), "new support file").unwrap();

    let update = plan(&source, &[root, nested_root.clone()], false, false).unwrap();
    let error = update.apply(false).unwrap_err().to_string();

    assert!(error.contains("beta"), "{error}");
    assert_eq!(
        fs::read_to_string(nested_root.join("SKILL.md")).unwrap(),
        original
    );
    assert_eq!(
        fs::read_to_string(nested_root.join(RECEIPT)).unwrap(),
        receipt
    );
    assert!(!nested_root.join("alpha").exists());
    assert!(!nested_root.join("beta").exists());
}

fn write_skill(source: &Path, name: &str, version: &str) {
    let path = source.join("skills").join(name);
    fs::create_dir_all(&path).unwrap();
    fs::write(
        path.join("SKILL.md"),
        format!("---\nname: {name}\n---\n{version}\n"),
    )
    .unwrap();
}
