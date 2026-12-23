//! Check the declared Decorator structure against the repository's real skill sources.

use super::{SKILLS, SkillSpec, generate, read_text, split_skill};
use std::{collections::HashSet, path::Path};

const REPOSITORY: &str = env!("CARGO_MANIFEST_DIR");
const SIMPLE: &str = "skills/simple/SKILL.md";

#[test]
fn clean_code_principles_are_generated_before_formatting() {
    let principles = spec("skills/clean-code-principles/SKILL.md");
    let formatting = spec("skills/clean-code-formatting/SKILL.md");
    assert_eq!(
        principles.core,
        "skill-sources/cores/clean-code-principles.md"
    );
    assert_eq!(formatting.core, principles.output);
}

fn spec(output: &str) -> &'static SkillSpec {
    let mut skills = SKILLS.into_iter();
    skills.find(|skill| skill.output == output).expect(output)
}

const MACHINE_INPUTS: [&str; 5] = [
    "environment variables",
    "file system",
    "locale",
    "time zone",
    "encoding",
];

#[test]
fn repeatability_accounts_for_machine_specific_inputs() {
    let guidance =
        read_text(&Path::new(REPOSITORY).join("skill-sources/partials/clean-code/first.md"))
            .unwrap();
    assert_supported_environments(&guidance);
    assert_machine_inputs(&guidance);
}

fn assert_machine_inputs(guidance: &str) {
    for input in MACHINE_INPUTS {
        assert!(guidance.contains(input), "missing FIRST input {input}");
    }
}

fn assert_supported_environments(guidance: &str) {
    let mut lines = guidance.lines();
    let row = lines.find(|line| line.starts_with("| Repeatable |"));
    let rule = row.expect("missing Repeatable row in FIRST");
    assert!(rule.contains("supported environments"), "{rule}");
}

#[test]
fn writing_skills_share_plain_markdown_without_a_page_converter() {
    let family = writing_family(&rules(SIMPLE));
    assert_eq!(family.len(), 12);
}

fn writing_family(core: &str) -> HashSet<&'static str> {
    let mut family = HashSet::from([SIMPLE]);
    let check = |skill| check_writing_skill(skill, core, &mut family);
    SKILLS.into_iter().for_each(check);
    family
}

fn check_writing_skill(skill: &SkillSpec, core: &str, family: &mut HashSet<&'static str>) {
    if family.contains(skill.core) {
        assert_plain_markdown(skill, core);
        family.insert(skill.output);
    }
}

fn assert_plain_markdown(skill: &SkillSpec, core: &str) {
    let body = assert_core_once(skill, core);
    for directive in ["notion-page", ":::terms", "notes.html", "YAML frontmatter"] {
        assert!(!body.contains(directive), "{directive} in {}", skill.output);
    }
}

#[test]
fn public_names_match_their_templates_and_installation_paths() {
    for skill in SKILLS {
        let name = template_name(skill.template);
        assert_skill_paths(skill, &name);
    }
}

fn template_name(template: &str) -> String {
    let path = Path::new(REPOSITORY).join(template);
    let text = read_text(&path).unwrap();
    let (header, _) = split_skill(&text, &path).unwrap();
    public_name(header).expect(template).to_owned()
}

fn public_name(header: &str) -> Option<&str> {
    header.lines().find_map(|line| line.strip_prefix("name: "))
}

fn assert_skill_paths(skill: &SkillSpec, name: &str) {
    let valid_template = [
        "skill-sources",
        "agents-md",
        "dev-launcher",
        "sub-agent-templates",
    ]
    .iter()
    .any(|area| skill.template == format!("{area}/templates/{name}.template.md"));
    assert!(
        valid_template,
        "unexpected template path {} for {name}",
        skill.template
    );
    assert_eq!(skill.output, format!("skills/{name}/SKILL.md"));
}

