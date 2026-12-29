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
    let path = Path::new(ROOT).join(fragment);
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
    assert_fragment_owners(
        "sub-agent-templates/partials/brief-contract.md",
        &[
            "sub-agent-brief",
            "sub-agent-brief-development",
            "plan-formatter",
            "java-orchestrator",
            "rust-orchestrator",
            "swarm-dispatch",
        ],
    );
    assert_fragment_owners(
        "sub-agent-templates/partials/agent-prompts.md",
        &[
            "sub-agent-brief-development",
            "plan-formatter",
            "java-orchestrator",
            "rust-orchestrator",
        ],
    );
    assert_fragment_owners(
        "sub-agent-templates/partials/development-brief.md",
        &[
            "sub-agent-brief-development",
            "plan-formatter",
            "java-orchestrator",
            "rust-orchestrator",
        ],
    );
    assert_role_owners(
        "skill-sources/partials/development/developer-scope.md",
        &["developer-red", "developer-green", "developer"],
    );
    assert_role_owners(
        "skill-sources/partials/development/developer-red.md",
        &["developer-red", "developer"],
    );
    assert_role_owners(
        "skill-sources/partials/development/developer-green.md",
        &["developer-green", "developer"],
    );
    assert_role_owners(
        "skill-sources/partials/development/developer-sequential.md",
        &["developer"],
    );
    assert_fragment_owners(
        "skill-sources/partials/development/closure.md",
        &[
            "java-developer",
            "rust-developer",
            "java-orchestrator",
            "rust-orchestrator",
            "verify-and-ship",
        ],
    );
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
    let solid_owners = [DESIGN, &["solid-clean"]].concat();
    assert_fragment_owners("skill-sources/partials/clean-code/solid.md", &solid_owners);
    for fragment in [
        "skill-sources/partials/clean-code/design-principles.md",
        "skill-sources/partials/clean-code/dependency-boundaries.md",
    ] {
        assert_fragment_owners(fragment, DESIGN);
    }
}

