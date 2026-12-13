//! Embed complete source instructions in standalone skills.

use std::collections::HashSet;
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use clap::Args as ClapArgs;
use tempfile::NamedTempFile;

use crate::Result;

struct SkillSpec {
    core: &'static str,
    layers: &'static [&'static str],
    template: &'static str,
    output: &'static str,
}

const PRODUCTION_TEMPLATE: &str = "skills/templates/clean-code-production-refactoring.template.md";
const TEST_REFACTOR_TEMPLATE: &str = "skills/templates/clean-code-test-refactoring.template.md";
const REFACTOR_TEMPLATE: &str = "skills/templates/clean-code-refactoring.template.md";
const DEVELOPMENT_LAYERS: &[&str] = &[
    "skills/templates/clean-code-tests.template.md",
    "skills/templates/clean-code-coding.template.md",
    PRODUCTION_TEMPLATE,
    TEST_REFACTOR_TEMPLATE,
    REFACTOR_TEMPLATE,
];

const SKILLS: [SkillSpec; 33] = [
    SkillSpec {
        core: "skills/codebase-research/SKILL.md",
        layers: &[],
        template: "skills/templates/thinking-before-coding.template.md",
        output: "skills/thinking-before-coding/SKILL.md",
    },
    SkillSpec {
        core: "skills/cores/clean-code-principles.md",
        layers: &[],
        template: "skills/templates/clean-code-principles.template.md",
        output: "skills/clean-code-principles/SKILL.md",
    },
    SkillSpec {
        core: "skills/clean-code-principles/SKILL.md",
        layers: &[],
        template: "skills/templates/clean-code-formatting.template.md",
        output: "skills/clean-code-formatting/SKILL.md",
    },
    SkillSpec {
        core: "skills/clean-code-formatting/SKILL.md",
        layers: &[],
        template: "skills/templates/clean-code-test-readability.template.md",
        output: "skills/clean-code-test-readability/SKILL.md",
    },
    SkillSpec {
        core: "skills/clean-code-formatting/SKILL.md",
        layers: &[],
        template: "skills/templates/clean-code-tests.template.md",
        output: "skills/clean-code-tests/SKILL.md",
    },
    SkillSpec {
        core: "skills/clean-code-formatting/SKILL.md",
        layers: &[],
        template: "skills/templates/clean-code-coding.template.md",
        output: "skills/clean-code-coding/SKILL.md",
    },
    SkillSpec {
        core: "skills/clean-code-formatting/SKILL.md",
        layers: &[],
        template: PRODUCTION_TEMPLATE,
        output: "skills/clean-code-production-refactoring/SKILL.md",
    },
    SkillSpec {
        core: "skills/clean-code-formatting/SKILL.md",
        layers: &[],
        template: TEST_REFACTOR_TEMPLATE,
        output: "skills/clean-code-test-refactoring/SKILL.md",
    },
    SkillSpec {
        core: "skills/clean-code-formatting/SKILL.md",
        layers: &[PRODUCTION_TEMPLATE, TEST_REFACTOR_TEMPLATE],
        template: REFACTOR_TEMPLATE,
        output: "skills/clean-code-refactoring/SKILL.md",
    },
    SkillSpec {
        core: "skills/thinking-before-coding/SKILL.md",
        layers: &[],
        template: "skills/templates/java-thinking-before-coding.template.md",
        output: "skills/java-thinking-before-coding/SKILL.md",
    },
    SkillSpec {
        core: "skills/java-thinking-before-coding/SKILL.md",
        layers: &[],
        template: "skills/templates/java-planner.template.md",
        output: "skills/java-planner/SKILL.md",
    },
    SkillSpec {
        core: "skills/clean-code-refactoring/SKILL.md",
        layers: &[],
        template: "skills/templates/java-refactoring.template.md",
        output: "skills/java-refactoring/SKILL.md",
    },
    SkillSpec {
        core: "skills/clean-code-formatting/SKILL.md",
        layers: DEVELOPMENT_LAYERS,
        template: "skills/templates/java-developer.template.md",
        output: "skills/java-developer/SKILL.md",
    },
    SkillSpec {
        core: "skills/cores/plan-review.md",
        layers: &[],
        template: "skills/templates/java-plan-review.template.md",
        output: "skills/java-plan-review/SKILL.md",
    },
    SkillSpec {
        core: "skills/cores/orchestrator.md",
        layers: &[],
        template: "skills/templates/java-orchestrator.template.md",
        output: "skills/java-orchestrator/SKILL.md",
    },
    SkillSpec {
        core: "skills/cores/next-step.md",
        layers: &[],
        template: "skills/templates/java-next-step.template.md",
        output: "skills/java-next-step/SKILL.md",
    },
    SkillSpec {
        core: "skills/thinking-before-coding/SKILL.md",
        layers: &[],
        template: "skills/templates/rust-thinking-before-coding.template.md",
        output: "skills/rust-thinking-before-coding/SKILL.md",
    },
    SkillSpec {
        core: "skills/rust-thinking-before-coding/SKILL.md",
        layers: &[],
        template: "skills/templates/rust-planner.template.md",
        output: "skills/rust-planner/SKILL.md",
    },
    SkillSpec {
        core: "skills/clean-code-refactoring/SKILL.md",
        layers: &[],
        template: "skills/templates/rust-refactoring.template.md",
        output: "skills/rust-refactoring/SKILL.md",
    },
    SkillSpec {
        core: "skills/clean-code-formatting/SKILL.md",
        layers: DEVELOPMENT_LAYERS,
        template: "skills/templates/rust-developer.template.md",
        output: "skills/rust-developer/SKILL.md",
    },
    SkillSpec {
        core: "skills/cores/plan-review.md",
        layers: &[],
        template: "skills/templates/rust-plan-review.template.md",
        output: "skills/rust-plan-review/SKILL.md",
    },
    SkillSpec {
        core: "skills/cores/orchestrator.md",
        layers: &[],
        template: "skills/templates/rust-orchestrator.template.md",
        output: "skills/rust-orchestrator/SKILL.md",
    },
    SkillSpec {
        core: "skills/cores/next-step.md",
        layers: &[],
        template: "skills/templates/rust-next-step.template.md",
        output: "skills/rust-next-step/SKILL.md",
    },
    SkillSpec {
        core: "skills/cores/skill-design.md",
        layers: &[],
        template: "skills/templates/skill-crafting.template.md",
        output: "skills/skill-crafting/SKILL.md",
    },
    SkillSpec {
        core: "skills/simple/SKILL.md",
        layers: &[],
        template: "skills/templates/readable.template.md",
        output: "skills/readable/SKILL.md",
    },
    SkillSpec {
        core: "skills/readable/SKILL.md",
        layers: &[],
        template: "skills/templates/basic-make-notes.template.md",
        output: "skills/basic-make-notes/SKILL.md",
    },
    SkillSpec {
        core: "skills/simple/SKILL.md",
        layers: &[],
        template: "skills/templates/turkish-writing.template.md",
        output: "skills/turkish-writing/SKILL.md",
    },
    SkillSpec {
        core: "skills/simple/SKILL.md",
        layers: &[],
        template: "skills/templates/markdown-page.template.md",
        output: "skills/markdown-page/SKILL.md",
    },
    SkillSpec {
        core: "skills/markdown-page/SKILL.md",
        layers: &["skills/templates/turkish-writing.template.md"],
        template: "skills/templates/generate-markdown.template.md",
        output: "skills/generate-markdown/SKILL.md",
    },
    SkillSpec {
        core: "skills/generate-markdown/SKILL.md",
        layers: &[],
        template: "skills/templates/generate-markdown-with-review.template.md",
        output: "skills/generate-markdown-with-review/SKILL.md",
    },
    SkillSpec {
        core: "skills/simple/SKILL.md",
        layers: &[],
        template: "skills/templates/visual-verification.template.md",
        output: "skills/visual-verification/SKILL.md",
    },
    SkillSpec {
        core: "skills/generate-markdown-with-review/SKILL.md",
        layers: &[],
        template: "skills/templates/verified-notes.template.md",
        output: "skills/verified-notes/SKILL.md",
    },
    SkillSpec {
        core: "skills/simple/SKILL.md",
        layers: &[],
        template: "skills/templates/verified-notes-reviewer.template.md",
        output: "skills/verified-notes-reviewer/SKILL.md",
    },
];

