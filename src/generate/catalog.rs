//! Declaration order is generation order. Derived skills reference their input by name.
use super::SkillSpec;

macro_rules! catalog {
    ($($id:ident: $name:literal, $core:expr, $layers:expr $(, $template:expr)?;)+) => {
        $(pub(super) const $id: &SkillSpec = &SkillSpec {
            core: $core,
            layers: $layers,
            template: catalog!(@template $name $(, $template)?),
            output: concat!("skills/", $name, "/SKILL.md"),
        };)+
        pub(super) const SKILLS: [&SkillSpec; [$($id),+].len()] = [$($id),+];
    };
    (@template $name:literal) => {
        concat!("skill-sources/templates/", $name, ".template.md")
    };
    (@template $name:literal, $template:expr) => {
        $template
    };
}

pub(super) const DEVELOPMENT_LAYERS: &[&str] = &[
    TESTS.template,
    CODING.template,
    PRODUCTION_REFACTORING.template,
    TEST_REFACTORING.template,
    REFACTORING.template,
];
const REFACTORING_LAYERS: &[&str] = &[PRODUCTION_REFACTORING.template, TEST_REFACTORING.template];
const SIMPLE: &str = "skills/simple/SKILL.md";

catalog! {
    RESEARCH: "thinking-before-coding", "skills/codebase-research/SKILL.md", &[];

    DEVELOPMENT_SETUP: "development-setup", RESEARCH.core, &[];
    AGENTS_MD: "agents-md", RESEARCH.core, &[], "agents-md/templates/agents-md.template.md";
    AGENTS_MD_DEV_LAUNCHER: "agents-md-dev-launcher", AGENTS_MD.output, &[], "dev-launcher/templates/agents-md-dev-launcher.template.md";
    DECISION: "decision", "skill-sources/cores/decision-management.md", &[];
    PLAN_FORMATTER: "plan-formatter", "skill-sources/cores/plan-formatting.md", &[];
    SUB_AGENT_BRIEF: "sub-agent-brief", "skill-sources/cores/sub-agent-brief.md", &[], "sub-agent-templates/templates/sub-agent-brief.template.md";
    SUB_AGENT_BRIEF_DEVELOPMENT: "sub-agent-brief-development", "skill-sources/cores/sub-agent-brief.md", &[], "sub-agent-templates/templates/sub-agent-brief-development.template.md";

    PRINCIPLES: "clean-code-principles", "skill-sources/cores/clean-code-principles.md", &[];
    FORMATTING: "clean-code-formatting", PRINCIPLES.output, &[];
    READABILITY: "clean-code-test-readability", FORMATTING.output, &[];
    TESTS: "clean-code-tests", FORMATTING.output, &[];
    CODING: "clean-code-coding", FORMATTING.output, &[];
    PRODUCTION_REFACTORING: "clean-code-production-refactoring", FORMATTING.output, &[];
    TEST_REFACTORING: "clean-code-test-refactoring", FORMATTING.output, &[];
    REFACTORING: "clean-code-refactoring", FORMATTING.output, REFACTORING_LAYERS;

    JAVA_THINKING: "java-thinking-before-coding", RESEARCH.output, &[];
    JAVA_PLANNER: "java-planner", JAVA_THINKING.output, &[];
    JAVA_REFACTORING: "java-refactoring", REFACTORING.output, &[];
    JAVA_DEVELOPER_RED: "java-developer-red", TESTS.output, &[];
    JAVA_DEVELOPER_GREEN: "java-developer-green", CODING.output, &[];
    JAVA_DEVELOPER: "java-developer", FORMATTING.output, DEVELOPMENT_LAYERS;
    JAVA_PLAN_REVIEW: "java-plan-review", "skill-sources/cores/plan-review.md", &[];
    JAVA_ORCHESTRATOR: "java-orchestrator", "skill-sources/cores/orchestrator.md", &[];
    JAVA_NEXT_STEP: "java-next-step", "skill-sources/cores/next-step.md", &[];

    RUST_THINKING: "rust-thinking-before-coding", RESEARCH.output, &[];
    RUST_PLANNER: "rust-planner", RUST_THINKING.output, &[];
    RUST_REFACTORING: "rust-refactoring", REFACTORING.output, &[];
    RUST_DEVELOPER_RED: "rust-developer-red", TESTS.output, &[];
    RUST_DEVELOPER_GREEN: "rust-developer-green", CODING.output, &[];
    RUST_DEVELOPER: "rust-developer", FORMATTING.output, DEVELOPMENT_LAYERS;
    RUST_PLAN_REVIEW: "rust-plan-review", "skill-sources/cores/plan-review.md", &[];
    RUST_ORCHESTRATOR: "rust-orchestrator", "skill-sources/cores/orchestrator.md", &[];
    RUST_NEXT_STEP: "rust-next-step", "skill-sources/cores/next-step.md", &[];

    CRAFTING: "skill-crafting", "skill-sources/cores/skill-design.md", &[];

    READABLE: "readable", SIMPLE, &[];
    BASIC_MAKE_NOTES: "basic-make-notes", READABLE.output, &[];
    TURKISH_WRITING: "turkish-writing", SIMPLE, &[];
    MARKDOWN_PAGE: "markdown-page", SIMPLE, &[];
    GENERATE_MARKDOWN: "generate-markdown", MARKDOWN_PAGE.output, &[TURKISH_WRITING.template];
    GENERATE_MARKDOWN_WITH_REVIEW: "generate-markdown-with-review", GENERATE_MARKDOWN.output, &[];
    VISUAL_VERIFICATION: "visual-verification", SIMPLE, &[];
    VERIFIED_NOTES: "verified-notes", GENERATE_MARKDOWN_WITH_REVIEW.output, &[];
    VERIFIED_NOTES_REVIEWER: "verified-notes-reviewer", SIMPLE, &[];

    CONFIRM_UNDERSTANDING: "confirm-understanding", SIMPLE, &[];
    VERIFY_AND_SHIP: "verify-and-ship", "skill-sources/cores/verify-and-ship.md", &[];
    CLEAN_CODE_CITED_REVIEW: "clean-code-cited-review", PRINCIPLES.core, &[];
    REVIEW_RECENT_WORK: "review-recent-work", RESEARCH.core, &[];
    SWARM_DISPATCH: "swarm-dispatch", "skill-sources/cores/swarm-dispatch.md", &[];
    AUDIT_CONCERNS: "audit-concerns", RESEARCH.core, &[];
    ASK_SS: "ask-ss", "skill-sources/cores/ask-ss.md", &[];

    FIRST_CLEAN: "first-clean", CLEAN_CODE_CITED_REVIEW.output, &[];
    CONSTRAINTS_CLEAN: "constraints-clean", CLEAN_CODE_CITED_REVIEW.output, &[];
    SOLID_CLEAN: "solid-clean", CLEAN_CODE_CITED_REVIEW.output, &[];
    DEMETER_CLEAN: "demeter-clean", CLEAN_CODE_CITED_REVIEW.output, &[];
    ERRORS_CLEAN: "errors-clean", CLEAN_CODE_CITED_REVIEW.output, &[];
    SMELLS_CLEAN: "smells-clean", CLEAN_CODE_CITED_REVIEW.output, &[];
    CONCURRENCY_CLEAN: "concurrency-clean", CLEAN_CODE_CITED_REVIEW.output, &[];
    NAMING_CLEAN: "naming-clean", CLEAN_CODE_CITED_REVIEW.output, &[];
    DECISION_CLEAN: "decision-clean", CLEAN_CODE_CITED_REVIEW.output, &[];
}
