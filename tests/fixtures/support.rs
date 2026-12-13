use sha2::{Digest, Sha256};
use std::{
    path::Path,
    process::{Command, Output},
};

pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub fn success(output: Output) -> String {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "stdout={stdout}\nstderr={stderr}");
    String::from_utf8(output.stdout).unwrap()
}

#[cfg(windows)]
pub const HOME_KEYS: [&str; 2] = ["USERPROFILE", "HOME"];
#[cfg(not(windows))]
pub const HOME_KEYS: [&str; 2] = ["HOME", "USERPROFILE"];

pub fn configure_homes(command: &mut Command, root: &Path) {
    let [native, alternate] = HOME_KEYS;
    create_homes(root);
    command.env(native, root.join("home"));
    command.env(alternate, root.join("alternate"));
}

fn create_homes(root: &Path) {
    for directory in ["home", "alternate"] {
        std::fs::create_dir_all(root.join(directory)).unwrap();
    }
}
