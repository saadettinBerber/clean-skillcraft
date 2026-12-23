use super::catalog::{
    AGENTS_MD, AGENTS_MD_DEV_LAUNCHER, AUDIT_CONCERNS, CLEAN_CODE_CITED_REVIEW, CODING,
    CONCURRENCY_CLEAN, CONSTRAINTS_CLEAN, CRAFTING, DECISION_CLEAN, DEMETER_CLEAN,
    DEVELOPMENT_LAYERS, DEVELOPMENT_SETUP, ERRORS_CLEAN, FIRST_CLEAN, FORMATTING, JAVA_DEVELOPER,
    JAVA_DEVELOPER_GREEN, JAVA_DEVELOPER_RED, JAVA_NEXT_STEP, JAVA_ORCHESTRATOR, JAVA_PLAN_REVIEW,
    JAVA_PLANNER, JAVA_REFACTORING, JAVA_THINKING, NAMING_CLEAN, PRINCIPLES,
    PRODUCTION_REFACTORING, READABILITY, REFACTORING, RESEARCH, REVIEW_RECENT_WORK, RUST_DEVELOPER,
    RUST_DEVELOPER_GREEN, RUST_DEVELOPER_RED, RUST_REFACTORING, SMELLS_CLEAN, SOLID_CLEAN,
    TEST_REFACTORING, TESTS,
};
use super::{
    Mode::{Check, Write},
    SKILLS, SkillSpec, generate,
    render::MARKER,
    split_skill, update,
};
use std::{fs, path::Path};
mod fixtures;
mod includes;
mod scope;
use fixtures::{
    CORE, CORE_TEXT, OUTPUT, TEMPLATE, TEMPLATE_TEXT, TESTS_TEMPLATE_TEXT, assert_current,
    assert_invalid_update, fixture, generated_fixture, output, refresh_stale, replace, write,
};

const DEVELOPMENT: &[&SkillSpec] = &[
    FORMATTING,
    READABILITY,
    TESTS,
    CODING,
    PRODUCTION_REFACTORING,
    TEST_REFACTORING,
    REFACTORING,
    JAVA_REFACTORING,
    JAVA_DEVELOPER_RED,
    JAVA_DEVELOPER_GREEN,
    JAVA_DEVELOPER,
    RUST_REFACTORING,
    RUST_DEVELOPER_RED,
    RUST_DEVELOPER_GREEN,
    RUST_DEVELOPER,
];

const CITED_LENSES: &[&SkillSpec] = &[
    FIRST_CLEAN,
    CONSTRAINTS_CLEAN,
    SOLID_CLEAN,
    DEMETER_CLEAN,
    ERRORS_CLEAN,
    SMELLS_CLEAN,
    CONCURRENCY_CLEAN,
    NAMING_CLEAN,
    DECISION_CLEAN,
];

const TESTS_TEXT: &str = "---\nname: clean-code-tests\ndescription: Write clear tests.\n---\n\n## Principles\n\nGive each part a clear responsibility.\n\n## Formatting\n\nKeep related code close.\n\n## Tests\n\nTest observable behavior.\n";
const CODING_TEXT: &str = "---\nname: clean-code-coding\ndescription: Write clear code.\n---\n\n## Principles\n\nGive each part a clear responsibility.\n\n## Formatting\n\nKeep related code close.\n\n## Coding\n\nMake behavior visible.\n";
const DEVELOPER_BODY: &str = "## Workflow\n\nTest, code, refactor, verify.\n\n## Principles\n\nGive each part a clear responsibility.\n\n## Formatting\n\nKeep related code close.\n\n## Tests\n\nTest observable behavior.\n\n## Coding\n\nMake behavior visible.\n\n## Production\n\nKeep tests fixed.\n\n## Test refactor\n\nKeep production fixed.\n\n## Refactoring\n\nPreserve behavior.";
const PLANNER_BODY: &str = "# Think before coding\n\n## Research\n\nFollow callers.\n\n```text\n---\nexample\n```\n\n## Plan\n\nDefine success.\n\n## Java research\n\nRead the concerns bank.\n\n## Java plan\n\nWrite decision.md.";
const REFACTORING_BODY: &str = "## Principles\n\nGive each part a clear responsibility.\n\n## Formatting\n\nKeep related code close.\n\n## Production\n\nKeep tests fixed.\n\n## Test refactor\n\nKeep production fixed.\n\n## Refactoring\n\nPreserve behavior.\n\n## Java checklist\n\nCheck variables, functions, classes and logic.";
const NEXT_STEP_TEXT: &str = "---\nname: java-next-step\ndescription: Name the next Java step.\ndisable-model-invocation: true\n---\n\n# Java next step\n\n## Next step\n\nRead the traces.\n";