const MARKER: &str = "{{core}}";
const INCLUDE: &str = "{{include:";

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
    for skill in &SKILLS {
        match update(&args.source, skill, args.check)? {
            true => println!("Generated {}", skill.output),
            false => println!("{} is up to date", skill.output),
        }
    }
    Ok(())
}

pub fn check_all(source: &Path) -> Result<()> {
    for skill in &SKILLS {
        update(source, skill, true)?;
    }
    Ok(())
}

fn normalize(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

fn read_text(path: &Path) -> Result<String> {
    let text = fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(normalize(&text))
}

pub(crate) fn split_skill<'a>(text: &'a str, path: &Path) -> Result<(&'a str, &'a str)> {
    let (header, body) = text
        .strip_prefix("---\n")
        .and_then(|text| text.split_once("\n---\n"))
        .ok_or_else(|| format!("{}: missing or unclosed frontmatter", path.display()))?;
    if header.trim().is_empty() || body.trim().is_empty() {
        return Err(format!("{}: frontmatter and body must be nonempty", path.display()).into());
    }
    Ok((header, body.trim()))
}

fn generate(root: &Path, skill: &SkillSpec) -> Result<String> {
    let core_path = root.join(skill.core);
    let core = read_text(&core_path)?;
    let (_, core_body) = split_skill(&core, &core_path)?;
    let mut combined = core_body.to_owned();
    let mut renderer = Renderer {
        root,
        included: HashSet::new(),
    };
    for layer in skill.layers {
        let (_, rules) = renderer.render(layer, "")?;
        if !rules.trim().is_empty() {
            combined.push_str("\n\n");
            combined.push_str(rules.trim());
        }
    }
    let (header, body) = renderer.render(skill.template, &combined)?;
    Ok(format!("---\n{header}\n---\n\n{}\n", body.trim()))
}

struct Renderer<'a> {
    root: &'a Path,
    included: HashSet<PathBuf>,
}

impl Renderer<'_> {
    fn render(&mut self, template: &str, core: &str) -> Result<(String, String)> {
        let path = self.root.join(template);
        let text = read_text(&path)?;
        let (header, body) = split_skill(&text, &path)?;
        let expanded = self.expand_includes(body, &path)?;
        Ok((header.to_owned(), replace_core(&expanded, core, &path)?))
    }

    /// Emit a shared rules block at its first use across one output's layers.
    fn expand_includes(&mut self, body: &str, path: &Path) -> Result<String> {
        let mut expanded = String::new();
        let mut rest = body;
        while let Some((before, after)) = rest.split_once(INCLUDE) {
            expanded.push_str(before);
            let (fragment, tail) = after
                .split_once("}}")
                .ok_or_else(|| format!("{}: unclosed {INCLUDE} marker", path.display()))?;
            let block = (expanded.is_empty() || expanded.ends_with("\n\n"))
                && (tail.is_empty() || tail.starts_with("\n\n"));
            if block && !self.included.insert(PathBuf::from(fragment)) {
                rest = tail.strip_prefix("\n\n").unwrap_or(tail);
                continue;
            }
            expanded.push_str(read_fragment(&self.root.join(fragment))?.trim());
            rest = tail;
        }
        expanded.push_str(rest);
        Ok(expanded)
    }
}