#[test]
fn manual_only_skills_disable_implicit_openai_invocation() {
    for skill in SKILLS {
        let generated = generate(Path::new(REPOSITORY), skill).unwrap();
        let (header, _) = split_skill(&generated, Path::new(skill.output)).unwrap();
        if header
            .lines()
            .any(|line| line.trim() == "disable-model-invocation: true")
        {
            let sidecar = Path::new(REPOSITORY)
                .join(skill.output)
                .parent()
                .unwrap()
                .join("agents/openai.yaml");
            let content = read_text(&sidecar)
                .unwrap_or_else(|error| panic!("missing {}: {error}", sidecar.display()));
            assert!(!content.trim().is_empty(), "empty {}", sidecar.display());
            assert!(
                content.contains("allow_implicit_invocation: false"),
                "missing allow_implicit_invocation: false in {}",
                sidecar.display()
            );
        }
    }
}

#[test]
fn skills_directory_contains_only_installable_skills() {
    let entries = std::fs::read_dir(Path::new(REPOSITORY).join("skills")).unwrap();
    for entry in entries {
        let path = entry.unwrap().path();
        assert!(
            path.is_dir(),
            "unexpected file under skills/: {}",
            path.display()
        );
        assert!(
            path.join("SKILL.md").is_file(),
            "non-skill directory under skills/: {}",
            path.display()
        );
    }
}

#[test]
fn generated_cores_precede_consumers_and_each_output_has_one_owner() {
    let outputs: HashSet<_> = SKILLS.iter().map(|skill| skill.output).collect();
    let mut ready = HashSet::new();
    let check = |skill| check_generation_order(skill, &outputs, &mut ready);
    SKILLS.into_iter().for_each(check);
}

fn check_generation_order(
    skill: &SkillSpec,
    outputs: &HashSet<&str>,
    ready: &mut HashSet<&'static str>,
) {
    let SkillSpec { core, output, .. } = *skill;
    let available = !outputs.contains(core) || ready.contains(core);
    assert!(available, "{core} must precede {output}");
    assert!(ready.insert(output), "duplicate output {output}");
}

#[test]
fn each_decorator_renders_its_core_once_and_declares_unique_layers() {
    for skill in SKILLS {
        assert_core_once(skill, &rules(skill.core));
        assert_unique_layers(skill);
    }
}

fn rules(core: &str) -> String {
    let path = Path::new(REPOSITORY).join(core);
    let text = read_text(&path).unwrap();
    let (_, body) = split_skill(&text, &path).unwrap();
    body.to_owned()
}

fn assert_core_once(skill: &SkillSpec, core: &str) -> String {
    let generated = generate(Path::new(REPOSITORY), skill).unwrap();
    assert_eq!(generated.matches(core).count(), 1, "{}", skill.output);
    generated
}

fn assert_unique_layers(skill: &SkillSpec) {
    let mut layers = HashSet::from([skill.template]);
    for layer in skill.layers {
        assert!(layers.insert(layer), "repeated {layer} in {}", skill.output);
    }
}

#[test]
fn behavior_tests_cover_new_regression_paths_and_target_mutations() {
    let tests = rules("skills/clean-code-tests/SKILL.md");
    assert!(tests.contains("new entry point"));
    let (_, evidence) = tests.split_once("### Test effectiveness").unwrap();
    assert_targeted_mutations(evidence);
}

fn assert_targeted_mutations(evidence: &str) {
    assert!(evidence.contains("only when requested or due under the project policy"));
    assert!(evidence.contains("target a credible defect in changed behavior"));
    assert!(evidence.contains("skipping rollback"));
    assert!(evidence.contains("killed, survived or went untested"));
}

#[test]
fn decision_adds_the_project_format_to_decision_management() {
    let skill = spec("skills/decision/SKILL.md");
    assert_eq!(skill.core, "skill-sources/cores/decision-management.md");
    let text = rules(skill.output);
    assert!(!text.contains("## Test sınırı"));
}

#[test]
fn development_setup_builds_on_research_without_writing_a_plan() {
    let setup = spec("skills/development-setup/SKILL.md");
    assert_eq!(setup.core, "skills/codebase-research/SKILL.md");
    let text = rules(setup.output);
    assert!(!text.contains("## Decision summary"));
}

#[test]
fn agents_md_builds_on_research_without_decision_or_plan_templates() {
    let skill = spec("skills/agents-md/SKILL.md");
    assert_eq!(skill.core, "skills/codebase-research/SKILL.md");
    let text = rules(skill.output);
    assert!(!text.contains("## Decision summary"));
    assert!(!text.contains("## Test sınırı"));
}

