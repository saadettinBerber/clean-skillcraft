// Cargo and Git stand-ins never change a real installation or access the network.
mod cargo_messages;
mod commands;

use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process,
};

fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    let root = PathBuf::from(env::var_os("UPDATE_FIXTURE").unwrap());
    commands::verify(&root, &args);
    log(&root, &args);
    dispatch(&root, &args);
}

fn log(root: &Path, args: &[String]) {
    let mut options = fs::OpenOptions::new();
    let path = root.join("commands");
    let mut log = options.create(true).append(true).open(path).unwrap();
    writeln!(log, "{}", args.join(" ")).unwrap();
}

fn dispatch(root: &Path, args: &[String]) {
    if args[0] == "generate" {
        return check_catalog(root, &args[1..]);
    }
    dispatch_tool(root, args)
}

fn dispatch_tool(root: &Path, args: &[String]) {
    match args[0].as_str() {
        "pull" => pull(root, &args[1..]),
        name => cargo(root, name, args),
    }
}

fn cargo(root: &Path, name: &str, args: &[String]) {
    match name {
        "metadata" => metadata(),
        "build" => build(root),
        _ => install(root, args),
    }
}

fn built_cli(root: &Path) -> PathBuf {
    let name = format!("built-cli{}", env::consts::EXE_SUFFIX);
    root.join("tools").join(name)
}

fn check_catalog(root: &Path, args: &[String]) {
    assert_compiled_cli(root);
    check_source_args(root, args);
    finish_catalog_check(root);
}

fn assert_compiled_cli(root: &Path) {
    let executing = fs::read(env::current_exe().unwrap()).unwrap();
    let expected = fs::read(built_cli(root)).unwrap();
    assert!(executing == expected, "generate must use the compiled CLI");
}

fn finish_catalog_check(root: &Path) {
    reject_stale_output(root);
    if env::var_os("UPDATE_REPLACE_BUILD").is_some() {
        replace_build(root);
    }
}

fn replace_build(root: &Path) {
    let replacement = root.join("tools/replacement");
    fs::copy(built_cli(root), &replacement).unwrap();
    fs::write(&replacement, "different build").unwrap();
    fs::rename(replacement, built_cli(root)).unwrap();
}

fn check_source_args(root: &Path, args: &[String]) {
    let source = root.join("source checkout").canonicalize().unwrap();
    assert_eq!(args.len(), 3);
    assert_eq!(&args[..2], ["--check", "--source"]);
    assert_eq!(Path::new(&args[2]), source);
}

fn reject_stale_output(root: &Path) {
    if env::var_os("UPDATE_STALE_OUTPUT").is_some() {
        reject_new_review(root);
    }
}

fn reject_new_review(root: &Path) {
    let entry = root.join("source checkout/skills/new-review/SKILL.md");
    assert!(entry.is_file());
    report_stale();
    process::exit(1);
}

fn report_stale() {
    let mut error = io::stderr().lock();
    writeln!(error, "new-review/SKILL.md is missing or stale").unwrap();
}

fn pull(root: &Path, args: &[String]) {
    assert_eq!(args, ["--ff-only"]);
    simulate_pull(&root.join("source checkout"));
}

fn simulate_pull(source: &Path) {
    if env::var_os("UPDATE_FAIL_PULL").is_some() {
        fail_pull();
    }
    apply_pull(source);
}

fn fail_pull() -> ! {
    writeln!(io::stderr().lock(), "simulated pull failure").unwrap();
    process::exit(1)
}

const BAD_PACKAGE: &str = "[package]\nname = 'different'";

fn apply_pull(source: &Path) {
    let manifest = source.join("Cargo.toml");
    let entry = source.join("skills/simple/pulled.md");
    write_if("UPDATE_PULL_WRONG_PACKAGE", manifest, BAD_PACKAGE);
    write_if("UPDATE_PULL_CHANGE", entry, "pulled update");
}

fn fail_if(key: &str) {
    if env::var_os(key).is_some() {
        process::exit(1);
    }
}

fn metadata() {
    let source = env::current_dir().unwrap().canonicalize().unwrap();
    let message = cargo_messages::metadata(&source.join("Cargo.toml"));
    writeln!(io::stdout().lock(), "{message}").unwrap();
}

fn build(root: &Path) {
    fail_if("UPDATE_FAIL_BUILD");
    simulate_edits(root);
    let message = cargo_messages::artifact(&built_cli(root));
    writeln!(io::stdout().lock(), "{message}").unwrap();
}

fn simulate_edits(root: &Path) {
    simulate_file_edits(root);
    if env::var_os("UPDATE_REPLACE_INSTALLATION").is_some() {
        replace_installation(root);
    }
}

fn replace_installation(root: &Path) {
    fs::rename(root.join("installation"), root.join("previous")).unwrap();
    let bin = root.join("installation/bin");
    fs::create_dir_all(&bin).unwrap();
    write_other_cli(&bin);
}

fn write_other_cli(bin: &Path) {
    let executable = format!("clean-skillcraft{}", env::consts::EXE_SUFFIX);
    fs::write(bin.join(executable), "another installation").unwrap();
}

fn simulate_file_edits(root: &Path) {
    simulate_source_edit(root);
    let skill = root.join("installed skills/rust-developer");
    edit_if("UPDATE_CHANGE_SKILL", skill.join("SKILL.md"));
    edit_if("UPDATE_CHANGE_OBSOLETE", skill.join("extra/obsolete.md"));
}

fn simulate_source_edit(root: &Path) {
    let source = root.join("source checkout/skills/simple/notes.md");
    edit_if("UPDATE_CHANGE_SOURCE", source);
}

fn edit_if(key: &str, path: PathBuf) {
    write_if(key, path, "Concurrent edit");
}

fn write_if(key: &str, path: PathBuf, text: &str) {
    if env::var_os(key).is_some() {
        fs::write(path, text).unwrap();
    }
}

fn install(root: &Path, args: &[String]) {
    fail_if("UPDATE_FAIL_INSTALL");
    simulate_install(root, args);
}

fn simulate_install(root: &Path, args: &[String]) {
    if env::var_os("UPDATE_SKIP_WRITE").is_some() {
        return snapshot_skill(root);
    }
    replace_cli(root, &bin_dir(args));
}

fn snapshot_skill(root: &Path) {
    let skill = root.join("installed skills/rust-developer/SKILL.md");
    fs::copy(skill, root.join("skill-at-install")).unwrap();
}

fn replace_cli(root: &Path, bin: &Path) {
    let executable = format!("clean-skillcraft{}", env::consts::EXE_SUFFIX);
    let installed = bin.join(executable);
    fs::copy(built_cli(root), &installed).unwrap();
    fail_after_replacement(root, &installed);
}

fn fail_after_replacement(root: &Path, installed: &Path) {
    if env::var_os("UPDATE_FAIL_AFTER_REPLACE").is_some() {
        snapshot_skill(root);
        fs::copy(installed, root.join("cli-at-failure")).unwrap();
        process::exit(1);
    }
}

fn bin_dir(args: &[String]) -> PathBuf {
    let bin = Path::new(commands::value(args, "--root")).join("bin");
    fs::create_dir_all(&bin).map(|()| bin).unwrap()
}
