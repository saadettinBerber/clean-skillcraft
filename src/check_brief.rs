//! Validate sub-agent briefs against the shared brief contract.

mod report;
mod rules;

#[cfg(test)]
mod tests;

use crate::Result;
use clap::{Args as ClapArgs, ValueEnum};
use report::Report;
use serde::Serialize;
use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};

#[derive(ClapArgs)]
pub struct Args {
    /// Path to the brief Markdown file to validate.
    #[arg(
        value_name = "PATH",
        required_unless_present = "stdin",
        conflicts_with = "stdin"
    )]
    path: Option<PathBuf>,
    /// Read brief content from standard input.
    #[arg(long)]
    stdin: bool,
    /// Brief role contract to enforce (auto infers from skill command and fields).
    #[arg(long, value_enum, default_value_t = RoleArg::Auto)]
    role: RoleArg,
    /// Relax the byte-0 '/' skill command requirement for inline-method runners.
    #[arg(long)]
    inline_method: bool,
    /// Emit a structured JSON validation report to stdout.
    #[arg(long)]
    json: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
pub enum RoleArg {
    Auto,
    General,
    Development,
    Refactor,
    BlindRead,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Role {
    General,
    Development,
    Refactor,
    BlindRead,
}

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::General => "general",
            Self::Development => "development",
            Self::Refactor => "refactor",
            Self::BlindRead => "blind-read",
        }
    }
}

pub fn run(args: Args) -> Result<ExitCode> {
    let input = match read_input(&args) {
        Ok(input) => input,
        Err(message) => {
            writeln!(io::stderr().lock(), "clean-skillcraft: {message}")?;
            return Ok(ExitCode::from(2));
        }
    };
    let report = validate_brief(&input.text, &input.source, args.role, args.inline_method);
    let mut out = io::stdout().lock();
    report.write(&mut out, args.json)?;
    Ok(exit_code(&report))
}

struct BriefInput {
    source: String,
    text: String,
}

fn read_input(args: &Args) -> std::result::Result<BriefInput, String> {
    if args.stdin {
        return read_stdin();
    }
    let path = args
        .path
        .as_deref()
        .ok_or_else(|| "missing brief path (or pass --stdin)".to_owned())?;
    read_file(path)
}

fn read_stdin() -> std::result::Result<BriefInput, String> {
    let mut text = String::new();
    io::stdin()
        .read_to_string(&mut text)
        .map_err(|error| format!("stdin: {error}"))?;
    Ok(BriefInput { source: "stdin".to_owned(), text })
}

fn read_file(path: &Path) -> std::result::Result<BriefInput, String> {
    let text = fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(BriefInput { source: path.display().to_string(), text })
}

fn exit_code(report: &Report) -> ExitCode {
    if report.ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

pub(crate) fn validate_brief(
    text: &str,
    source: &str,
    role_arg: RoleArg,
    inline_method: bool,
) -> Report {
    let role = resolve_role(text, role_arg);
    let findings = rules::validate(text, role, inline_method);
    Report::new(role, source.to_owned(), findings)
}

fn resolve_role(text: &str, role_arg: RoleArg) -> Role {
    match role_arg {
        RoleArg::Auto => infer_role(text),
        RoleArg::General => Role::General,
        RoleArg::Development => Role::Development,
        RoleArg::Refactor => Role::Refactor,
        RoleArg::BlindRead => Role::BlindRead,
    }
}

fn infer_role(text: &str) -> Role {
    if let Some(role) = leading_skill_name(text).and_then(role_from_skill) {
        return role;
    }
    if has_development_marker(text) {
        return Role::Development;
    }
    Role::General
}

fn leading_skill_name(text: &str) -> Option<&str> {
    let trimmed = text.trim_start_matches('\u{feff}').trim_start();
    let after_slash = trimmed.strip_prefix('/')?;
    let name = after_slash.split_whitespace().next()?;
    (!name.is_empty()).then_some(name)
}

fn role_from_skill(skill: &str) -> Option<Role> {
    if skill == "clean-code-test-readability" {
        return Some(Role::BlindRead);
    }
    if skill.ends_with("-refactoring") {
        return Some(Role::Refactor);
    }
    if skill.ends_with("-developer") || skill.contains("-developer-") {
        return Some(Role::Development);
    }
    None
}

fn has_development_marker(text: &str) -> bool {
    const MARKERS: &[&str] = &["**Test boundary**", "**Red**", "**Green**"];
    MARKERS.iter().any(|marker| text.contains(marker))
}