#[test]
fn agents_md_dev_launcher_extends_agents_md_without_decision_or_plan_templates() {
    let skill = spec("skills/agents-md-dev-launcher/SKILL.md");
    assert_eq!(skill.core, "skills/agents-md/SKILL.md");
    let text = rules(skill.output);
    assert!(!text.contains("## Decision summary"));
    assert!(!text.contains("## Test sınırı"));
}

#[test]
fn plan_formatter_uses_its_own_core_and_planners_omit_template_fences() {
    let formatter = spec("skills/plan-formatter/SKILL.md");
    assert_eq!(formatter.core, "skill-sources/cores/plan-formatting.md");
    for planner in [
        "skills/java-planner/SKILL.md",
        "skills/rust-planner/SKILL.md",
    ] {
        let text = rules(planner);
        for omitted in [
            "## Decision summary",
            "## Test sınırı",
            "### Refactor brief",
        ] {
            assert!(!text.contains(omitted), "{omitted} in {planner}");
        }
    }
}

#[test]
fn sub_agent_brief_siblings_share_core_and_keep_distinct_templates() {
    let general = spec("skills/sub-agent-brief/SKILL.md");
    let development = spec("skills/sub-agent-brief-development/SKILL.md");
    assert_eq!(general.core, "skill-sources/cores/sub-agent-brief.md");
    assert_eq!(development.core, "skill-sources/cores/sub-agent-brief.md");

    let general_text = rules(general.output);
    for excluded in [
        "## Prepare an assigned brief",
        "### Refactor brief",
        "### Blind-read brief",
        "## Decision summary",
    ] {
        assert!(!general_text.contains(excluded), "{excluded} in general");
    }

    let development_text = rules(development.output);
    for excluded in [
        "## General task brief template",
        "## Decision summary",
        "## Test sınırı",
    ] {
        assert!(
            !development_text.contains(excluded),
            "{excluded} in development"
        );
    }
}

const CATALOG_DOCS: [&str; 4] = [
    "AGENTS.md",
    "README.md",
    "docs/skill-decorator.md",
    "docs/skill-review.md",
];

#[test]
fn catalog_docs_match_skill_inventory_and_have_no_broken_links() {
    let root = Path::new(REPOSITORY);
    let inventory = read_skill_inventory(root);
    let generated = SKILLS.len();
    let total = generated + 2;
    let human_only = inventory.iter().filter(|(_, manual)| *manual).count();
    let mut errors = Vec::new();

    for doc_path in CATALOG_DOCS {
        let text = read_text(&root.join(doc_path)).unwrap();
        check_doc_counts(doc_path, &text, total, generated, human_only, &mut errors);
        check_doc_skill_names(doc_path, &text, &inventory, &mut errors);
        check_doc_relative_links(root, doc_path, &text, &mut errors);
    }

    assert!(
        errors.is_empty(),
        "catalog doc parity violations:\n- {}",
        errors.join("\n- ")
    );
}

fn read_skill_inventory(root: &Path) -> Vec<(String, bool)> {
    let mut inventory = Vec::new();
    for entry in std::fs::read_dir(root.join("skills")).unwrap() {
        let path = entry.unwrap().path();
        if !path.is_dir() {
            continue;
        }
        let name = path.file_name().unwrap().to_str().unwrap().to_owned();
        let skill_file = path.join("SKILL.md");
        let text = read_text(&skill_file).unwrap();
        let (header, _) = split_skill(&text, &skill_file).unwrap();
        let human_only = header
            .lines()
            .any(|line| line.trim() == "disable-model-invocation: true");
        inventory.push((name, human_only));
    }
    inventory.sort();
    inventory
}

fn check_doc_counts(
    doc_path: &str,
    text: &str,
    total: usize,
    generated: usize,
    human_only: usize,
    errors: &mut Vec<String>,
) {
    let expected: &[(&str, String)] = match doc_path {
        "AGENTS.md" => &[
            ("total", format!("{total} kurulabilir")),
            ("generated", format!("{generated} skill")),
            ("human_only", format!("toplam {human_only}:")),
        ],
        "README.md" => &[
            ("total", format!("all {total} skills")),
            ("generated", format!("{generated} generated")),
            ("human_only", format!("({human_only} total")),
        ],
        "docs/skill-decorator.md" => &[
            ("total", format!("{total} skill")),
            ("generated", format!("{generated} skill")),
            ("generated", format!("{generated} çıktının")),
            ("human_only", format!("Toplam {human_only} skill")),
        ],
        "docs/skill-review.md" => &[
            ("total", format!("{total} skill")),
            ("human_only", format!("toplam {human_only} skill")),
        ],
        _ => panic!("unexpected catalog doc {doc_path}"),
    };

    for (kind, pattern) in expected {
        if !text.contains(pattern.as_str()) {
            errors.push(format!("{doc_path}: missing {kind} count `{pattern}`"));
        }
    }
}

