// Cargo and Git stand-ins never change a real installation or access the network.
mod cargo_messages;

use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process,
};

fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    let root = PathBuf::from(env::var_os("UPDATE_FIXTURE").unwrap());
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
        "pull" => pull(&args[1..]),
        name => cargo(root, name, args),
    }
}

fn cargo(root: &Path, name: &str, args: &[String]) {
    match name {
        "metadata" => metadata(),
        "build" => build(root),
        other => install(root, other, args),
    }
}

fn built_cli(root: &Path) -> PathBuf {
    let name = format!("built-cli{}", env::consts::EXE_SUFFIX);
    root.join("tools").join(name)
}

fn check_catalog(root: &Path, args: &[String]) {
    let executable = env::current_exe().unwrap().canonicalize().unwrap();
    assert_eq!(executable, built_cli(root).canonicalize().unwrap());
    check_source_args(root, args);
    reject_stale_output(root);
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

fn pull(args: &[String]) {
    assert_eq!(args, ["--ff-only"]);
    fail_if("UPDATE_FAIL_PULL");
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
    let skill = root.join("installed skills/rust-developer");
    simulate_source_edit(root);
    edit_if("UPDATE_CHANGE_SKILL", skill.join("SKILL.md"));
    edit_if("UPDATE_CHANGE_OBSOLETE", skill.join("extra/obsolete.md"));
}

fn simulate_source_edit(root: &Path) {
    let source = root.join("source checkout/skills/simple/notes.md");
    edit_if("UPDATE_CHANGE_SOURCE", source);
}

fn edit_if(key: &str, path: PathBuf) {
    if env::var_os(key).is_some() {
        fs::write(path, "Concurrent edit").unwrap();
    }
}

fn install(root: &Path, action: &str, args: &[String]) {
    assert_eq!(action, "install");
    fail_if("UPDATE_FAIL_INSTALL");
    replace_cli(root, &bin_dir(args));
}

fn replace_cli(root: &Path, bin: &Path) {
    let executable = format!("clean-skillcraft{}", env::consts::EXE_SUFFIX);
    let installed = bin.join(executable);
    fs::copy(built_cli(root), &installed).unwrap();
    fail_after_replacement(root, &installed);
}

fn fail_after_replacement(root: &Path, installed: &Path) {
    if env::var_os("UPDATE_FAIL_AFTER_REPLACE").is_some() {
        fs::copy(installed, root.join("cli-at-failure")).unwrap();
        process::exit(1);
    }
}

fn bin_dir(args: &[String]) -> PathBuf {
    let index = args.iter().position(|arg| arg == "--root").unwrap();
    let bin = Path::new(&args[index + 1]).join("bin");
    assert!(bin.is_absolute());
    fs::create_dir_all(&bin).map(|()| bin).unwrap()
}
