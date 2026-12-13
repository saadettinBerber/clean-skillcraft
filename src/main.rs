mod generate;
mod install;
mod ownership;
mod update;

use clap::{Parser, Subcommand};
use std::{error::Error, process::ExitCode};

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
    /// Install skills into local agent skill directories.
    Install(install::InstallArgs),
    /// Update the CLI binary and installed skill directories from this repository.
    Update(update::UpdateArgs),
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("clean-skillcraft: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::Generate(args) => generate::run(args),
        Command::Install(args) => install::run_install(args),
        Command::Update(args) => update::run(args),
    }
}
