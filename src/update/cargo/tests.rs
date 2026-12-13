#[path = "../../../tests/fixtures/cargo_messages.rs"]
mod cargo_messages;

use super::{Metadata, executable};
use std::path::Path;

#[test]
fn cargo_metadata_must_identify_the_selected_checkout() {
    let manifest = Path::new("local checkout/Cargo.toml");
    let data: Metadata = serde_json::from_str(&cargo_messages::metadata(manifest)).unwrap();
    data.validate(manifest).unwrap();
    assert!(data.validate(Path::new("member/Cargo.toml")).is_err());
}

#[test]
fn cargo_artifacts_select_only_the_requested_executable() {
    let binary = Path::new("build dir/clean-skillcraft");
    let message = cargo_messages::artifact(binary);
    let output = format!("{OTHER_MESSAGES}\n{message}\n");
    assert_eq!(executable(output.as_bytes()).unwrap(), binary);
}

const OTHER_MESSAGES: &str = r#"
{"reason":"compiler-artifact","target":{"name":"dependency","kind":["bin"]},"executable":"other"}
{"reason":"compiler-artifact","target":{"name":"clean-skillcraft","kind":["example"]},"executable":"example"}
{"reason":"build-finished","success":true}
"#;

#[test]
fn cargo_success_without_a_binary_is_rejected() {
    assert!(executable(OTHER_MESSAGES.as_bytes()).is_err());
}