fn read_fragment(path: &Path) -> Result<String> {
    let fragment = read_text(path)?;
    if fragment.contains(INCLUDE) || fragment.contains(MARKER) {
        return Err(format!(
            "{}: a fragment must not contain {INCLUDE} or {MARKER}",
            path.display()
        )
        .into());
    }
    Ok(fragment)
}

fn replace_core(body: &str, core: &str, path: &Path) -> Result<String> {
    if body.matches(MARKER).count() != 1 {
        return Err(format!("{}: expected exactly one {MARKER} marker", path.display()).into());
    }
    Ok(body.replacen(MARKER, core, 1))
}

fn update(root: &Path, skill: &SkillSpec, check: bool) -> Result<bool> {
    let generated = generate(root, skill)?;
    let output = root.join(skill.output);
    let current = match fs::read_to_string(&output) {
        Ok(text) => Some(text),
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        Err(error) => return Err(format!("{}: {error}", output.display()).into()),
    };
    if current.as_deref().map(normalize).as_deref() == Some(&generated) {
        return Ok(false);
    }
    if check {
        return Err(format!(
            "{} is missing or stale; run cargo run --locked -- generate",
            output.display()
        )
        .into());
    }
    let parent = output.parent().expect("output has a parent directory");
    fs::create_dir_all(parent)?;
    let mut temporary = NamedTempFile::new_in(parent)?;
    if output.exists() {
        temporary
            .as_file()
            .set_permissions(fs::metadata(&output)?.permissions())?;
    }
    temporary.write_all(generated.as_bytes())?;
    temporary.persist(&output)?;
    Ok(true)
}

