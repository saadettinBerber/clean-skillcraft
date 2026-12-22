use super::super::read_text;
use super::{SKILLS, SkillSpec, generate};
use std::path::Path;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

pub(super) fn assert_fragment_owners(fragment: &str, owners: &[impl AsRef<str>]) {
    let rules = fragment_text(fragment);
    for skill in SKILLS {
        assert_copies(skill, (&rules, fragment), owners);
    }
}

fn fragment_text(fragment: &str) -> String {
    let path = Path::new(ROOT).join(format!("skills/partials/{fragment}.md"));
    read_text(&path).unwrap()
}

fn assert_copies(skill: &SkillSpec, (rules, fragment): (&str, &str), owners: &[impl AsRef<str>]) {
    let expected = usize::from(is_owner(skill, owners));
    let text = generate(Path::new(ROOT), skill).unwrap();
    let copies = text.matches(rules.trim()).count();
    assert_eq!(copies, expected, "{fragment} in {}", skill.output);
}

fn is_owner(skill: &SkillSpec, owners: &[impl AsRef<str>]) -> bool {
    owners
        .iter()
        .any(|name| skill.output == format!("skills/{}/SKILL.md", name.as_ref()))
}

fn assert_role_owners(fragment: &str, roles: &[&str]) {
    let by_language = |role: &&str| [format!("java-{role}"), format!("rust-{role}")];
    let names: Vec<_> = roles.iter().flat_map(by_language).collect();
    assert_fragment_owners(fragment, &names);
}

#[test]
fn dispatch_and_closure_are_limited_to_their_owners() {
    assert_role_owners("agent-prompts", &["orchestrator", "planner"]);
    assert_role_owners(
        "developer-scope",
        &["developer-red", "developer-green", "developer"],
    );
    assert_role_owners("developer-red", &["developer-red", "developer"]);
    assert_role_owners("developer-green", &["developer-green", "developer"]);
    assert_role_owners("developer-sequential", &["developer"]);
    assert_role_owners("closure", &["developer", "orchestrator"]);
}

const DESIGN: &[&str] = &[
    "clean-code-principles",
    "clean-code-formatting",
    "clean-code-tests",
    "clean-code-test-readability",
    "clean-code-coding",
    "clean-code-production-refactoring",
    "clean-code-test-refactoring",
    "clean-code-refactoring",
    "java-developer-red",
    "java-developer-green",
    "java-developer",
    "rust-developer-red",
    "rust-developer-green",
    "rust-developer",
    "java-refactoring",
    "rust-refactoring",
];

#[test]
fn design_checks_are_shared_by_all_clean_code_roles_once() {
    for fragment in ["solid", "design-principles", "dependency-boundaries"] {
        assert_fragment_owners(fragment, DESIGN);
    }
}

const CODING_RULES: &[&str] = &[
    "objects-and-data",
    "error-handling",
    "null-safety",
    "concurrency",
];
const CODING: &[&str] = &[
    "clean-code-coding",
    "java-developer-green",
    "java-developer",
    "rust-developer-green",
    "rust-developer",
];
const TESTS: &[&str] = &[
    "clean-code-tests",
    "java-developer-red",
    "java-developer",
    "rust-developer-red",
    "rust-developer",
];

#[test]
fn coding_and_test_evidence_stay_in_their_own_layers() {
    for fragment in CODING_RULES {
        assert_fragment_owners(fragment, CODING);
    }
    assert_fragment_owners("design-tests", TESTS);
}

const COMBINED: &[&str] = &[
    "clean-code-refactoring",
    "java-developer",
    "java-refactoring",
    "rust-developer",
    "rust-refactoring",
];
const PRODUCTION: &str = "clean-code-production-refactoring";
const TEST_REFACTORING: &str = "clean-code-test-refactoring";
const REFACTOR_RULES: &[(&str, &[&str])] = &[
    ("refactor-common", &[PRODUCTION, TEST_REFACTORING]),
    ("refactor-checklist", &[PRODUCTION]),
    ("code-smells", &[PRODUCTION]),
    ("complexity", &[PRODUCTION]),
    ("test-refactor-checklist", &[TEST_REFACTORING]),
    (
        "first",
        &[
            "clean-code-tests",
            TEST_REFACTORING,
            "java-developer-red",
            "rust-developer-red",
        ],
    ),
];

#[test]
fn refactoring_fragments_follow_their_scope_and_appear_once() {
    for &(fragment, extra) in REFACTOR_RULES {
        let owners = [COMBINED, extra].concat();
        assert_fragment_owners(fragment, &owners);
    }
}

const MARKDOWN_REVIEW: &[&str] = &[
    "visual-verification",
    "generate-markdown-with-review",
    "verified-notes",
];
const NOTES_REVIEW: &[&str] = &["verified-notes", "verified-notes-reviewer"];

#[test]
fn review_steps_only_reach_the_requested_markdown_workflows() {
    assert_fragment_owners("markdown-review", MARKDOWN_REVIEW);
    assert_fragment_owners("notes-review", NOTES_REVIEW);
}

#[test]
fn examples_stay_in_their_language() {
    assert_fragment_owners(
        "java-test-example",
        &["java-developer-red", "java-developer"],
    );
    assert_fragment_owners(
        "rust-test-example",
        &["rust-developer-red", "rust-developer"],
    );
}

#[test]
fn routing_and_verification_have_independent_scopes() {
    let verify = [
        "developer-red",
        "developer-green",
        "developer",
        "orchestrator",
        "planner",
        "refactoring",
    ];
    assert_role_owners("progress", &["next-step", "orchestrator"]);
    assert_role_owners("verification", &verify);
}

#[test]
fn lifecycle_risks_reach_every_clean_code_role_once() {
    assert_fragment_owners("lifecycle", DESIGN);
}

const DECISION_WRITERS: &[&str] = &["decision", "java-planner", "rust-planner"];
const PLANNERS: &[&str] = &["java-planner", "rust-planner"];

#[test]
fn decision_formats_and_standards_have_one_source_each() {
    assert_fragment_owners("decision-format", DECISION_WRITERS);
    let consumers = [DECISION_WRITERS, &["development-setup"]].concat();
    assert_fragment_owners("development-standards", &consumers);
    assert_fragment_owners("planner", PLANNERS);
}

const COORDINATION: &[&str] = &[
    "java-orchestrator",
    "rust-orchestrator",
    "development-setup",
];

#[test]
fn recommendations_distinguish_sequential_agent_reuse_from_parallel_work() {
    let consumers = [DECISION_WRITERS, COORDINATION].concat();
    assert_fragment_owners("resource-guidance", &consumers);
    let guidance = fragment_text("resource-guidance");
    assert!(guidance.contains("Ardışık Red ve Green"));
}

#[test]
fn agents_md_standard_belongs_only_to_agents_md() {
    assert_fragment_owners("agents-md-standard", &["agents-md"]);
}

#[test]
fn law_of_demeter_reaches_green_sequential_refactoring_and_agents_md_only() {
    assert_fragment_owners(
        "law-of-demeter",
        &[
            "agents-md",
            "java-developer-green",
            "rust-developer-green",
            "java-developer",
            "rust-developer",
            "java-refactoring",
            "rust-refactoring",
        ],
    );
}

#[test]
fn local_cli_contract_belongs_only_to_agents_md() {
    assert_fragment_owners("local-cli-contract", &["agents-md"]);
}