const RESEARCH_CHANGE: (&str, &str) = ("Follow callers.", "Trace runtime wiring.");

#[test]
fn embeds_the_complete_core_body_once_and_preserves_template_metadata() {
    let generated = generate(fixture().path(), RESEARCH).unwrap();
    let (header, body) = split_skill(&generated, Path::new(OUTPUT)).unwrap();
    assert_eq!(header, expected_research_header());
    assert_eq!(body, expected_research_body());
}

fn expected_research_header() -> &'static str {
    split_skill(TEMPLATE_TEXT, Path::new(TEMPLATE)).unwrap().0
}

fn expected_research_body() -> String {
    let (_, core_body) = split_skill(CORE_TEXT, Path::new(CORE)).unwrap();
    format!("# Think before coding\n\n{core_body}\n\n## Plan\n\nDefine success.")
}

#[test]
fn check_detects_missing_and_stale_outputs_without_writing() {
    let directory = fixture();
    assert_missing(directory.path(), RESEARCH);
    assert!(update(directory.path(), RESEARCH, Write).unwrap());
    assert_research_refresh(directory.path());
}

fn assert_missing(root: &Path, skill: &SkillSpec) {
    assert!(update(root, skill, Check).is_err());
    assert!(!root.join(skill.output).exists());
}

fn assert_research_refresh(root: &Path) {
    replace(root, CORE, RESEARCH_CHANGE);
    assert!(refresh_stale(root, RESEARCH).contains(RESEARCH_CHANGE.1));
    assert_current(root, &[RESEARCH]);
}

#[test]
fn generation_is_idempotent_and_normalizes_input_line_endings() {
    let directory = fixture();
    let generated = generate_from_crlf(directory.path());
    assert!(!generated.contains('\r'));
    assert_preserves_crlf(directory.path(), &generated.replace('\n', "\r\n"));
}

fn generate_from_crlf(root: &Path) -> String {
    write(root, CORE, &CORE_TEXT.replace('\n', "\r\n"));
    write(root, TEMPLATE, &TEMPLATE_TEXT.replace('\n', "\r\n"));
    assert!(update(root, RESEARCH, Write).unwrap());
    output(root, RESEARCH)
}

fn assert_preserves_crlf(root: &Path, crlf: &str) {
    write(root, OUTPUT, crlf);
    assert!(!update(root, RESEARCH, Write).unwrap());
    assert_current(root, &[RESEARCH]);
    assert_eq!(output(root, RESEARCH), crlf);
}

const INVALID_CORES: &[&str] = &[
    "",
    "Missing header",
    "---\nname: core",
    "---\n\n---\nBody",
    "---\nname: core\n---\n ",
];

#[test]
fn invalid_inputs_preserve_the_existing_output() {
    let directory = generated_fixture();
    assert_invalid_cores(directory.path());
    write(directory.path(), CORE, CORE_TEXT);
    assert_invalid_markers(directory.path(), RESEARCH, TEMPLATE_TEXT);
}

fn assert_invalid_cores(root: &Path) {
    for invalid in INVALID_CORES {
        assert_invalid_input(root, RESEARCH, (CORE, invalid));
    }
    assert_missing_input(root, RESEARCH, CORE);
}

fn assert_invalid_input(root: &Path, skill: &SkillSpec, (path, text): (&str, &str)) {
    write(root, path, text);
    assert_invalid_update(root, skill);
}

fn assert_missing_input(root: &Path, skill: &SkillSpec, path: &str) {
    fs::remove_file(root.join(path)).unwrap();
    assert_invalid_update(root, skill);
}

fn assert_invalid_markers(root: &Path, skill: &SkillSpec, text: &str) {
    for marker in ["", "{{core}}\n{{core}}"] {
        write(root, skill.template, &text.replace(MARKER, marker));
        assert_invalid_update(root, skill);
    }
}

#[test]
fn each_skill_uses_its_own_source_and_checks_without_writing() {
    let directory = fixture();
    generate_coding_and_tests(directory.path());
    assert_eq!(output(directory.path(), TESTS), TESTS_TEXT);
    assert_eq!(output(directory.path(), CODING), CODING_TEXT);
}

fn generate_coding_and_tests(root: &Path) {
    assert_missing(root, TESTS);
    for skill in [PRINCIPLES, FORMATTING, TESTS, CODING] {
        assert!(update(root, skill, Write).unwrap());
    }
}

