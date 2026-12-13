// Cargo and Git stand-ins: updater tests never change a real installation or use the network.
use std::{env, fs, io::Write, path::PathBuf};

fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    let root = PathBuf::from(env::var_os("UPDATE_FIXTURE").unwrap());
    let mut log = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(root.join("commands"))
        .unwrap();
    writeln!(log, "{}", args.join(" ")).unwrap();
    match args[0].as_str() {
        "metadata" => println!(
            "{{\"packages\":[{{\"name\":\"clean-skillcraft\",\"manifest_path\":{:?}}}]}}",
            env::current_dir()
                .unwrap()
                .canonicalize()
                .unwrap()
                .join("Cargo.toml")
                .to_str()
                .unwrap()
        ),
        "build" => {
            if env::var_os("UPDATE_FAIL_BUILD").is_some() {
                std::process::exit(1);
            }
            if env::var_os("UPDATE_CHANGE_SKILL").is_some() {
                fs::write(
                    root.join("installed skills/rust-developer/SKILL.md"),
                    "Concurrent edit",
                )
                .unwrap();
            }
            if env::var_os("UPDATE_CHANGE_OBSOLETE").is_some() {
                fs::write(
                    root.join("installed skills/rust-developer/extra/obsolete.md"),
                    "Concurrent edit",
                )
                .unwrap();
            }
            println!(
                "{{\"reason\":\"compiler-artifact\",\"target\":{{\"name\":\"clean-skillcraft\"}},\"executable\":{:?}}}",
                root.join("built-cli").to_str().unwrap()
            );
        }
        "install" => {
            if env::var_os("UPDATE_FAIL_INSTALL").is_some() {
                std::process::exit(1);
            }
            let destination =
                PathBuf::from(&args[args.iter().position(|arg| arg == "--root").unwrap() + 1]);
            assert!(destination.is_absolute());
            fs::create_dir_all(destination.join("bin")).unwrap();
            fs::copy(
                root.join("built-cli"),
                destination
                    .join("bin")
                    .join(format!("clean-skillcraft{}", env::consts::EXE_SUFFIX)),
            )
            .unwrap();
        }
        "pull" => {
            assert_eq!(&args[1..], ["--ff-only"]);
            if env::var_os("UPDATE_FAIL_PULL").is_some() {
                std::process::exit(1);
            }
        }
        other => panic!("unexpected command {other}"),
    }
}
