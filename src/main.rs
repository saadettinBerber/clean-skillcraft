#[cfg(test)]
#[path = "../tests/fixtures/checkout.rs"]
mod checkout;

mod generate;
mod install;
mod locking;
mod ownership;
mod source;
mod update;

use clap::{Parser, Subcommand};
use std::{
    error::Error,
    io::{self, Write},
    process::ExitCode,
};

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Parser)]
#[command(
    name = "clean-skillcraft",
    version,
    about = "Generate, install, and update standalone development and Markdown writing skills."
)]
enum Cli {
    /// Generate standalone skills with their complete source instructions.
    Generate(generate::Args),
    #[command(flatten)]
    Installation(Installation),
}

#[derive(Subcommand)]
enum Installation {
    /// Install skills into local agent skill directories.
    Install(install::InstallArgs),
    /// Update the CLI binary and installed skill directories from this repository.
    Update(update::UpdateArgs),
}

fn main() -> io::Result<ExitCode> {
    match Cli::parse().run() {
        Ok(()) => Ok(ExitCode::SUCCESS),
        Err(error) => report_failure(error.as_ref()),
    }
}

fn report_failure(error: &dyn Error) -> io::Result<ExitCode> {
    writeln!(io::stderr().lock(), "clean-skillcraft: {error}")?;
    Ok(ExitCode::FAILURE)
}

impl Cli {
    fn run(self) -> Result<()> {
        match self {
            Self::Generate(args) => generate::run(args),
            Self::Installation(command) => command.run(),
        }
    }
}

impl Installation {
    fn run(self) -> Result<()> {
        match self {
            Self::Install(args) => install::run_install(args)?.report(&mut io::stdout().lock()),
            Self::Update(args) => update::run(args),
        }
    }
}

#[test]
fn top_level_commands_accept_their_original_names() {
    for name in ["generate", "install", "update"] {
        Cli::try_parse_from(["clean-skillcraft", name]).unwrap();
    }
}
