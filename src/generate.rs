//! Embed complete source instructions in standalone skills.

mod catalog;
mod output;
mod render;

use crate::Result;
use catalog::SKILLS;
use clap::Args as ClapArgs;
use output::Mode;
use render::generate;
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

struct SkillSpec {
    core: &'static str,
    layers: &'static [&'static str],
    template: &'static str,
    output: &'static str,
}

#[derive(ClapArgs)]
pub struct Args {
    /// clean-skillcraft source checkout.
    #[arg(long, default_value = ".")]
    source: PathBuf,
    /// Fail if the generated skill is missing or stale, without writing.
    #[arg(long)]
    check: bool,
}

pub fn run(args: Args) -> Result<()> {
    let mode = if args.check { Mode::Check } else { Mode::Write };
    let mut output = io::stdout().lock();
    process(&args.source, mode, &mut output)
}

fn process(root: &Path, mode: Mode, output: &mut impl Write) -> Result<()> {
    for skill in SKILLS {
        writeln!(output, "{}", status(root, skill, mode)?)?;
    }
    Ok(())
}

fn status(root: &Path, skill: &SkillSpec, mode: Mode) -> Result<String> {
    if update(root, skill, mode)? {
        return Ok(format!("Generated {}", skill.output));
    }
    Ok(format!("{} is up to date", skill.output))
}

pub fn check_all(source: &Path) -> Result<()> {
    for skill in SKILLS {
        update(source, skill, Mode::Check)?;
    }
    Ok(())
}

fn update(root: &Path, skill: &SkillSpec, mode: Mode) -> Result<bool> {
    let generated = generate(root, skill)?;
    mode.update(&root.join(skill.output), &generated)
}

fn normalize(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

pub(crate) fn read_text(path: &Path) -> Result<String> {
    let text = fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(normalize(&text))
}

pub(crate) fn split_skill<'a>(text: &'a str, path: &Path) -> Result<(&'a str, &'a str)> {
    let missing = || format!("{}: missing or unclosed frontmatter", path.display());
    let (header, body) = sections(text).ok_or_else(missing)?;
    validate_sections(header, body, path)?;
    Ok((header, body.trim()))
}

fn sections(text: &str) -> Option<(&str, &str)> {
    text.strip_prefix("---\n")?.split_once("\n---\n")
}

fn validate_sections(header: &str, body: &str, path: &Path) -> Result<()> {
    if header.trim().is_empty() || body.trim().is_empty() {
        return Err(format!("{}: frontmatter and body must be nonempty", path.display()).into());
    }
    Ok(())
}

#[cfg(test)]
mod architecture;

#[cfg(test)]
mod tests;