const CODING_RULES: &[(&str, &str)] = &[
    (
        "skill-sources/partials/clean-code/objects-and-data.md",
        "demeter-clean",
    ),
    (
        "skill-sources/partials/clean-code/error-handling.md",
        "errors-clean",
    ),
    (
        "skill-sources/partials/clean-code/null-safety.md",
        "errors-clean",
    ),
    (
        "skill-sources/partials/clean-code/names-and-functions.md",
        "naming-clean",
    ),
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
    for &(fragment, lens) in CODING_RULES {
        let owners = [CODING, &[lens]].concat();
        assert_fragment_owners(fragment, &owners);
    }
    let mut concurrency_owners = [
        CODING,
        TESTS,
        &[
            "clean-code-test-refactoring",
            "clean-code-refactoring",
            "java-refactoring",
            "rust-refactoring",
            "concurrency-clean",
        ],
    ]
    .concat();
    concurrency_owners.sort_unstable();
    concurrency_owners.dedup();
    assert_fragment_owners(
        "skill-sources/partials/clean-code/concurrency.md",
        &concurrency_owners,
    );
    assert_fragment_owners("skill-sources/partials/clean-code/design-tests.md", TESTS);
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
    (
        "skill-sources/partials/clean-code/refactor-common.md",
        &[PRODUCTION, TEST_REFACTORING],
    ),
    (
        "skill-sources/partials/clean-code/refactor-checklist.md",
        &[PRODUCTION],
    ),
    (
        "skill-sources/partials/clean-code/code-smells.md",
        &[PRODUCTION, "smells-clean"],
    ),
    (
        "skill-sources/partials/clean-code/complexity.md",
        &[PRODUCTION, "smells-clean"],
    ),
    (
        "skill-sources/partials/clean-code/test-refactor-checklist.md",
        &[TEST_REFACTORING],
    ),
    (
        "skill-sources/partials/clean-code/first.md",
        &[
            "clean-code-tests",
            TEST_REFACTORING,
            "java-developer-red",
            "rust-developer-red",
            "first-clean",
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
    assert_fragment_owners(
        "skill-sources/partials/writing/markdown-review.md",
        MARKDOWN_REVIEW,
    );
    assert_fragment_owners(
        "skill-sources/partials/writing/notes-review.md",
        NOTES_REVIEW,
    );
}

#[test]
fn examples_stay_in_their_language() {
    assert_fragment_owners(
        "skill-sources/partials/java/java-test-example.md",
        &["java-developer-red", "java-developer"],
    );
    assert_fragment_owners(
        "skill-sources/partials/rust/rust-test-example.md",
        &["rust-developer-red", "rust-developer"],
    );
    assert_fragment_owners(
        "skill-sources/partials/java/java-architectural-constraints.md",
        &["java-developer-green", "java-developer", "java-refactoring"],
    );
    assert_fragment_owners(
        "skill-sources/partials/java/java-boundary-tests.md",
        &["java-developer-red", "java-developer", "java-refactoring"],
    );
    assert_fragment_owners(
        "skill-sources/partials/rust/rust-architectural-constraints.md",
        &["rust-developer-green", "rust-developer", "rust-refactoring"],
    );
    assert_fragment_owners(
        "skill-sources/partials/rust/rust-boundary-tests.md",
        &["rust-developer-red", "rust-developer", "rust-refactoring"],
    );
}

#[test]
fn routing_and_verification_have_independent_scopes() {
    let verify = [
        "java-developer-red",
        "rust-developer-red",
        "java-developer-green",
        "rust-developer-green",
        "java-developer",
        "rust-developer",
        "java-orchestrator",
        "rust-orchestrator",
        "java-planner",
        "rust-planner",
        "java-refactoring",
        "rust-refactoring",
        "verify-and-ship",
        "review-recent-work",
    ];
    assert_role_owners(
        "skill-sources/partials/development/progress.md",
        &["next-step", "orchestrator"],
    );
    assert_fragment_owners(
        "skill-sources/partials/development/verification.md",
        &verify,
    );
}

#[test]
fn lifecycle_risks_reach_every_clean_code_role_once() {
    let owners = [DESIGN, &["concurrency-clean"]].concat();
    assert_fragment_owners("skill-sources/partials/clean-code/lifecycle.md", &owners);
}

const DECISION_WRITERS: &[&str] = &["decision", "java-planner", "rust-planner"];
const PLANNERS: &[&str] = &["java-planner", "rust-planner"];

#[test]
fn decision_formats_and_standards_have_one_source_each() {
    assert_fragment_owners(
        "skill-sources/partials/development/decision-format.md",
        &["decision", "plan-formatter"],
    );
    assert_fragment_owners(
        "skill-sources/partials/development/plan-templates.md",
        &["plan-formatter"],
    );
    let consumers = [DECISION_WRITERS, &["development-setup"]].concat();
    assert_fragment_owners(
        "skill-sources/partials/development/development-standards.md",
        &consumers,
    );
    assert_fragment_owners("skill-sources/partials/development/planner.md", PLANNERS);
}

const COORDINATION: &[&str] = &[
    "java-orchestrator",
    "rust-orchestrator",
    "development-setup",
];

#[test]
fn recommendations_distinguish_sequential_agent_reuse_from_parallel_work() {
    let consumers = [DECISION_WRITERS, COORDINATION].concat();
    assert_fragment_owners(
        "skill-sources/partials/development/resource-guidance.md",
        &consumers,
    );
    let guidance = fragment_text("skill-sources/partials/development/resource-guidance.md");
    assert!(guidance.contains("Ardışık Red ve Green"));
}

#[test]
fn agents_md_standard_belongs_only_to_agents_md() {
    assert_fragment_owners(
        "agents-md/partials/agents-md-standard.md",
        &["agents-md", "agents-md-dev-launcher"],
    );
}

#[test]
fn law_of_demeter_reaches_green_sequential_refactoring_and_agents_md_only() {
    assert_fragment_owners(
        "skill-sources/partials/clean-code/law-of-demeter.md",
        &[
            "agents-md",
            "agents-md-dev-launcher",
            "java-developer-green",
            "rust-developer-green",
            "java-developer",
            "rust-developer",
            "java-refactoring",
            "rust-refactoring",
            "demeter-clean",
        ],
    );
}

#[test]
fn local_cli_contract_belongs_only_to_agents_md() {
    assert_fragment_owners(
        "agents-md/partials/local-cli-contract.md",
        &["agents-md", "agents-md-dev-launcher"],
    );
}

#[test]
fn dev_launcher_tools_belong_only_to_agents_md_dev_launcher() {
    assert_fragment_owners(
        "dev-launcher/partials/dev-launcher-tools.md",
        &["agents-md-dev-launcher"],
    );
}

#[test]
fn agents_md_interview_belongs_only_to_agents_md() {
    assert_fragment_owners(
        "agents-md/partials/agents-md-interview.md",
        &["agents-md", "agents-md-dev-launcher"],
    );
}

#[test]
fn architectural_constraints_reach_clean_code_design_and_agents_md_only() {
    let owners = [
        DESIGN,
        &[
            "thinking-before-coding",
            "java-thinking-before-coding",
            "java-planner",
            "rust-thinking-before-coding",
            "rust-planner",
            "agents-md",
            "agents-md-dev-launcher",
            "constraints-clean",
        ],
    ]
    .concat();
    assert_fragment_owners(
        "skill-sources/partials/clean-code/architectural-constraints.md",
        &owners,
    );
}
