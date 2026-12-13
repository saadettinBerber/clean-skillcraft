//! Render one skill. Its layers and final template share the same set of block includes.

use super::{Result, SkillSpec, read_text, split_skill};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};

pub(super) const MARKER: &str = "{{core}}";
const INCLUDE: &str = "{{include:";

pub(super) fn generate(root: &Path, skill: &SkillSpec) -> Result<String> {
    let mut renderer = Renderer::new(root);
    let combined = renderer.combine(skill)?;
    let (header, body) = renderer.render(skill.template, &combined)?;
    Ok(format!("---\n{header}\n---\n\n{}\n", body.trim()))
}

struct Renderer<'a> {
    root: &'a Path,
    included: HashSet<PathBuf>,
}

impl<'a> Renderer<'a> {
    fn new(root: &'a Path) -> Self {
        let included = HashSet::new();
        Self { root, included }
    }

    fn combine(&mut self, skill: &SkillSpec) -> Result<String> {
        let core = core_body(&self.root.join(skill.core))?;
        let mut layers = skill.layers.iter();
        layers.try_fold(core, |body, layer| self.append(body, layer))
    }

    fn append(&mut self, mut body: String, layer: &str) -> Result<String> {
        let (_, rules) = self.render(layer, "")?;
        append_rules(&mut body, &rules);
        Ok(body)
    }

    fn render(&mut self, template: &str, core: &str) -> Result<(String, String)> {
        let path = self.root.join(template);
        let text = read_text(&path)?;
        let (header, template) = Template::parse(&path, &text)?;
        Ok((header.to_owned(), self.fill(template, core)?))
    }

    fn fill(&mut self, template: Template<'_>, core: &str) -> Result<String> {
        let mut expanded = String::new();
        let tail = self.expand_includes(template, &mut expanded)?;
        expanded.push_str(tail);
        replace_core(&expanded, core, template.path)
    }

    fn expand_includes<'b>(
        &mut self,
        mut template: Template<'b>,
        output: &mut String,
    ) -> Result<&'b str> {
        while let Some(marker) = template.next_marker(output)? {
            template.body = self.include(output, marker)?;
        }
        Ok(template.body)
    }

    fn include<'b>(&mut self, output: &mut String, marker: Include<'b>) -> Result<&'b str> {
        match self.already_included(output, &marker) {
            true => Ok(marker.tail.strip_prefix("\n\n").unwrap_or(marker.tail)),
            false => self.write_fragment(output, marker),
        }
    }

    fn already_included(&mut self, output: &str, marker: &Include<'_>) -> bool {
        is_block(output, marker.tail) && !self.included.insert(PathBuf::from(marker.fragment))
    }

    fn write_fragment<'b>(&self, output: &mut String, marker: Include<'b>) -> Result<&'b str> {
        output.push_str(read_fragment(&self.root.join(marker.fragment))?.trim());
        Ok(marker.tail)
    }
}

#[derive(Clone, Copy)]
struct Template<'a> {
    path: &'a Path,
    body: &'a str,
}

struct Include<'a> {
    fragment: &'a str,
    tail: &'a str,
}

impl<'a> Template<'a> {
    fn parse(path: &'a Path, text: &'a str) -> Result<(&'a str, Self)> {
        let (header, body) = split_skill(text, path)?;
        Ok((header, Self { path, body }))
    }

    fn next_marker(&self, output: &mut String) -> Result<Option<Include<'a>>> {
        let marker = self.body.split_once(INCLUDE);
        let parsed = marker.map(|parts| self.parse_marker(output, parts));
        parsed.transpose()
    }

    fn parse_marker(
        &self,
        output: &mut String,
        (before, after): (&'a str, &'a str),
    ) -> Result<Include<'a>> {
        output.push_str(before);
        let (fragment, tail) = parse_include(after, self.path)?;
        Ok(Include { fragment, tail })
    }
}

fn is_block(before: &str, after: &str) -> bool {
    (before.is_empty() || before.ends_with("\n\n"))
        && (after.is_empty() || after.starts_with("\n\n"))
}

fn core_body(path: &Path) -> Result<String> {
    let text = read_text(path)?;
    let (_, body) = split_skill(&text, path)?;
    Ok(body.to_owned())
}

fn append_rules(body: &mut String, rules: &str) {
    if !rules.trim().is_empty() {
        body.push_str("\n\n");
        body.push_str(rules.trim());
    }
}

fn parse_include<'a>(text: &'a str, path: &Path) -> Result<(&'a str, &'a str)> {
    let unclosed = || format!("{}: unclosed {INCLUDE} marker", path.display());
    Ok(text.split_once("}}").ok_or_else(unclosed)?)
}

fn read_fragment(path: &Path) -> Result<String> {
    let fragment = read_text(path)?;
    validate_fragment(&fragment, path)?;
    Ok(fragment)
}

fn validate_fragment(fragment: &str, path: &Path) -> Result<()> {
    if fragment.contains(INCLUDE) || fragment.contains(MARKER) {
        return Err(invalid_fragment(path).into());
    }
    Ok(())
}

fn invalid_fragment(path: &Path) -> String {
    let path = path.display();
    format!("{path}: a fragment must not contain {INCLUDE} or {MARKER}")
}

fn replace_core(body: &str, core: &str, path: &Path) -> Result<String> {
    if body.matches(MARKER).count() != 1 {
        return Err(format!("{}: expected exactly one {MARKER} marker", path.display()).into());
    }
    Ok(body.replacen(MARKER, core, 1))
}