#[test]
fn test_writing_changes_leave_coding_and_test_refactoring_current() {
    let directory = generated_fixture();
    let revision = ("Test observable behavior.", "Keep tests independent.");
    assert_template_change(directory.path(), TESTS, revision);
    assert_current(directory.path(), &[CODING, TEST_REFACTORING, REFACTORING]);
}

fn assert_template_change(root: &Path, skill: &SkillSpec, revision: (&str, &str)) {
    replace(root, skill.template, revision);
    assert_revised(root, skill, revision);
}

fn assert_revised(root: &Path, skill: &SkillSpec, (old, new): (&str, &str)) {
    let generated = refresh_stale(root, skill);
    assert!(generated.contains(new));
    assert!(!generated.contains(old));
}

struct Revision {
    owner: &'static SkillSpec,
    path: &'static str,
    change: (&'static str, &'static str),
}

const REVISIONS: &[Revision] = &[
    Revision {
        owner: PRINCIPLES,
        path: PRINCIPLES.core,
        change: ("## Principles", "## Design principles"),
    },
    Revision {
        owner: PRINCIPLES,
        path: PRINCIPLES.template,
        change: (
            "Give each part a clear responsibility.",
            "Keep responsibilities focused.",
        ),
    },
    Revision {
        owner: FORMATTING,
        path: FORMATTING.template,
        change: (
            "Keep related code close.",
            "Put callers above their helpers.",
        ),
    },
];

#[test]
fn principles_and_formatting_reach_all_development_skills() {
    let directory = generated_fixture();
    for revision in REVISIONS {
        revision.verify(directory.path());
    }
}

impl Revision {
    fn verify(&self, root: &Path) {
        let research = output(root, RESEARCH);
        self.assert_read_only_check(root);
        self.refresh_development(root);
        assert_eq!(output(root, RESEARCH), research);
    }

    fn assert_read_only_check(&self, root: &Path) {
        let before = snapshot(root, &SKILLS);
        replace(root, self.path, self.change);
        assert!(update(root, self.owner, Check).is_err());
        assert_eq!(snapshot(root, &SKILLS), before);
    }

    fn refresh_development(&self, root: &Path) {
        if self.owner.output == PRINCIPLES.output {
            assert_revised(root, PRINCIPLES, self.change);
        }
        if self.path == PRINCIPLES.core {
            assert_revised(root, CLEAN_CODE_CITED_REVIEW, self.change);
            for lens in CITED_LENSES {
                assert_revised(root, lens, self.change);
            }
        }
        self.refresh_descendants(root);
    }

    fn refresh_descendants(&self, root: &Path) {
        for skill in DEVELOPMENT {
            assert_revised(root, skill, self.change);
        }
        assert_current(root, &SKILLS);
    }
}

fn snapshot(root: &Path, skills: &[&SkillSpec]) -> Vec<String> {
    skills.iter().map(|skill| output(root, skill)).collect()
}

#[test]
fn readability_review_is_standalone_and_does_not_change_development_skills() {
    let directory = generated_fixture();
    let old = "Explain behavior through tests.";
    revise_readability(directory.path(), old);
    assert_absent_in_current_skills(directory.path(), old);
}

const READABILITY_PATH: &str = "skills/clean-code-test-readability/SKILL.md";

fn revise_readability(root: &Path, old: &str) {
    let new = "Keep scenario conditions visible.";
    assert_eq!(READABILITY.output, READABILITY_PATH);
    assert_eq!(output(root, READABILITY).matches(old).count(), 1);
    assert_template_change(root, READABILITY, (old, new));
}

fn assert_absent_in_current_skills(root: &Path, old: &str) {
    for skill in SKILLS {
        assert!(!output(root, skill).contains(old));
    }
    assert_current(root, &SKILLS);
}

#[test]
fn combines_development_layers_once_in_order() {
    assert_generated_body(JAVA_DEVELOPER, DEVELOPER_BODY);
}

fn assert_generated_body(skill: &SkillSpec, expected: &str) {
    let generated = output(generated_fixture().path(), skill);
    let (_, body) = split_skill(&generated, Path::new(skill.output)).unwrap();
    assert_eq!(body, expected);
}

#[test]
fn developer_skills_track_each_layer_without_writing_on_check() {
    for layer in DEVELOPMENT_LAYERS {
        assert_developer_layer(generated_fixture().path(), layer);
    }
}

fn assert_developer_layer(root: &Path, layer: &str) {
    let original = fs::read_to_string(root.join(layer)).unwrap();
    let rule = "A revised layer rule.";
    write(root, layer, &format!("{original}\n{rule}\n"));
    assert_developers_include_once(root, rule);
}

