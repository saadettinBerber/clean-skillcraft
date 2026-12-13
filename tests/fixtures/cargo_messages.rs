use std::path::Path;

pub fn metadata(manifest: &Path) -> String {
    let path = manifest.to_str().unwrap();
    let package = format!(r#"{{"name":"clean-skillcraft","manifest_path":{path:?}}}"#);
    format!(r#"{{"packages":[{package}]}}"#)
}

pub fn artifact(executable: &Path) -> String {
    let path = executable.to_str().unwrap();
    let target = r#"{"name":"clean-skillcraft","kind":["bin"]}"#;
    format!(r#"{{"reason":"compiler-artifact","target":{target},"executable":{path:?}}}"#)
}
