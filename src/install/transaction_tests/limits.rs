use super::{Contents, Installed, contents, copy_checkout, skill_text};
use crate::ownership::RECEIPT;
use std::{env, fs, path::Path, process::Command};

const LIMITED: &str = "CLEAN_SKILLCRAFT_TEST_FD_LIMIT";

#[test]
fn retiring_one_hundred_support_files_works_with_64_open_files() {
    let test = "retiring_one_hundred_support_files_works_with_64_open_files";
    run_limited_test(test, flat_files);
}

#[test]
fn installing_and_retiring_one_hundred_subdirectories_works_with_64_open_files() {
    let test = "installing_and_retiring_one_hundred_subdirectories_works_with_64_open_files";
    run_limited_test(test, nested_files);
}

fn run_limited_test(test: &str, layout: fn(&Path) -> Contents) {
    if env::var_os(LIMITED).is_some() {
        return retire_support_files(layout);
    }
    run_child(test);
}

fn run_child(test: &str) {
    let mut shell = Command::new("/bin/sh");
    shell.args(["-c", r#"ulimit -n 64 && exec "$@""#, "sh"]);
    let binary = env::current_exe().unwrap();
    check_child(shell.arg(binary).arg(test).env(LIMITED, "1"), test);
}

fn check_child(child: &mut Command, test: &str) {
    let result = child.output().unwrap();
    let output = String::from_utf8_lossy(&result.stdout);
    assert!(result.status.success(), "{output}");
    assert!(output.contains(test), "{output}");
}

fn source_with_alpha() -> Installed {
    let fixture = Installed(tempfile::tempdir().unwrap());
    copy_checkout(&fixture.source());
    fixture.write_skill("alpha", "original");
    fixture
}

fn retire_support_files(layout: fn(&Path) -> Contents) {
    let fixture = source_with_alpha();
    let root = fixture.roots()[0].clone();
    install_support_files(&fixture, &root, layout);
    retire_and_check_alpha(&fixture, &root);
}

fn install_support_files(fixture: &Installed, root: &Path, layout: fn(&Path) -> Contents) {
    let expected = layout(&root.join("alpha/support"));
    write_support_files(&fixture.source().join("skills"), root, &expected);
    fixture.plan(&[root.to_owned()]).apply().unwrap();
    assert_eq!(contents(&root.join("alpha/support")), expected);
}

fn write_support_files(source: &Path, root: &Path, expected: &Contents) {
    let local = |path: &Path| source.join(path.strip_prefix(root).unwrap());
    for (path, bytes) in expected {
        write_entry(&local(path), bytes.as_deref());
    }
}

fn write_entry(path: &Path, bytes: Option<&[u8]>) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    if let Some(data) = bytes {
        fs::write(path, data).unwrap();
    }
}

fn flat_files(support: &Path) -> Contents {
    let path = |i: usize| support.join(i.to_string());
    (0..100)
        .map(|i| (path(i), Some(i.to_string().into_bytes())))
        .collect()
}

fn nested_files(support: &Path) -> Contents {
    let mut entries = Contents::new();
    (0..100).for_each(|i| add_guide(&mut entries, support, i));
    entries
}

fn add_guide(entries: &mut Contents, support: &Path, i: usize) {
    let dir = support.join(i.to_string());
    entries.insert(dir.join("guide.md"), Some(i.to_string().into_bytes()));
    entries.insert(dir, None);
}

fn retire_and_check_alpha(fixture: &Installed, root: &Path) {
    fs::remove_dir_all(fixture.skill("alpha/support")).unwrap();
    fixture.plan(&[root.to_owned()]).apply().unwrap();
    assert_only_skill_and_receipt(&root.join("alpha"));
}

fn assert_only_skill_and_receipt(alpha: &Path) {
    let mut entries = contents(alpha);
    assert!(entries.remove(&alpha.join(RECEIPT)).unwrap().is_some());
    let entry = Some(skill_text("alpha", "original").into_bytes());
    assert_eq!(entries, Contents::from([(alpha.join("SKILL.md"), entry)]));
}
