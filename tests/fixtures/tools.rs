use super::{binary, run};
use std::{fs, path::Path, process::Command, sync::OnceLock};

static STAND_IN: OnceLock<StandIn> = OnceLock::new();

pub(super) fn install(directory: &Path) {
    fs::create_dir_all(directory).unwrap();
    let tool = STAND_IN.get_or_init(StandIn::compile);
    let copy = |name| tool.write(&binary(directory, name));
    ["cargo", "git", "built-cli"].into_iter().for_each(copy);
}

struct StandIn {
    bytes: Vec<u8>,
    permissions: fs::Permissions,
}

impl StandIn {
    fn compile() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let executable = binary(temp.path(), "update_tool");
        compile_test_tool(&executable);
        Self::read(&executable)
    }

    fn read(executable: &Path) -> Self {
        let bytes = fs::read(executable).unwrap();
        let permissions = fs::metadata(executable).unwrap().permissions();
        Self { bytes, permissions }
    }

    fn write(&self, destination: &Path) {
        fs::write(destination, &self.bytes).unwrap();
        fs::set_permissions(destination, self.permissions.clone()).unwrap();
    }
}

fn compile_test_tool(destination: &Path) {
    let mut compiler = Command::new("rustc");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/update_tool.rs");
    compiler.args(["--edition=2024", "-Dwarnings"]);
    run(compiler.arg(source).arg("-o").arg(destination));
}
