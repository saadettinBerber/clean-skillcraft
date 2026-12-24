use super::super::catalog::{
    ASK_SS, CODING, CRAFTING, FORMATTING, JAVA_DEVELOPER, JAVA_DEVELOPER_GREEN, JAVA_DEVELOPER_RED,
    JAVA_NEXT_STEP, JAVA_ORCHESTRATOR, JAVA_PLAN_REVIEW, JAVA_PLANNER, JAVA_REFACTORING,
    JAVA_THINKING, PRINCIPLES, PRODUCTION_REFACTORING, READABILITY, REFACTORING, RESEARCH,
    SWARM_DISPATCH, TEST_REFACTORING, TESTS, VERIFY_AND_SHIP,
};
use super::super::{
    Mode::{Check, Write},
    SKILLS, SkillSpec,
    render::MARKER,
    update,
};
use std::{fs, path::Path};
use tempfile::{TempDir, tempdir};

pub(super) const CORE: &str = RESEARCH.core;
pub(super) const TEMPLATE: &str = RESEARCH.template;
pub(super) const OUTPUT: &str = RESEARCH.output;
pub(super) const CORE_TEXT: &str = "---\nname: codebase-research\ndescription: Research code.\n---\n\n## Research\n\nFollow callers.\n\n```text\n---\nexample\n```\n";
pub(super) const TEMPLATE_TEXT: &str = "---\nname: thinking-before-coding\ndescription: Think before coding.\n---\n\n# Think before coding\n\n{{core}}\n\n## Plan\n\nDefine success.\n";
const PRINCIPLES_CORE_TEXT: &str = "---\nname: principles-core\n---\n\n## Principles\n";
const PRINCIPLES_TEMPLATE_TEXT: &str = "---\nname: clean-code-principles\ndescription: Keep code clear.\n---\n\n{{core}}\n\nGive each part a clear responsibility.\n";
const FORMATTING_TEMPLATE_TEXT: &str = "---\nname: clean-code-formatting\ndescription: Format clear code.\n---\n\n{{core}}\n\n## Formatting\n\nKeep related code close.\n";
const READABILITY_TEMPLATE_TEXT: &str = "---\nname: clean-code-test-readability\ndescription: Review test readability.\n---\n\n{{core}}\n\n## Readability\n\nExplain behavior through tests.\n";
pub(super) const TESTS_TEMPLATE_TEXT: &str = "---\nname: clean-code-tests\ndescription: Write clear tests.\n---\n\n{{core}}\n\n## Tests\n\nTest observable behavior.\n";
const CODING_TEMPLATE_TEXT: &str = "---\nname: clean-code-coding\ndescription: Write clear code.\n---\n\n{{core}}\n\n## Coding\n\nMake behavior visible.\n";
const PRODUCTION_TEMPLATE_TEXT: &str = "---\nname: clean-code-production-refactoring\ndescription: Refactor code.\n---\n\n{{core}}\n\n## Production\n\nKeep tests fixed.\n";
const TEST_REFACTOR_TEMPLATE_TEXT: &str = "---\nname: clean-code-test-refactoring\ndescription: Refactor tests.\n---\n\n{{core}}\n\n## Test refactor\n\nKeep production fixed.\n";
const REFACTORING_TEMPLATE_TEXT: &str = "---\nname: clean-code-refactoring\ndescription: Simplify code and tests.\n---\n\n{{core}}\n\n## Refactoring\n\nPreserve behavior.\n";
const JAVA_THINKING_TEMPLATE_TEXT: &str = "---\nname: java-thinking-before-coding\ndescription: Research a Java change.\n---\n\n{{core}}\n\n## Java research\n\nRead the concerns bank.\n";
const JAVA_PLANNER_TEMPLATE_TEXT: &str = "---\nname: java-planner\ndescription: Plan a Java change.\n---\n\n{{core}}\n\n## Java plan\n\nWrite decision.md.\n";
const JAVA_REFACTORING_TEMPLATE_TEXT: &str = "---\nname: java-refactoring\ndescription: Refactor Java code.\n---\n\n{{core}}\n\n## Java checklist\n\nCheck variables, functions, classes and logic.\n";
const JAVA_DEVELOPER_RED_TEMPLATE_TEXT: &str = "---\nname: java-developer-red\ndescription: Write a failing Java Red test.\n---\n\n## Red\n\nHand off failure evidence.\n\n{{core}}\n";
const JAVA_DEVELOPER_GREEN_TEMPLATE_TEXT: &str = "---\nname: java-developer-green\ndescription: Implement a Java Green change.\n---\n\n## Green\n\nPass tests on the same revision.\n\n{{core}}\n";
const JAVA_DEVELOPER_TEMPLATE_TEXT: &str = "---\nname: java-developer\ndescription: Develop Java in small journeys.\n---\n\n## Workflow\n\nTest, code, refactor, verify.\n\n{{core}}\n";
const PLAN_REVIEW_CORE_TEXT: &str = "---\nname: plan-review-core\ndescription: Review a plan.\n---\n\n## Review\n\nUse one lens per agent.\n";
const JAVA_PLAN_REVIEW_TEMPLATE_TEXT: &str = "---\nname: java-plan-review\ndescription: Review a Java plan.\n---\n\n# Review a Java plan\n\n{{core}}\n";
const ORCHESTRATOR_CORE_TEXT: &str = "---\nname: orchestrator-core\ndescription: Orchestrate a change.\n---\n\n## Orchestrate\n\nVerify before merging.\n";
const JAVA_ORCHESTRATOR_TEMPLATE_TEXT: &str = "---\nname: java-orchestrator\ndescription: Orchestrate a Java change.\n---\n\n# Orchestrate a Java change\n\n{{core}}\n";
const NEXT_STEP_CORE_TEXT: &str = "---\nname: next-step-core\ndescription: Name the next step.\n---\n\n## Next step\n\nRead the traces.\n";
const JAVA_NEXT_STEP_TEMPLATE_TEXT: &str = "---\nname: java-next-step\ndescription: Name the next Java step.\ndisable-model-invocation: true\n---\n\n# Java next step\n\n{{core}}\n";

