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
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Generate standalone skills with their complete source instructions.
    Generate(generate::Args),
    #[command(flatten)]
    Distribution(Distribution),
}

#[derive(Subcommand)]
enum Distribution {
    /// Install skills into local agent skill directories.
    Install(install::InstallArgs),
    /// Update the CLI binary and installed skill directories from this repository.
    Update(update::UpdateArgs),
}

fn main() -> io::Result<ExitCode> {
    match run(Cli::parse().command) {
        Ok(()) => Ok(ExitCode::SUCCESS),
        Err(error) => report_failure(error.as_ref()),
    }
}

fn report_failure(error: &dyn Error) -> io::Result<ExitCode> {
    writeln!(io::stderr().lock(), "clean-skillcraft: {error}")?;
    Ok(ExitCode::FAILURE)
}

fn run(command: Command) -> Result<()> {
    match command {
        Command::Generate(args) => generate::run(args),
        Command::Distribution(args) => distribute(args),
    }
}

fn distribute(command: Distribution) -> Result<()> {
    match command {
        Distribution::Install(args) => install::run_install(args)?.report(&mut io::stdout().lock()),
        Distribution::Update(args) => update::run(args),
    }
}

#[test]
fn top_level_commands_accept_their_original_names() {
    for name in ["generate", "install", "update"] {
        Cli::try_parse_from(["clean-skillcraft", name]).unwrap();
    }
}
