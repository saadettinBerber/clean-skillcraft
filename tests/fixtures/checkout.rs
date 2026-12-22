use std::{fs, path::Path};

pub fn copy_checkout(destination: &Path) {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"));
    for directory in [
        "skills",
        "skill-sources",
        "sub-agent-templates",
        "agents-md",
        "dev-launcher",
    ] {
        copy_tree(&source.join(directory), &destination.join(directory));
    }
    let manifest = destination.join("Cargo.toml");
    fs::copy(source.join("Cargo.toml"), manifest).unwrap();
}

fn copy_tree(source: &Path, destination: &Path) {
    fs::create_dir_all(destination).unwrap();
    for item in fs::read_dir(source).unwrap() {
        copy_entry(item.unwrap(), destination);
    }
}

fn copy_entry(item: fs::DirEntry, destination: &Path) {
    let target = destination.join(item.file_name());
    let kind = item.file_type().unwrap();
    let path = item.path();
    copy_item(kind, &path, &target);
}

fn copy_item(kind: fs::FileType, source: &Path, target: &Path) {
    if kind.is_dir() {
        return copy_tree(source, target);
    }
    fs::copy(source, target).unwrap();
}