#[cfg(test)]
mod architecture;

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::{TempDir, tempdir};

    const RESEARCH: &SkillSpec = &SKILLS[0];
    const PRINCIPLES: &SkillSpec = &SKILLS[1];
    const FORMATTING: &SkillSpec = &SKILLS[2];
    const READABILITY: &SkillSpec = &SKILLS[3];
    const TESTS: &SkillSpec = &SKILLS[4];
    const CODING: &SkillSpec = &SKILLS[5];
    const PRODUCTION_REFACTORING: &SkillSpec = &SKILLS[6];
    const TEST_REFACTORING: &SkillSpec = &SKILLS[7];
    const REFACTORING: &SkillSpec = &SKILLS[8];
    const JAVA_THINKING: &SkillSpec = &SKILLS[9];
    const JAVA_PLANNER: &SkillSpec = &SKILLS[10];
    const JAVA_REFACTORING: &SkillSpec = &SKILLS[11];
    const JAVA_DEVELOPER: &SkillSpec = &SKILLS[12];
    const JAVA_PLAN_REVIEW: &SkillSpec = &SKILLS[13];
    const JAVA_ORCHESTRATOR: &SkillSpec = &SKILLS[14];
    const JAVA_NEXT_STEP: &SkillSpec = &SKILLS[15];
    const RUST_REFACTORING: &SkillSpec = &SKILLS[18];
    const RUST_DEVELOPER: &SkillSpec = &SKILLS[19];
    const CRAFTING: &SkillSpec = &SKILLS[23];
    const CORE: &str = RESEARCH.core;
    const TEMPLATE: &str = RESEARCH.template;
    const OUTPUT: &str = RESEARCH.output;
    const CORE_TEXT: &str = "---\nname: codebase-research\ndescription: Research code.\n---\n\n## Research\n\nFollow callers.\n\n```text\n---\nexample\n```\n";
    const TEMPLATE_TEXT: &str = "---\nname: thinking-before-coding\ndescription: Think before coding.\n---\n\n# Think before coding\n\n{{core}}\n\n## Plan\n\nDefine success.\n";
    const PRINCIPLES_CORE_TEXT: &str = "---\nname: principles-core\n---\n\n## Principles\n";
    const PRINCIPLES_TEMPLATE_TEXT: &str = "---\nname: clean-code-principles\ndescription: Keep code clear.\n---\n\n{{core}}\n\nGive each part a clear responsibility.\n";
    const FORMATTING_TEMPLATE_TEXT: &str = "---\nname: clean-code-formatting\ndescription: Format clear code.\n---\n\n{{core}}\n\n## Formatting\n\nKeep related code close.\n";
    const READABILITY_TEMPLATE_TEXT: &str = "---\nname: clean-code-test-readability\ndescription: Review test readability.\n---\n\n{{core}}\n\n## Readability\n\nExplain behavior through tests.\n";
    const TESTS_TEMPLATE_TEXT: &str = "---\nname: clean-code-tests\ndescription: Write clear tests.\n---\n\n{{core}}\n\n## Tests\n\nTest observable behavior.\n";
    const CODING_TEMPLATE_TEXT: &str = "---\nname: clean-code-coding\ndescription: Write clear code.\n---\n\n{{core}}\n\n## Coding\n\nMake behavior visible.\n";
    const PRODUCTION_TEMPLATE_TEXT: &str = "---\nname: clean-code-production-refactoring\ndescription: Refactor code.\n---\n\n{{core}}\n\n## Production\n\nKeep tests fixed.\n";
    const TEST_REFACTOR_TEMPLATE_TEXT: &str = "---\nname: clean-code-test-refactoring\ndescription: Refactor tests.\n---\n\n{{core}}\n\n## Test refactor\n\nKeep production fixed.\n";
    const REFACTORING_TEMPLATE_TEXT: &str = "---\nname: clean-code-refactoring\ndescription: Simplify code and tests.\n---\n\n{{core}}\n\n## Refactoring\n\nPreserve behavior.\n";
    const JAVA_THINKING_TEMPLATE_TEXT: &str = "---\nname: java-thinking-before-coding\ndescription: Research a Java change.\n---\n\n{{core}}\n\n## Java research\n\nRead the concerns bank.\n";
    const JAVA_PLANNER_TEMPLATE_TEXT: &str = "---\nname: java-planner\ndescription: Plan a Java change.\n---\n\n{{core}}\n\n## Java plan\n\nWrite decision.md.\n";
    const JAVA_REFACTORING_TEMPLATE_TEXT: &str = "---\nname: java-refactoring\ndescription: Refactor Java code.\n---\n\n{{core}}\n\n## Java checklist\n\nCheck variables, functions, classes and logic.\n";
    const JAVA_DEVELOPER_TEMPLATE_TEXT: &str = "---\nname: java-developer\ndescription: Develop Java in small journeys.\n---\n\n## Workflow\n\nTest, code, refactor, verify.\n\n{{core}}\n";
    const PLAN_REVIEW_CORE_TEXT: &str = "---\nname: plan-review-core\ndescription: Review a plan.\n---\n\n## Review\n\nUse one lens per agent.\n";
    const JAVA_PLAN_REVIEW_TEMPLATE_TEXT: &str = "---\nname: java-plan-review\ndescription: Review a Java plan.\n---\n\n# Review a Java plan\n\n{{core}}\n";
    const ORCHESTRATOR_CORE_TEXT: &str = "---\nname: orchestrator-core\ndescription: Orchestrate a change.\n---\n\n## Orchestrate\n\nVerify before merging.\n";
    const JAVA_ORCHESTRATOR_TEMPLATE_TEXT: &str = "---\nname: java-orchestrator\ndescription: Orchestrate a Java change.\n---\n\n# Orchestrate a Java change\n\n{{core}}\n";
    const NEXT_STEP_CORE_TEXT: &str = "---\nname: next-step-core\ndescription: Name the next step.\n---\n\n## Next step\n\nRead the traces.\n";
    const JAVA_NEXT_STEP_TEMPLATE_TEXT: &str = "---\nname: java-next-step\ndescription: Name the next Java step.\ndisable-model-invocation: true\n---\n\n# Java next step\n\n{{core}}\n";

    const DESIGN_CORE_TEXT: &str = "---\nname: skill-design\ndescription: Design a skill.\n---\n\nChoose one responsibility.\n";
    const CRAFTING_TEMPLATE_TEXT: &str = "---\nname: skill-crafting\ndescription: Craft a skill.\n---\n\n{{core}}\n\nRegister the decorator.\n";

    const FIXTURE_SOURCES: &[(&str, &str)] = &[
        (CORE, CORE_TEXT),
        (TEMPLATE, TEMPLATE_TEXT),
        (PRINCIPLES.core, PRINCIPLES_CORE_TEXT),
        (PRINCIPLES.template, PRINCIPLES_TEMPLATE_TEXT),
        (FORMATTING.template, FORMATTING_TEMPLATE_TEXT),
        (READABILITY.template, READABILITY_TEMPLATE_TEXT),
        (TESTS.template, TESTS_TEMPLATE_TEXT),
        (CODING.template, CODING_TEMPLATE_TEXT),
        (PRODUCTION_REFACTORING.template, PRODUCTION_TEMPLATE_TEXT),
        (TEST_REFACTORING.template, TEST_REFACTOR_TEMPLATE_TEXT),
        (REFACTORING.template, REFACTORING_TEMPLATE_TEXT),
        (JAVA_THINKING.template, JAVA_THINKING_TEMPLATE_TEXT),
        (JAVA_PLANNER.template, JAVA_PLANNER_TEMPLATE_TEXT),
        (JAVA_REFACTORING.template, JAVA_REFACTORING_TEMPLATE_TEXT),
        (JAVA_DEVELOPER.template, JAVA_DEVELOPER_TEMPLATE_TEXT),
        (JAVA_PLAN_REVIEW.core, PLAN_REVIEW_CORE_TEXT),
        (JAVA_PLAN_REVIEW.template, JAVA_PLAN_REVIEW_TEMPLATE_TEXT),
        (JAVA_ORCHESTRATOR.core, ORCHESTRATOR_CORE_TEXT),
        (JAVA_ORCHESTRATOR.template, JAVA_ORCHESTRATOR_TEMPLATE_TEXT),
        (JAVA_NEXT_STEP.core, NEXT_STEP_CORE_TEXT),
        (JAVA_NEXT_STEP.template, JAVA_NEXT_STEP_TEMPLATE_TEXT),
        (CRAFTING.core, DESIGN_CORE_TEXT),
        (CRAFTING.template, CRAFTING_TEMPLATE_TEXT),
        (
            "skills/simple/SKILL.md",
            "---\nname: simple\n---\n\nWrite clearly.\n",
        ),
    ];

    const DEVELOPMENT: &[&SkillSpec] = &[
        FORMATTING,
        READABILITY,
        TESTS,
        CODING,
        PRODUCTION_REFACTORING,
        TEST_REFACTORING,
        REFACTORING,
        JAVA_REFACTORING,
        JAVA_DEVELOPER,
        RUST_REFACTORING,
        RUST_DEVELOPER,
    ];

    fn fixture() -> TempDir {
        let directory = tempdir().unwrap();
        let root = directory.path();
        for (relative, content) in FIXTURE_SOURCES {
            write(root, relative, content);
        }
        for skill in &SKILLS[24..] {
            let name = skill.output.split('/').nth(1).unwrap();
            let template = format!("---\nname: {name}\n---\n\n{MARKER}\n\nApply {name}.\n");
            write(root, skill.template, &template);
        }
        for (java, rust) in SKILLS[9..16].iter().zip(&SKILLS[16..23]) {
            let text = fs::read_to_string(root.join(java.template)).unwrap();
            write(
                root,
                rust.template,
                &text.replace("Java", "Rust").replace("java-", "rust-"),
            );
        }
        directory
    }

    fn generated_fixture() -> TempDir {
        let directory = fixture();
        for skill in &SKILLS {
            assert!(update(directory.path(), skill, false).unwrap());
        }
        directory
    }

    fn output(root: &Path, skill: &SkillSpec) -> String {
        fs::read_to_string(root.join(skill.output)).unwrap()
    }

    fn refresh_stale(root: &Path, skill: &SkillSpec) -> String {
        let before = output(root, skill);
        assert!(update(root, skill, true).is_err(), "{}", skill.output);
        assert_eq!(output(root, skill), before);
        assert!(update(root, skill, false).unwrap());
        output(root, skill)
    }

    fn write(root: &Path, relative: &str, content: &str) {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    #[test]
    fn embeds_the_complete_core_body_once_and_preserves_template_metadata() {
        let directory = fixture();
        let generated = generate(directory.path(), RESEARCH).unwrap();
        let (header, body) = split_skill(&generated, Path::new(OUTPUT)).unwrap();
        let (_, core_body) = split_skill(CORE_TEXT, Path::new(CORE)).unwrap();
        assert_eq!(
            header,
            split_skill(TEMPLATE_TEXT, Path::new(TEMPLATE)).unwrap().0
        );
        assert_eq!(
            body,
            format!("# Think before coding\n\n{core_body}\n\n## Plan\n\nDefine success.")
        );
    }

    #[test]
    fn check_detects_missing_and_stale_outputs_without_writing() {
        let directory = fixture();
        let root = directory.path();
        assert!(update(root, RESEARCH, true).is_err());
        assert!(!root.join(OUTPUT).exists());
        assert!(update(root, RESEARCH, false).unwrap());
        let old_output = fs::read(root.join(OUTPUT)).unwrap();
        fs::write(
            root.join(CORE),
            CORE_TEXT.replace("Follow callers.", "Trace runtime wiring."),
        )
        .unwrap();
        assert!(update(root, RESEARCH, true).is_err());
        assert_eq!(fs::read(root.join(OUTPUT)).unwrap(), old_output);
        assert!(update(root, RESEARCH, false).unwrap());
        assert!(
            fs::read_to_string(root.join(OUTPUT))
                .unwrap()
                .contains("Trace runtime wiring.")
        );
        assert!(!update(root, RESEARCH, true).unwrap());
    }

    #[test]
    fn generation_is_idempotent_and_normalizes_input_line_endings() {
        let directory = fixture();
        let root = directory.path();
        fs::write(root.join(CORE), CORE_TEXT.replace('\n', "\r\n")).unwrap();
        fs::write(root.join(TEMPLATE), TEMPLATE_TEXT.replace('\n', "\r\n")).unwrap();
        assert!(update(root, RESEARCH, false).unwrap());
        let output = fs::read_to_string(root.join(OUTPUT)).unwrap();
        assert!(!output.contains('\r'));
        let crlf = output.replace('\n', "\r\n");
        fs::write(root.join(OUTPUT), &crlf).unwrap();
        assert!(!update(root, RESEARCH, false).unwrap());
        assert!(!update(root, RESEARCH, true).unwrap());
        assert_eq!(fs::read_to_string(root.join(OUTPUT)).unwrap(), crlf);
    }

    #[test]
    fn invalid_inputs_preserve_the_existing_output() {
        let directory = fixture();
        let root = directory.path();
        update(root, RESEARCH, false).unwrap();
        let previous = fs::read(root.join(OUTPUT)).unwrap();
        for invalid in [
            "",
            "Missing header",
            "---\nname: core",
            "---\n\n---\nBody",
            "---\nname: core\n---\n ",
        ] {
            fs::write(root.join(CORE), invalid).unwrap();
            assert!(update(root, RESEARCH, false).is_err());
            assert_eq!(fs::read(root.join(OUTPUT)).unwrap(), previous);
        }
        fs::remove_file(root.join(CORE)).unwrap();
        assert!(update(root, RESEARCH, false).is_err());
        fs::write(root.join(CORE), CORE_TEXT).unwrap();
        for marker in ["", "{{core}}\n{{core}}"] {
            fs::write(root.join(TEMPLATE), TEMPLATE_TEXT.replace(MARKER, marker)).unwrap();
            assert!(update(root, RESEARCH, false).is_err());
            assert_eq!(fs::read(root.join(OUTPUT)).unwrap(), previous);
        }
    }

    #[test]
    fn each_skill_uses_its_own_source_and_checks_without_writing() {
        let directory = fixture();
        let root = directory.path();
        assert!(update(root, TESTS, true).is_err());
        assert!(!root.join(TESTS.output).exists());
        for skill in [PRINCIPLES, FORMATTING, TESTS, CODING] {
            assert!(update(root, skill, false).unwrap());
        }
        assert_eq!(
            output(root, TESTS),
            "---\nname: clean-code-tests\ndescription: Write clear tests.\n---\n\n## Principles\n\nGive each part a clear responsibility.\n\n## Formatting\n\nKeep related code close.\n\n## Tests\n\nTest observable behavior.\n"
        );
        assert_eq!(
            output(root, CODING),
            "---\nname: clean-code-coding\ndescription: Write clear code.\n---\n\n## Principles\n\nGive each part a clear responsibility.\n\n## Formatting\n\nKeep related code close.\n\n## Coding\n\nMake behavior visible.\n"
        );
    }

    #[test]
    fn test_writing_changes_leave_coding_and_test_refactoring_current() {
        let directory = generated_fixture();
        let root = directory.path();
        let text =
            TESTS_TEMPLATE_TEXT.replace("Test observable behavior.", "Keep tests independent.");
        write(root, TESTS.template, &text);
        assert!(refresh_stale(root, TESTS).contains("Keep tests independent."));
        for skill in [CODING, TEST_REFACTORING, REFACTORING] {
            assert!(!update(root, skill, true).unwrap());
        }
    }

    #[test]
    fn principles_and_formatting_reach_all_development_skills() {
        let directory = generated_fixture();
        let root = directory.path();
        let research = output(root, RESEARCH);
        for (owner, source, old, new) in [
            (
                PRINCIPLES,
                PRINCIPLES.core,
                "## Principles",
                "## Design principles",
            ),
            (
                PRINCIPLES,
                PRINCIPLES.template,
                "Give each part a clear responsibility.",
                "Keep responsibilities focused.",
            ),
            (
                FORMATTING,
                FORMATTING.template,
                "Keep related code close.",
                "Put callers above their helpers.",
            ),
        ] {
            revise_source(root, owner, source, (old, new));
            assert!(!update(root, RESEARCH, true).unwrap());
            assert_eq!(output(root, RESEARCH), research);
        }
    }

    fn revise_source(root: &Path, owner: &SkillSpec, source: &str, (old, new): (&str, &str)) {
        let outputs: Vec<_> = SKILLS.iter().map(|skill| output(root, skill)).collect();
        let text = fs::read_to_string(root.join(source)).unwrap();
        write(root, source, &text.replace(old, new));
        assert!(update(root, owner, true).is_err());
        for (skill, previous) in SKILLS.iter().zip(outputs) {
            assert_eq!(output(root, skill), previous);
        }
        if owner.output == PRINCIPLES.output {
            let generated = refresh_stale(root, PRINCIPLES);
            assert!(generated.contains(new));
        }
        for skill in DEVELOPMENT {
            let generated = refresh_stale(root, skill);
            assert!(generated.contains(new));
            assert!(!generated.contains(old));
        }
        for skill in &SKILLS {
            assert!(!update(root, skill, true).unwrap());
        }
    }

    #[test]
    fn readability_review_is_standalone_and_does_not_change_development_skills() {
        let directory = generated_fixture();
        let root = directory.path();
        let old = "Explain behavior through tests.";
        let new = "Keep scenario conditions visible.";
        assert_eq!(
            READABILITY.output,
            "skills/clean-code-test-readability/SKILL.md"
        );
        assert_eq!(output(root, READABILITY).matches(old).count(), 1);
        let revised = READABILITY_TEMPLATE_TEXT.replace(old, new);
        write(root, READABILITY.template, &revised);
        let generated = refresh_stale(root, READABILITY);
        assert!(generated.contains(new));
        for skill in &SKILLS {
            assert!(!output(root, skill).contains(old));
            assert!(!update(root, skill, true).unwrap());
        }
    }

    #[test]
    fn combines_development_layers_once_in_order() {
        let directory = generated_fixture();
        let root = directory.path();
        let generated = output(root, JAVA_DEVELOPER);
        let (_, body) = split_skill(&generated, Path::new(JAVA_DEVELOPER.output)).unwrap();
        assert_eq!(
            body,
            "## Workflow\n\nTest, code, refactor, verify.\n\n## Principles\n\nGive each part a clear responsibility.\n\n## Formatting\n\nKeep related code close.\n\n## Tests\n\nTest observable behavior.\n\n## Coding\n\nMake behavior visible.\n\n## Production\n\nKeep tests fixed.\n\n## Test refactor\n\nKeep production fixed.\n\n## Refactoring\n\nPreserve behavior."
        );
    }

    #[test]
    fn developer_skills_track_each_layer_without_writing_on_check() {
        for layer in DEVELOPMENT_LAYERS {
            let directory = generated_fixture();
            let root = directory.path();
            let original = fs::read_to_string(root.join(layer)).unwrap();
            write(root, layer, &format!("{original}\nA revised layer rule.\n"));
            for skill in [JAVA_DEVELOPER, RUST_DEVELOPER] {
                let generated = refresh_stale(root, skill);
                assert_eq!(generated.matches("A revised layer rule.").count(), 1);
            }
        }
    }

    #[test]
    fn invalid_layers_preserve_the_existing_combined_output() {
        let directory = fixture();
        let root = directory.path();
        for skill in &SKILLS {
            update(root, skill, false).unwrap();
        }
        let output = fs::read(root.join(JAVA_DEVELOPER.output)).unwrap();
        for invalid in [
            "missing frontmatter".to_owned(),
            TESTS_TEMPLATE_TEXT.replace(MARKER, ""),
            TESTS_TEMPLATE_TEXT.replace(MARKER, "{{core}}\n{{core}}"),
        ] {
            fs::write(root.join(TESTS.template), invalid).unwrap();
            assert!(update(root, JAVA_DEVELOPER, false).is_err());
            assert_eq!(fs::read(root.join(JAVA_DEVELOPER.output)).unwrap(), output);
        }
        fs::remove_file(root.join(TESTS.template)).unwrap();
        assert!(update(root, JAVA_DEVELOPER, false).is_err());
        assert_eq!(fs::read(root.join(JAVA_DEVELOPER.output)).unwrap(), output);
    }

    #[test]
    fn java_planner_extends_java_thinking() {
        let directory = generated_fixture();
        let root = directory.path();
        let generated = output(root, JAVA_PLANNER);
        let (_, body) = split_skill(&generated, Path::new(JAVA_PLANNER.output)).unwrap();
        assert_eq!(
            body,
            "# Think before coding\n\n## Research\n\nFollow callers.\n\n```text\n---\nexample\n```\n\n## Plan\n\nDefine success.\n\n## Java research\n\nRead the concerns bank.\n\n## Java plan\n\nWrite decision.md."
        );
    }

    #[test]
    fn research_changes_reach_planning_and_leave_development_untouched() {
        let directory = generated_fixture();
        let root = directory.path();
        let before: Vec<_> = DEVELOPMENT
            .iter()
            .map(|skill| output(root, skill))
            .collect();
        let revised = CORE_TEXT.replace("Follow callers.", "Trace runtime wiring.");
        write(root, CORE, &revised);
        for skill in [RESEARCH, JAVA_THINKING, JAVA_PLANNER] {
            let generated = refresh_stale(root, skill);
            assert!(generated.contains("Trace runtime wiring."));
            assert!(!generated.contains("Follow callers."));
        }
        for (skill, previous) in DEVELOPMENT.iter().zip(before) {
            assert!(!update(root, skill, true).unwrap());
            assert_eq!(output(root, skill), previous);
        }
    }

    #[test]
    fn java_refactoring_appends_its_checklist_to_clean_code_refactoring() {
        let directory = fixture();
        let root = directory.path();
        for skill in &SKILLS {
            update(root, skill, false).unwrap();
        }
        let generated = fs::read_to_string(root.join(JAVA_REFACTORING.output)).unwrap();
        let (_, body) = split_skill(&generated, Path::new(JAVA_REFACTORING.output)).unwrap();
        assert_eq!(
            body,
            "## Principles\n\nGive each part a clear responsibility.\n\n## Formatting\n\nKeep related code close.\n\n## Production\n\nKeep tests fixed.\n\n## Test refactor\n\nKeep production fixed.\n\n## Refactoring\n\nPreserve behavior.\n\n## Java checklist\n\nCheck variables, functions, classes and logic."
        );
    }

    #[test]
    fn includes_shared_fragments_and_tracks_their_changes() {
        let directory = fixture();
        let root = directory.path();
        let fragment = "skills/partials/shared.md";
        fs::create_dir_all(root.join("skills/partials")).unwrap();
        fs::write(
            root.join(fragment),
            "## Shared\n\nOne text for every language.\n",
        )
        .unwrap();
        fs::write(
            root.join(REFACTORING.template),
            REFACTORING_TEMPLATE_TEXT.replace(
                "{{core}}",
                "{{core}}\n\n{{include:skills/partials/shared.md}}",
            ),
        )
        .unwrap();
        fs::write(
            root.join(TESTS.template),
            TESTS_TEMPLATE_TEXT.replace(
                "{{core}}",
                "{{core}}\n\n{{include:skills/partials/shared.md}}",
            ),
        )
        .unwrap();
        for skill in &SKILLS {
            update(root, skill, false).unwrap();
        }
        for skill in [TESTS, REFACTORING, JAVA_DEVELOPER, RUST_DEVELOPER] {
            let generated = fs::read_to_string(root.join(skill.output)).unwrap();
            let rule = "## Shared\n\nOne text for every language.";
            assert_eq!(generated.matches(rule).count(), 1, "{}", skill.output);
            assert!(!generated.contains("\n\n\n"));
            assert!(!generated.contains("{{include:"));
        }
        fs::write(root.join(fragment), "## Shared\n\nA revised shared text.\n").unwrap();
        let previous = fs::read(root.join(REFACTORING.output)).unwrap();
        assert!(update(root, REFACTORING, true).is_err());
        assert_eq!(fs::read(root.join(REFACTORING.output)).unwrap(), previous);
        assert!(update(root, REFACTORING, false).unwrap());
        assert!(update(root, JAVA_DEVELOPER, true).is_err());
        assert!(!update(root, CODING, true).unwrap());
    }

    #[test]
    fn repeated_inline_includes_survive_shared_block_deduplication() {
        let directory = fixture();
        let root = directory.path();
        write(root, "word.md", "verified");
        let marker = "{{include:word.md}}";
        let content = format!("{marker}\n\nA {marker} and B {marker}{marker}\n\n{marker}");
        write(root, TEMPLATE, &TEMPLATE_TEXT.replace("## Plan", &content));
        let output = generate(root, RESEARCH).unwrap();
        assert!(output.contains("verified\n\nA verified and B verifiedverified"));
        assert_eq!(output.matches("verified").count(), 4);
    }

    #[test]
    fn invalid_includes_preserve_the_existing_output() {
        let directory = fixture();
        let root = directory.path();
        update(root, RESEARCH, false).unwrap();
        let previous = fs::read(root.join(OUTPUT)).unwrap();
        fs::create_dir_all(root.join("skills/partials")).unwrap();
        fs::write(
            root.join("skills/partials/nested.md"),
            "{{include:skills/partials/other.md}}\n",
        )
        .unwrap();
        fs::write(root.join("skills/partials/marker.md"), "{{core}}\n").unwrap();
        for include in [
            "{{include:skills/partials/missing.md}}",
            "{{include:skills/partials/nested.md}}",
            "{{include:skills/partials/marker.md}}",
            "{{include:skills/partials/unclosed.md",
        ] {
            fs::write(
                root.join(TEMPLATE),
                TEMPLATE_TEXT.replace("## Plan", &format!("{include}\n\n## Plan")),
            )
            .unwrap();
            assert!(update(root, RESEARCH, false).is_err(), "{include}");
            assert_eq!(fs::read(root.join(OUTPUT)).unwrap(), previous);
        }
    }

    #[test]
    fn neutral_cores_keep_the_template_metadata_and_track_only_their_own_skill() {
        let directory = fixture();
        let root = directory.path();
        for skill in &SKILLS {
            update(root, skill, false).unwrap();
        }
        let generated = fs::read_to_string(root.join(JAVA_NEXT_STEP.output)).unwrap();
        assert_eq!(
            generated,
            "---\nname: java-next-step\ndescription: Name the next Java step.\ndisable-model-invocation: true\n---\n\n# Java next step\n\n## Next step\n\nRead the traces.\n"
        );
        fs::write(
            root.join(JAVA_PLAN_REVIEW.core),
            PLAN_REVIEW_CORE_TEXT.replace("Use one lens per agent.", "Check every finding."),
        )
        .unwrap();
        assert!(update(root, JAVA_PLAN_REVIEW, true).is_err());
        for skill in [JAVA_ORCHESTRATOR, JAVA_NEXT_STEP, JAVA_PLANNER] {
            assert!(!update(root, skill, true).unwrap());
        }
        assert!(update(root, JAVA_PLAN_REVIEW, false).unwrap());
        assert!(
            fs::read_to_string(root.join(JAVA_PLAN_REVIEW.output))
                .unwrap()
                .contains("Check every finding.")
        );
    }

    #[test]
    fn language_families_share_one_fragment() {
        let directory = fixture();
        let root = directory.path();
        let include = "{{core}}\n\n{{include:skills/partials/refactoring.md}}";
        write(
            root,
            "skills/partials/refactoring.md",
            "## Checklist\n\nRefactor on green.\n",
        );
        for skill in [JAVA_REFACTORING, RUST_REFACTORING] {
            let text = fs::read_to_string(root.join(skill.template)).unwrap();
            write(root, skill.template, &text.replace(MARKER, include));
        }
        for skill in &SKILLS {
            update(root, skill, false).unwrap();
        }
        write(
            root,
            "skills/partials/refactoring.md",
            "## Checklist\n\nKeep tests green.\n",
        );
        for skill in [JAVA_REFACTORING, RUST_REFACTORING] {
            assert!(update(root, skill, true).is_err());
            assert!(update(root, skill, false).unwrap());
            let generated = fs::read_to_string(root.join(skill.output)).unwrap();
            assert!(generated.contains("Keep tests green."));
        }
        assert!(!update(root, REFACTORING, true).unwrap());
    }

    fn assert_fragment_owners(fragment: &str, owners: &[impl AsRef<str>]) {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let rules = read_text(&root.join(format!("skills/partials/{fragment}.md"))).unwrap();
        for skill in &SKILLS {
            let expected = owners
                .iter()
                .any(|name| skill.output == format!("skills/{}/SKILL.md", name.as_ref()));
            let text = generate(root, skill).unwrap();
            let copies = text.matches(rules.trim()).count();
            assert_eq!(
                copies,
                usize::from(expected),
                "{fragment} in {}",
                skill.output
            );
        }
    }

    fn assert_role_owners(fragment: &str, roles: &[&str]) {
        let mut names = Vec::new();
        for role in roles {
            names.extend([format!("java-{role}"), format!("rust-{role}")]);
        }
        assert_fragment_owners(fragment, &names);
    }

    #[test]
    fn dispatch_and_closure_are_limited_to_their_owners() {
        assert_role_owners("agent-prompts", &["orchestrator", "planner"]);
        assert_role_owners("closure", &["developer", "orchestrator"]);
        assert_role_owners("developer", &["developer"]);
    }

    #[test]
    fn design_checks_are_shared_by_all_clean_code_roles_once() {
        let consumers = [
            "clean-code-principles",
            "clean-code-formatting",
            "clean-code-tests",
            "clean-code-test-readability",
            "clean-code-coding",
            "clean-code-production-refactoring",
            "clean-code-test-refactoring",
            "clean-code-refactoring",
            "java-developer",
            "rust-developer",
            "java-refactoring",
            "rust-refactoring",
        ];
        for fragment in ["solid", "design-principles", "dependency-boundaries"] {
            assert_fragment_owners(fragment, &consumers);
        }
    }

    #[test]
    fn coding_and_test_evidence_stay_in_their_own_layers() {
        for fragment in [
            "objects-and-data",
            "error-handling",
            "null-safety",
            "concurrency",
        ] {
            assert_fragment_owners(
                fragment,
                &["clean-code-coding", "java-developer", "rust-developer"],
            );
        }
        assert_fragment_owners(
            "design-tests",
            &["clean-code-tests", "java-developer", "rust-developer"],
        );
    }

    #[test]
    fn refactoring_fragments_follow_their_scope_and_appear_once() {
        let combined = [
            "clean-code-refactoring",
            "java-developer",
            "java-refactoring",
            "rust-developer",
            "rust-refactoring",
        ];
        let production = "clean-code-production-refactoring";
        let tests = "clean-code-test-refactoring";
        let owners = |extra: &[&'static str]| [combined.as_slice(), extra].concat();
        assert_fragment_owners("refactor-common", &owners(&[production, tests]));
        assert_fragment_owners("refactor-checklist", &owners(&[production]));
        assert_fragment_owners("code-smells", &owners(&[production]));
        assert_fragment_owners("complexity", &owners(&[production]));
        assert_fragment_owners("test-refactor-checklist", &owners(&[tests]));
        assert_fragment_owners("first", &owners(&["clean-code-tests", tests]));
    }

    #[test]
    fn review_steps_only_reach_the_requested_markdown_workflows() {
        assert_fragment_owners(
            "markdown-review",
            &[
                "visual-verification",
                "generate-markdown-with-review",
                "verified-notes",
            ],
        );
        assert_fragment_owners(
            "notes-review",
            &["verified-notes", "verified-notes-reviewer"],
        );
    }

    #[test]
    fn examples_stay_in_their_language() {
        assert_fragment_owners("java-test-example", &["java-developer"]);
        assert_fragment_owners("rust-test-example", &["rust-developer"]);
    }

    #[test]
    fn routing_and_verification_have_independent_scopes() {
        let verify = ["developer", "orchestrator", "planner", "refactoring"];
        assert_role_owners("progress", &["next-step", "orchestrator"]);
        assert_role_owners("verification", &verify);
    }

    #[test]
    fn skill_design_changes_only_affect_the_authoring_decorator() {
        let directory = generated_fixture();
        let root = directory.path();
        let changed = DESIGN_CORE_TEXT.replace("one responsibility", "one purpose");
        write(root, CRAFTING.core, &changed);
        let generated = refresh_stale(root, CRAFTING);
        assert!(generated.contains("Choose one purpose.\n\nRegister the decorator."));
        for skill in &SKILLS {
            assert!(!update(root, skill, true).unwrap());
        }
        assert_fragment_owners("skill-verification", &["skill-crafting"]);
    }

    #[test]
    fn repository_output_is_current() {
        for skill in &SKILLS {
            assert!(!update(Path::new(env!("CARGO_MANIFEST_DIR")), skill, true).unwrap());
        }
    }
}
