use std::{env, path::Path};

pub(super) fn verify(root: &Path, args: &[String]) {
    let source = root.join("source checkout").canonicalize().unwrap();
    let current = env::current_dir().unwrap().canonicalize().unwrap();
    assert_eq!(current, source);
    verify_invocation(&source, args);
}

fn verify_invocation(source: &Path, args: &[String]) {
    match args[0].as_str() {
        "pull" => require_program("git"),
        "generate" => require_program("built-cli"),
        _ => verify_cargo(source, args),
    }
}

fn require_program(expected: &str) {
    let program = env::current_exe().unwrap();
    let name = program.file_stem().unwrap();
    assert_eq!(name, expected, "wrong executable: {program:?}");
}

fn verify_cargo(source: &Path, args: &[String]) {
    require_program("cargo");
    require_flag(args, "--locked");
    verify_action(source, args);
}

fn verify_action(source: &Path, args: &[String]) {
    match args[0].as_str() {
        "metadata" => verify_metadata(args),
        "build" => verify_build(args),
        "install" => verify_install(source, args),
        other => panic!("unexpected Cargo command {other}"),
    }
}

fn verify_metadata(args: &[String]) {
    require_flag(args, "--no-deps");
    require_flag(args, "--format-version=1");
}

fn verify_build(args: &[String]) {
    require_flag(args, "--release");
    require_flag(args, "--message-format=json-render-diagnostics");
    assert_eq!(value(args, "--bin"), "clean-skillcraft");
}

fn verify_install(source: &Path, args: &[String]) {
    verify_root(source.parent().unwrap(), args);
    assert_eq!(Path::new(value(args, "--path")), source);
    assert_eq!(value(args, "--bin"), "clean-skillcraft");
    require_flag(args, "--force");
}

fn verify_root(fixture: &Path, args: &[String]) {
    let root = Path::new(value(args, "--root"));
    assert!(root.is_absolute(), "{root:?}");
    assert!(root.canonicalize().unwrap().starts_with(fixture), "{root:?}");
}

fn require_flag(args: &[String], flag: &str) {
    let present = args.iter().any(|arg| arg == flag);
    assert!(present, "missing {flag}: {args:?}");
}

pub(super) fn value<'a>(args: &'a [String], key: &str) -> &'a str {
    let mut pairs = args.windows(2);
    let pair = pairs.find(|pair| pair[0] == key);
    &pair.unwrap_or_else(|| panic!("missing {key}: {args:?}"))[1]
}
