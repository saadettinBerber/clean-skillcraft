use super::CliCopy;
use std::{fs, path::Path};
use tempfile::{NamedTempFile, tempdir};

#[test]
fn an_open_reader_cannot_confirm_a_replaced_path_after_hashing() {
    let root = tempdir().unwrap();
    let copy = saved_cli(root.path());

    let result = verify_after_substitution(&copy);

    assert!(result.is_err(), "accepted bytes from a displaced file");
}

fn saved_cli(root: &Path) -> CliCopy {
    let file = NamedTempFile::new_in(root).unwrap();
    let permissions = file.as_file().metadata().unwrap().permissions();
    CliCopy::write(file.keep().unwrap(), b"previous", permissions).unwrap()
}

fn verify_after_substitution(copy: &CliCopy) -> crate::Result<()> {
    let reader = copy.read_handle().unwrap();
    let moved = copy.path().with_file_name("moved");
    substitute(copy.path(), &moved);
    copy.verify_contents(reader.as_file())
}

fn substitute(path: &Path, moved: &Path) {
    fs::rename(path, moved).unwrap();
    fs::copy(moved, path).unwrap();
}