fn assert_developers_include_once(root: &Path, rule: &str) {
    for skill in [JAVA_DEVELOPER, RUST_DEVELOPER] {
        let generated = refresh_stale(root, skill);
        assert_eq!(generated.matches(rule).count(), 1);
    }
}

#[test]
fn invalid_layers_preserve_the_existing_combined_output() {
    let directory = generated_fixture();
    assert_invalid_layers(directory.path());
    assert_missing_input(directory.path(), JAVA_DEVELOPER, TESTS.template);
}

fn assert_invalid_layers(root: &Path) {
    for invalid in invalid_layers() {
        assert_invalid_input(root, JAVA_DEVELOPER, (TESTS.template, &invalid));
    }
}

fn invalid_layers() -> [String; 3] {
    let missing = TESTS_TEMPLATE_TEXT.replace(MARKER, "");
    let duplicate = TESTS_TEMPLATE_TEXT.replace(MARKER, "{{core}}\n{{core}}");
    ["missing frontmatter".to_owned(), missing, duplicate]
}

#[test]
fn java_planner_extends_java_thinking() {
    assert_generated_body(JAVA_PLANNER, PLANNER_BODY);
}

#[test]
fn research_changes_reach_planning_and_leave_development_untouched() {
    let directory = generated_fixture();
    let before = snapshot(directory.path(), DEVELOPMENT);
    replace(directory.path(), CORE, RESEARCH_CHANGE);
    assert_planning_revised(directory.path(), &before);
}

fn assert_planning_revised(root: &Path, before: &[String]) {
    revise_research(root);
    assert_eq!(snapshot(root, DEVELOPMENT), before);
}

fn revise_research(root: &Path) {
    for skill in [
        RESEARCH,
        DEVELOPMENT_SETUP,
        AGENTS_MD,
        AGENTS_MD_DEV_LAUNCHER,
        JAVA_THINKING,
        JAVA_PLANNER,
        REVIEW_RECENT_WORK,
        AUDIT_CONCERNS,
    ] {
        assert_revised(root, skill, RESEARCH_CHANGE);
    }
    assert_current(root, DEVELOPMENT);
}

#[test]
fn java_refactoring_appends_its_checklist_to_clean_code_refactoring() {
    assert_generated_body(JAVA_REFACTORING, REFACTORING_BODY);
}

#[test]
fn neutral_cores_keep_the_template_metadata_and_track_only_their_own_skill() {
    let directory = generated_fixture();
    assert_eq!(output(directory.path(), JAVA_NEXT_STEP), NEXT_STEP_TEXT);
    assert_plan_review_change(directory.path());
}

fn assert_plan_review_change(root: &Path) {
    let change = ("Use one lens per agent.", "Check every finding.");
    replace(root, JAVA_PLAN_REVIEW.core, change);
    assert_current(root, &[JAVA_ORCHESTRATOR, JAVA_NEXT_STEP, JAVA_PLANNER]);
    assert_revised(root, JAVA_PLAN_REVIEW, change);
}

#[test]
fn skill_design_changes_only_affect_the_authoring_decorator() {
    let directory = generated_fixture();
    assert_skill_design_change(directory.path());
    assert_current(directory.path(), &SKILLS);
    scope::assert_fragment_owners(
        "skill-sources/partials/crafting/skill-verification.md",
        &["skill-crafting"],
    );
}

fn assert_skill_design_change(root: &Path) {
    replace(root, CRAFTING.core, ("one responsibility", "one purpose"));
    let generated = refresh_stale(root, CRAFTING);
    assert!(generated.contains("Choose one purpose.\n\nRegister the decorator."));
}

#[test]
fn repository_output_is_current() {
    assert_current(Path::new(env!("CARGO_MANIFEST_DIR")), &SKILLS);
}

#[test]
fn generate_reports_written_then_current_outputs_in_catalog_order() {
    let directory = fixture();
    let expected = SKILLS.map(|skill| format!("Generated {}", skill.output));
    assert_statuses(directory.path(), Write, &expected);
    assert_current_statuses(directory.path());
}

fn assert_current_statuses(root: &Path) {
    let expected = SKILLS.map(|skill| format!("{} is up to date", skill.output));
    assert_statuses(root, Check, &expected);
}

fn assert_statuses(root: &Path, mode: super::Mode, expected: &[String]) {
    let mut output = Vec::new();
    super::process(root, mode, &mut output).unwrap();
    let text = String::from_utf8(output).unwrap();
    assert_eq!(text.lines().collect::<Vec<_>>(), expected);
}
