use super::{Installed, copy_checkout};
use std::{env, fs, process::Command};

const LIMITED: &str = "CLEAN_SKILLCRAFT_TEST_FD_LIMIT";
const TEST: &str = "retiring_one_hundred_support_files_works_with_64_open_files";

#[test]
fn retiring_one_hundred_support_files_works_with_64_open_files() {
    if env::var_os(LIMITED).is_some() {
        return retire_support_files();
    }
    run_limited_test();
}

fn run_limited_test() {
    let mut shell = Command::new("/bin/sh");
    shell.args(["-c", r#"ulimit -n 64 && exec "$@""#, "sh"]);
    let binary = env::current_exe().unwrap();
    check_child(shell.arg(binary).arg(TEST).env(LIMITED, "1"));
}

fn check_child(child: &mut Command) {
    let result = child.output().unwrap();
    let output = String::from_utf8_lossy(&result.stdout);
    assert!(result.status.success(), "{output}");
    assert!(output.contains(TEST), "{output}");
}

fn source_with_alpha() -> Installed {
    let fixture = Installed(tempfile::tempdir().unwrap());
    copy_checkout(&fixture.source());
    fixture.write_skill("alpha", "original");
    fixture
}

fn retire_support_files() {
    let fixture = source_with_alpha();
    let root = fixture.roots()[0].clone();
    install_then_retire(&fixture, &root);
    assert!(!root.join("alpha/support").exists());
}

fn install_then_retire(fixture: &Installed, root: &std::path::Path) {
    install_support_files(fixture, &[root.to_owned()]);
    assert_installed_count(root);
    fs::remove_dir_all(fixture.skill("alpha/support")).unwrap();
    fixture.plan(&[root.to_owned()]).apply().unwrap();
}

fn install_support_files(fixture: &Installed, roots: &[std::path::PathBuf]) {
    let support = fixture.skill("alpha/support");
    fs::create_dir(&support).unwrap();
    (0..100).for_each(|i| fs::write(support.join(i.to_string()), b"guide").unwrap());
    fixture.plan(roots).apply().unwrap();
}

fn assert_installed_count(root: &std::path::Path) {
    let entries = fs::read_dir(root.join("alpha/support")).unwrap();
    let files = entries.collect::<std::io::Result<Vec<_>>>().unwrap();
    assert_eq!(files.len(), 100);
}