fn check_doc_skill_names(
    doc_path: &str,
    text: &str,
    inventory: &[(String, bool)],
    errors: &mut Vec<String>,
) {
    for (name, _) in inventory {
        if contains_name_token(text, name) {
            continue;
        }
        if let Some(role) = language_role(name)
            && doc_lists_language_role(doc_path, text, role)
        {
            continue;
        }
        errors.push(format!("{doc_path}: missing skill `{name}`"));
    }
}

fn language_role(name: &str) -> Option<&str> {
    name.strip_prefix("java-")
        .or_else(|| name.strip_prefix("rust-"))
}

fn doc_lists_language_role(doc_path: &str, text: &str, role: &str) -> bool {
    match doc_path {
        "AGENTS.md" | "docs/skill-decorator.md" => {
            contains_name_token(text, &format!("<lang>-{role}"))
        }
        "docs/skill-review.md" => text.contains(&format!("| [{role}](")),
        _ => false,
    }
}

fn contains_name_token(text: &str, needle: &str) -> bool {
    let mut start = 0;
    while let Some(offset) = text[start..].find(needle) {
        let index = start + offset;
        let end = index + needle.len();
        let before_ok = text[..index].chars().next_back().is_none_or(is_boundary);
        let after_ok = text[end..].chars().next().is_none_or(is_boundary);
        if before_ok && after_ok {
            return true;
        }
        start = index + 1;
    }
    false
}

fn is_boundary(ch: char) -> bool {
    !(ch.is_ascii_alphanumeric() || ch == '-')
}

fn check_doc_relative_links(root: &Path, doc_path: &str, text: &str, errors: &mut Vec<String>) {
    let parent = root.join(doc_path).parent().unwrap().to_owned();
    let mut fence: Option<char> = None;

    for (line_index, line) in text.lines().enumerate() {
        let trimmed = line.trim_start();
        if let Some(marker) = fence_marker(trimmed) {
            match fence {
                Some(open) if open == marker => fence = None,
                None => fence = Some(marker),
                _ => {}
            }
            continue;
        }
        if fence.is_some() {
            continue;
        }

        for target in extract_markdown_links(&strip_inline_code(line)) {
            if is_external_or_anchor(&target) {
                continue;
            }
            let relative = target.split('#').next().unwrap_or_default();
            if relative.is_empty() {
                continue;
            }
            let resolved = parent.join(relative);
            if !resolved.exists() {
                errors.push(format!(
                    "{doc_path}:{}: broken relative link `{target}`",
                    line_index + 1
                ));
            }
        }
    }
}

fn fence_marker(trimmed: &str) -> Option<char> {
    if trimmed.starts_with("```") {
        Some('`')
    } else if trimmed.starts_with("~~~") {
        Some('~')
    } else {
        None
    }
}

fn strip_inline_code(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut in_code = false;
    for ch in line.chars() {
        if ch == '`' {
            in_code = !in_code;
        } else if !in_code {
            out.push(ch);
        }
    }
    out
}

fn extract_markdown_links(line: &str) -> Vec<String> {
    let mut links = Vec::new();
    let mut rest = line;
    while let Some(open_target) = rest.find("](") {
        let after = &rest[open_target + 2..];
        let Some(close) = after.find(')') else {
            break;
        };
        let raw_target = after[..close].trim();
        let destination = raw_target.split_whitespace().next().unwrap_or_default();
        if !destination.is_empty() {
            links.push(destination.to_owned());
        }
        rest = &after[close + 1..];
    }
    links
}

fn is_external_or_anchor(target: &str) -> bool {
    target.starts_with("http://")
        || target.starts_with("https://")
        || target.starts_with("mailto:")
        || target.starts_with('#')
}
