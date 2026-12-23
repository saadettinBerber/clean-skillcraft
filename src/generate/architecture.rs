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
    assert_eq!(family.len(), 11);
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