const DESIGN_CORE_TEXT: &str =
    "---\nname: skill-design\ndescription: Design a skill.\n---\n\nChoose one responsibility.\n";
const CRAFTING_TEMPLATE_TEXT: &str = "---\nname: skill-crafting\ndescription: Craft a skill.\n---\n\n{{core}}\n\nRegister the decorator.\n";

const FIXTURE_SOURCES: &[(&str, &str)] = &[
    (CORE, CORE_TEXT),
    (
        super::super::catalog::DECISION.core,
        "---\nname: decision-management\n---\n\nPreserve history.\n",
    ),
    (
        super::super::catalog::PLAN_FORMATTER.core,
        "---\nname: plan-formatting\n---\n\nFormat approved plans.\n",
    ),
    (
        super::super::catalog::SUB_AGENT_BRIEF.core,
        "---\nname: sub-agent-brief\n---\n\nDraft or audit self-contained briefs.\n",
    ),
    (
        VERIFY_AND_SHIP.core,
        "---\nname: verify-and-ship-core\ndescription: Verify and ship.\n---\n\n## Verify and ship\n\nStop on the first failing gate.\n",
    ),
    (
        SWARM_DISPATCH.core,
        "---\nname: swarm-dispatch-core\ndescription: Delegate parallel work.\n---\n\n## Delegate\n\nAssign disjoint file ownership.\n",
    ),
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
    (
        JAVA_DEVELOPER_RED.template,
        JAVA_DEVELOPER_RED_TEMPLATE_TEXT,
    ),
    (
        JAVA_DEVELOPER_GREEN.template,
        JAVA_DEVELOPER_GREEN_TEMPLATE_TEXT,
    ),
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
        ASK_SS.core,
        "---\nname: ask-ss-core\ndescription: Discover and recommend skills.\n---\n\n## Live skill-selection contract\n\nRecommend concisely.\n",
    ),
    (
        "skills/simple/SKILL.md",
        "---\nname: simple\n---\n\nWrite clearly.\n",
    ),
];

pub(super) fn fixture() -> TempDir {
    let directory = tempdir().unwrap();
    write_sources(directory.path());
    directory
}

fn write_sources(root: &Path) {
    for (relative, content) in FIXTURE_SOURCES {
        write(root, relative, content);
    }
    SKILLS.iter().for_each(|skill| supply_template(root, skill));
}

fn supply_template(root: &Path, skill: &SkillSpec) {
    if !root.join(skill.template).exists() {
        let content = fixture_template(root, skill);
        write(root, skill.template, &content);
    }
}

fn fixture_template(root: &Path, skill: &SkillSpec) -> String {
    let name = skill.output.split('/').nth(1).unwrap();
    template_for_name(root, name)
}

fn template_for_name(root: &Path, name: &str) -> String {
    match name.strip_prefix("rust-") {
        Some(role) => rust_template(root, role),
        None => format!("---\nname: {name}\n---\n\n{MARKER}\n\nApply {name}.\n"),
    }
}

fn rust_template(root: &Path, role: &str) -> String {
    let path = format!("skill-sources/templates/java-{role}.template.md");
    let java = fs::read_to_string(root.join(path)).unwrap();
    java.replace("Java", "Rust").replace("java-", "rust-")
}

pub(super) fn generated_fixture() -> TempDir {
    let directory = fixture();
    generate_all(directory.path());
    directory
}

pub(super) fn generate_all(root: &Path) {
    for skill in SKILLS {
        assert!(update(root, skill, Write).unwrap());
    }
}

pub(super) fn output(root: &Path, skill: &SkillSpec) -> String {
    fs::read_to_string(root.join(skill.output)).unwrap()
}

pub(super) fn refresh_stale(root: &Path, skill: &SkillSpec) -> String {
    assert_stale(root, skill);
    assert!(update(root, skill, Write).unwrap());
    output(root, skill)
}

pub(super) fn write(root: &Path, relative: &str, content: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
}

pub(super) fn assert_stale(root: &Path, skill: &SkillSpec) {
    let before = output(root, skill);
    assert!(update(root, skill, Check).is_err(), "{}", skill.output);
    assert_eq!(output(root, skill), before);
}

pub(super) fn assert_current(root: &Path, skills: &[&SkillSpec]) {
    for skill in skills {
        assert!(!update(root, skill, Check).unwrap(), "{}", skill.output);
    }
}

pub(super) fn assert_invalid_update(root: &Path, skill: &SkillSpec) {
    let before = output(root, skill);
    assert!(update(root, skill, Write).is_err(), "{}", skill.output);
    assert_eq!(output(root, skill), before);
}

pub(super) fn replace(root: &Path, path: &str, (old, new): (&str, &str)) {
    let original = fs::read_to_string(root.join(path)).unwrap();
    assert!(original.contains(old), "{path} does not contain {old}");
    write(root, path, &original.replace(old, new));
}
