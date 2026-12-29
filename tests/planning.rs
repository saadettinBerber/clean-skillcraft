const JAVA: &str = include_str!("../skills/java-planner/SKILL.md");
const RUST: &str = include_str!("../skills/rust-planner/SKILL.md");
const DECISION_EXAMPLE: &str = include_str!("../docs/decision-example.md");

#[track_caller]
fn split_at_marker<'a>(text: &'a str, marker: &str) -> (&'a str, &'a str) {
    text.split_once(marker)
        .unwrap_or_else(|| panic!("missing skill marker {marker:?}"))
}

#[track_caller]
fn template<'a>(skill: &'a str, section: &str) -> &'a str {
    skill
        .split("````markdown")
        .skip(1)
        .map(|block| split_at_marker(block, "````").0)
        .find(|doc| doc.contains(section))
        .unwrap_or_else(|| panic!("no template contains {section:?}"))
}

fn constraint_field(line: &str) -> bool {
    let label = line.trim_start_matches(['#', '|', ' ', '-', '*']);
    label.starts_with("Kısıt")
}

fn english_constraint_field(line: &str) -> bool {
    let label = line.trim_start_matches(['#', '|', ' ', '-', '*']);
    label.starts_with("Constraints")
}

fn check_decision(summary: &str) {
    assert!(summary.contains("| Yazılım kaygıları |"));
    assert!(!summary.lines().any(constraint_field), "{summary}");
}

#[test]
fn decision_summaries_only_point_to_concern_sources() {
    check_decision(DECISION_EXAMPLE);
    let formatter = standalone("plan-formatter");
    check_decision(template(&formatter, "## Geliştirme standartları"));
}

#[test]
fn each_item_has_one_constraint_table() {
    let formatter = standalone("plan-formatter");
    let item = template(&formatter, "## Test sınırı");
    assert_eq!(item.matches("| Kısıt ve kaynak |").count(), 1);
}

#[test]
fn a_scoped_agent_receives_the_applicable_constraint() {
    for name in [
        "sub-agent-brief-development",
        "plan-formatter",
        "java-orchestrator",
        "rust-orchestrator",
    ] {
        let skill = standalone(name);
        let brief = template(&skill, "/<assigned-skill>");
        assert!(brief.lines().any(english_constraint_field), "{name}");
    }
}

const REFACTOR_RULES: [&str; 5] = [
    "| Bağımlılık yönü",
    "| Kod kokuları",
    "| İş kuralı",
    "| Testler FIRST",
    "| Testlerin hataları yakalama",
];

#[test]
fn the_planned_refactor_covers_production_and_test_quality_together() {
    let formatter = standalone("plan-formatter");
    let item = template(&formatter, "## Test sınırı");
    assert_refactor_criteria(item);
}

fn assert_refactor_criteria(item: &str) {
    let (journeys, point) = split_at_marker(item, "## Refactor\n");
    let (criteria, _) = split_at_marker(point, "## Bitiş");
    let check = |rule| assert_only_in_refactor(rule, journeys, criteria);
    REFACTOR_RULES.into_iter().for_each(check);
}

fn assert_only_in_refactor(rule: &str, journeys: &str, criteria: &str) {
    assert_eq!(criteria.matches(rule).count(), 1, "{rule}");
    assert!(!journeys.contains(rule), "{rule}");
}

#[test]
fn both_languages_use_the_same_decision_fields_and_journey_choices() {
    let decision = standalone("decision");
    let formatter = standalone("plan-formatter");
    let section = "## Geliştirme standartları";
    assert_eq!(template(&decision, section), template(&formatter, section));
    [JAVA, RUST].into_iter().for_each(check_standards);
}

fn check_standards(skill: &str) {
    for choice in ["**Tam**", "**Kısa**", "**Az**"] {
        assert_eq!(skill.matches(choice).count(), 1, "{choice}");
    }
}

fn standalone(name: &str) -> String {
    let root = env!("CARGO_MANIFEST_DIR");
    std::fs::read_to_string(format!("{root}/skills/{name}/SKILL.md"))
        .unwrap_or_else(|error| panic!("cannot read {name}: {error}"))
}

#[test]
fn standalone_decisions_share_the_planner_summary_and_preserve_history() {
    let decision = standalone("decision");
    let formatter = standalone("plan-formatter");
    let section = "## Geliştirme standartları";
    assert_eq!(template(&decision, section), template(&formatter, section));
    check_decision_operations(&decision);
}

fn check_decision_operations(decision: &str) {
    assert!(rule(decision, "- **Create**").contains("existing record"));
    let update = rule(decision, "- **Update**");
    assert!(update.contains("Preserve unrelated choices, overrides, status, links and history"));
    assert!(rule(decision, "- **Validate**").contains("validation read-only"));
}

fn rule<'a>(text: &'a str, prefix: &str) -> &'a str {
    text.lines()
        .find(|line| line.starts_with(prefix))
        .unwrap_or_else(|| panic!("missing rule starting with {prefix:?}"))
}

#[test]
fn decision_preserves_document_conventions_and_leaves_plans_to_the_planner() {
    let decision = standalone("decision");
    assert!(decision.contains("Preserve the existing language and layout"));
    assert!(decision.contains("Update plans in place (via `plan-formatter`"));
    assert!(decision.contains("Record the branch and worktree"));
}

#[test]
fn setup_recommends_a_workflow_and_hands_off_approved_choices() {
    let setup = standalone("development-setup");
    let handoff = rule(&setup, "For a requested decision file");
    assert!(handoff.contains("only approved choices and their sources to `/decision`"));
    check_standards(&setup);
}

#[test]
fn setup_limits_compaction_configuration_to_explicit_requests() {
    let setup = standalone("development-setup");
    let heading = "## Configure only on explicit request";
    let (_, mode) = split_at_marker(&setup, heading);
    check_compaction(mode);
}

fn check_compaction(mode: &str) {
    assert!(mode.contains("`model_auto_compact_token_limit`"));
    assert!(mode.contains("model_post_turn_compact_threshold_percent = 50"));
    assert!(mode.contains("model_auto_compact_token_limit_scope = \"total\""));
}

#[test]
fn planners_route_standalone_choices_to_their_owners() {
    for planner in [JAVA, RUST] {
        assert!(planner.contains("/development-setup"));
        assert!(planner.contains("/decision`"));
        assert!(planner.contains("/plan-formatter"));
        for concept in [
            "distinguishing case",
            "guarantee callers must still distinguish",
            "Constraints and protection",
            "mandatory refactor points",
        ] {
            assert!(planner.contains(concept), "missing {concept:?}");
        }
        let (_, planning_section) = split_at_marker(planner, "## Plan, then stop");
        assert!(
            !planning_section.contains("````markdown"),
            "unexpected template fence in planning section"
        );
        for omitted in [
            "## Decision summary",
            "## Test sınırı",
            "### Refactor brief",
            "## Prepare an assigned brief",
            "## Brief development and verification agents",
            "## Sub-agent brief contract",
            "### Blind-read brief",
        ] {
            assert!(!planner.contains(omitted), "unexpected {omitted:?}");
        }
    }
}

#[test]
fn plan_review_accepts_freeform_plans_without_template_findings() {
    for name in ["java-plan-review", "rust-plan-review"] {
        let skill = standalone(name);
        assert!(skill.contains("Free-form plans"), "{name}");
        assert!(
            skill.contains("Do not flag missing Markdown template tables"),
            "{name}"
        );
        assert!(
            skill.contains("ungenerated sub-agent brief files"),
            "{name}"
        );
        assert!(skill.contains("deferred to `plan-formatter`"), "{name}");
    }
}

const RESOURCE_HEADING: &str = "## Choose a workflow within resource limits";
const RESOURCE_SIGNALS: &[&str] = &["disk", "agent slots", "rate limit", "five-hour", "50%"];

#[test]
fn planners_and_orchestrators_allow_staggered_work_with_verified_red() {
    let java = standalone("java-orchestrator");
    let rust = standalone("rust-orchestrator");
    let roles = [JAVA, RUST, &java, &rust];
    roles.into_iter().for_each(check_handoff);
}

fn check_handoff(skill: &str) {
    let (_, rules) = split_at_marker(skill, RESOURCE_HEADING);
    assert!(skill.contains("stagger their starts"));
    assert!(rule(skill, "  2. Before combining").contains("verified Red handoff"));
    check_signals(rules);
}

fn check_signals(rules: &str) {
    for signal in RESOURCE_SIGNALS {
        assert!(rules.contains(signal), "{signal}");
    }
}

#[test]
fn onboarding_investigation_is_read_only() {
    let setup = standalone("development-setup");
    let scope = rule(&setup, "Help a new contributor");
    assert!(scope.contains("investigation read-only"));
    assert!(setup.contains("workspace/core separation"));
    assert!(setup.contains("without modifying machine settings automatically"));
}

#[test]
fn subagent_brief_rules_require_english_and_zero_plan_references() {
    let general_brief = standalone("sub-agent-brief");
    let dev_brief = standalone("sub-agent-brief-development");
    let formatter = standalone("plan-formatter");
    let java_orch = standalone("java-orchestrator");
    let rust_orch = standalone("rust-orchestrator");
    for (name, skill) in [
        ("sub-agent-brief", &general_brief),
        ("sub-agent-brief-development", &dev_brief),
        ("plan-formatter", &formatter),
        ("java-orchestrator", &java_orch),
        ("rust-orchestrator", &rust_orch),
    ] {
        assert_eq!(skill.matches("- **Language:**").count(), 1, "{name}");
        for required in [
            "Write sub-agent prompts, follow-ups and handoffs in English",
            "Never mention or reference external plan, decision or research paths",
            "Inline rationale (multi-source):",
            "domain rule | software concern | architecture/language invariant | coding principle | security/performance/concurrency constraint | project decision",
            "First-character `/` discipline:",
            "byte 0 of the dispatched brief must be `/`",
            "Placeholder-free dispatch gate:",
            "Never dispatch a brief that still contains unresolved placeholders",
            "`local only` (default) or explicit `push authorized`",
            "cannot grant permission to push on its own",
        ] {
            assert!(skill.contains(required), "missing {required:?} in {name}");
        }
    }
    for skill in [JAVA, RUST, &java_orch, &rust_orch] {
        assert!(skill.contains("free of usernames by default"));
        assert!(skill.contains("`4+` files"));
    }
}

#[test]
fn orchestrators_support_two_scale_refactors_and_separate_branch_final() {
    for name in ["java-orchestrator", "rust-orchestrator"] {
        let skill = standalone(name);
        assert!(skill.contains("disjoint file groups"));
        assert!(skill.contains("branch a dedicated worktree from the verified target tip"));
    }
}

#[test]
fn rust_workspace_and_test_support_rules_stay_in_rust_family_only() {
    for name in ["rust-refactoring", "rust-developer"] {
        let skill = standalone(name);
        assert!(skill.contains("Crate boundary · Test support"));
        assert!(skill.contains("Workspace · Core isolation"));
        assert!(skill.contains("default-members"));
    }
    for name in ["java-refactoring", "java-developer"] {
        let skill = standalone(name);
        assert!(!skill.contains("Crate boundary · Test support"));
        assert!(!skill.contains("Workspace · Core isolation"));
    }
}

#[test]
fn developers_question_the_test_in_red_and_the_design_in_green() {
    for language in ["java", "rust"] {
        let skill = standalone(&format!("{language}-developer"));
        let (_, steps) = split_at_marker(&skill, "## Red\n");
        let (red, rest) = split_at_marker(steps, "## Green\n");
        let (green, _) = split_at_marker(rest, "## Commit and report");

        assert_eq!(red.matches("**Counterexample**").count(), 1, "{language}");
        assert_eq!(green.matches("**Design check**").count(), 1, "{language}");

        let red_skill = standalone(&format!("{language}-developer-red"));
        assert_eq!(
            red_skill.matches("**Counterexample**").count(),
            1,
            "{language}-red"
        );
        assert!(!red_skill.contains("## Green\n"), "{language}-red");
        assert!(
            !red_skill.contains("## Refactor on green"),
            "{language}-red"
        );

        let green_skill = standalone(&format!("{language}-developer-green"));
        assert_eq!(
            green_skill.matches("**Design check**").count(),
            1,
            "{language}-green"
        );
        assert!(!green_skill.contains("## Red\n"), "{language}-green");
        assert!(
            !green_skill.contains("## Refactor on green"),
            "{language}-green"
        );
    }
}

#[test]
fn refactor_passes_share_one_investigation_before_any_edits() {
    for name in [
        "clean-code-production-refactoring",
        "clean-code-test-refactoring",
        "clean-code-refactoring",
        "java-developer",
        "java-refactoring",
        "rust-developer",
        "rust-refactoring",
    ] {
        check_investigation(name);
    }
    for name in [
        "clean-code-tests",
        "clean-code-test-readability",
        "clean-code-coding",
        "java-developer-red",
        "rust-developer-red",
        "java-developer-green",
        "rust-developer-green",
    ] {
        assert!(!standalone(name).contains("## Refactor on green"), "{name}");
    }
}

fn check_investigation(name: &str) {
    let skill = standalone(name);
    let method = include_str!("../skill-sources/partials/clean-code/refactor-common.md").trim();
    assert_eq!(skill.matches(method).count(), 1, "{name}");

    let mut remaining = method;
    for step in ["Discover", "Challenge", "Evaluate", "Refactor", "Verify"] {
        let label = format!("**{step}**");
        remaining = split_at_marker(remaining, &label).1;
    }
}

#[test]
fn scoped_briefs_distinguish_read_access_from_edit_ownership() {
    for name in [
        "sub-agent-brief",
        "sub-agent-brief-development",
        "plan-formatter",
        "java-orchestrator",
        "rust-orchestrator",
    ] {
        let skill = standalone(name);
        let brief = template(&skill, "/<assigned-skill>");
        assert!(brief.contains("**Read scope**"), "{name}");
        assert!(brief.contains("**Write scope**"), "{name}");
    }
    for language in ["java", "rust"] {
        for role in [
            "developer-red",
            "developer-green",
            "developer",
            "refactoring",
            "orchestrator",
        ] {
            let name = format!("{language}-{role}");
            let skill = standalone(&name);
            assert!(skill.contains("**Read scope**"), "{name}");
            assert!(skill.contains("**Write scope**"), "{name}");
        }
    }
}

#[test]
fn planners_carry_the_distinguishing_case_and_guarantee_into_each_journey() {
    let formatter = standalone("plan-formatter");
    let item = template(&formatter, "## Test sınırı");
    let (_, steps) = split_at_marker(item, "**Red** `<test>`");
    let (red, rest) = split_at_marker(steps, "**Green**");
    let (green, _) = split_at_marker(rest, "**Refactor**");

    assert!(red.contains("**Ayırt edici örnek**"));
    assert!(green.contains("**Korunacak güvence**"));

    for planner in [JAVA, RUST] {
        assert!(planner.contains("distinguishing case"));
        assert!(planner.contains("guarantee callers must still distinguish"));
    }
}

#[test]
fn planners_and_leads_send_the_same_refactor_context_in_both_languages() {
    let formatter = standalone("plan-formatter");
    let brief = template(&formatter, "/<refactoring skill> <point>");
    check_refactor_context(brief);

    for role in [
        "sub-agent-brief-development",
        "plan-formatter",
        "java-orchestrator",
        "rust-orchestrator",
    ] {
        let skill = standalone(role);
        assert_eq!(skill.matches(brief).count(), 1, "{role}");
        assert!(
            skill.contains("Blind readers receive only tests and the code they reach"),
            "{role}"
        );
        assert!(
            skill.contains("Any scoped developer or refactor agent may consult explicitly listed, verified read-only project sources or `kb` banks while keeping plans and decision files closed"),
            "{role}"
        );
        let (_, blind_section) = split_at_marker(&skill, "### Blind-read brief");
        assert!(
            blind_section.contains("Do **not** include `Intent`, `Acceptance criteria`, `Decisions & rationale`, `Constraints`, `Sources`, commit messages, plan paths or decision-file paths"),
            "{role}"
        );
        let blind_template = template(blind_section, "/clean-code-test-readability");
        for allowed in ["**Mode**", "**Read scope**", "**Checklist**", "**Report**"] {
            assert!(
                blind_template.contains(allowed),
                "missing {allowed:?} in {role}"
            );
        }
        for forbidden in [
            "**Intent**",
            "**Acceptance criteria**",
            "**Decisions & rationale**",
            "**Constraints**",
            "**Sources**",
        ] {
            assert!(
                !blind_template.contains(forbidden),
                "unexpected {forbidden:?} in {role} blind-read template"
            );
        }
    }

    for role in [
        "sub-agent-brief-development",
        "plan-formatter",
        "java-orchestrator",
        "rust-orchestrator",
        "java-refactoring",
        "rust-refactoring",
        "java-developer",
        "rust-developer",
        "java-developer-red",
        "rust-developer-red",
        "java-developer-green",
        "rust-developer-green",
    ] {
        let skill = standalone(role);
        assert!(
            !skill.contains("Other scoped agents need no bank access"),
            "stale bank restriction in {role}"
        );
    }

    for role in ["java-refactoring", "rust-refactoring"] {
        let skill = standalone(role);
        assert!(
            skill.contains("consult only its supplied rules and any read-only project sources or `kb` banks it lists"),
            "{role}"
        );
        assert!(
            skill.contains("without opening plans, decision files or unlisted external sources"),
            "{role}"
        );
    }
}

fn check_refactor_context(brief: &str) {
    for field in [
        "Intent",
        "Changes",
        "Constraints",
        "Sources",
        "Scope",
        "Verification",
    ] {
        assert_eq!(brief.matches(&format!("**{field}**")).count(), 1, "{field}");
    }
    for preconceived in ["**Trace**", "**Assumptions to check**"] {
        assert!(!brief.contains(preconceived), "{preconceived}");
    }
}

#[test]
fn scoped_developers_can_trace_a_dependency_before_the_refactor_step() {
    for (role, marker) in [
        ("java-developer", "## Red\n"),
        ("rust-developer", "## Red\n"),
        ("java-developer-red", "## Red\n"),
        ("rust-developer-red", "## Red\n"),
        ("java-developer-green", "## Green\n"),
        ("rust-developer-green", "## Green\n"),
    ] {
        let skill = standalone(role);
        let (assignment, _) = split_at_marker(&skill, marker);

        assert!(
            assignment.contains(
                "callers, dependencies and any read-only sources explicitly listed in the brief"
            ),
            "{role}"
        );
        assert!(assignment.contains("assigned files or symbols"), "{role}");
    }
}

#[test]
fn agents_md_covers_root_nested_tools_and_read_only_audit() {
    let skill = standalone("agents-md");
    for required in [
        "Root `AGENTS.md` sections",
        "Nested module `AGENTS.md`",
        "--json",
        "--dry-run",
        "Tell, Don't Ask",
        "show <id> --full --json",
        "stale",
        "dependents",
        "stop without editing files",
        "`0`",
        "`1`",
        "`2`",
        "`3`",
        "Interactive setup interview (create or update)",
        "Skip it completely in read-only review or audit mode.",
        "Silent evidence scan first",
        "3 short grouped Q&A rounds with recommended defaults",
        "Group 1 — Scope, `docs/` layout & language",
        "Group 2 — Knowledge sources, deterministic tools & architectural constraints",
        "Group 3 — Parallel workflow, Git discipline & decision boundaries",
        "Structure over convention (Clean Code, Ch. 17, G27, p. 301)",
        "Guard the boundary with a test (Clean Code, Ch. 8, p. 120)",
        "Add constraints early",
        "Explicit gaps over silent prose",
    ] {
        assert!(skill.contains(required), "{required}");
    }
    for forbidden in [
        "ArchUnit",
        "import-linter",
        "no-restricted-imports",
        "cargo tree",
    ] {
        assert!(
            !skill.contains(forbidden),
            "unexpected {forbidden:?} in agents-md"
        );
    }

    for name in ["java-developer-red", "java-developer", "java-refactoring"] {
        let java = standalone(name);
        assert!(java.contains("ArchUnit"), "missing ArchUnit in {name}");
        for forbidden in ["cargo tree", "import-linter", "no-restricted-imports"] {
            assert!(
                !java.contains(forbidden),
                "unexpected {forbidden:?} in {name}"
            );
        }
    }
    let java_green = standalone("java-developer-green");
    for forbidden in [
        "ArchUnit",
        "cargo tree",
        "import-linter",
        "no-restricted-imports",
    ] {
        assert!(
            !java_green.contains(forbidden),
            "unexpected {forbidden:?} in java-developer-green"
        );
    }
    for name in [
        "rust-developer-red",
        "rust-developer-green",
        "rust-developer",
        "rust-refactoring",
    ] {
        let rust = standalone(name);
        assert!(rust.contains("cargo tree"), "missing cargo tree in {name}");
        for forbidden in ["ArchUnit", "import-linter", "no-restricted-imports"] {
            assert!(
                !rust.contains(forbidden),
                "unexpected {forbidden:?} in {name}"
            );
        }
    }

    let setup = standalone("development-setup");
    assert!(setup.contains("/agents-md"));

    let example = include_str!("../agents-md/examples/agents-md-example.md");
    for section in [
        "Belgeler ve kararlar",
        "Mimari, dil ve modül sınırları",
        "Geliştirme kaynakları ve yerel araçlar",
        "Skill akışı",
        "Alt ajan görev kuralları",
        "Geliştirme süreci, Git disiplini ve doğrulama",
        "Alt modül `AGENTS.md` örneği",
        "Tell, Don't Ask",
        "--dry-run",
        "<proje-cli>",
        "Yazılım kaygıları tutarlılık ve güncellik kuralları",
        "Kod ve test hizası",
        "Bağlantı, bağımlılık ve dizin bütünlüğü",
        "Çelişki ve tekrar denetimi",
        "Doğrulayıcı / yeniden üretim adımı",
        "Çalıştırılabilir mimari kısıt örnekleri (few-shot)",
        "ArchUnit paket / SDK sınırı",
        "Modül bağımlılık sınırı",
        "Gap: henüz otomatik enforcer kapısı yok",
    ] {
        assert!(example.contains(section), "{section}");
    }
    let standard = include_str!("../agents-md/partials/agents-md-standard.md");
    for required in [
        "Concerns authority and location",
        "Four-point add/update/remove consistency & freshness gate",
        "code and test alignment",
        "link, dependency and index integrity",
        "conflict and duplication check",
        "configured validator/rebuild step",
        "never hand-edit generated outputs",
        "executable architectural constraints",
        "few-shot workspace examples",
        "prose-only architectural or dependency rules that lack an automated structural/test gate",
    ] {
        assert!(standard.contains(required), "{required} in standard");
    }
    let interview = include_str!("../agents-md/partials/agents-md-interview.md");
    for (rel_path, content) in [
        ("agents-md/partials/agents-md-standard.md", standard),
        ("agents-md/partials/agents-md-interview.md", interview),
        ("agents-md/examples/agents-md-example.md", example),
    ] {
        let lower = content.to_ascii_lowercase();
        assert!(
            !lower.contains("knowledge-bank") && !lower.contains("kb_no_update_check"),
            "unexpected kb lock-in in {rel_path}"
        );
        let has_kb_word = content
            .split(|ch: char| !ch.is_alphanumeric())
            .any(|word| word.eq_ignore_ascii_case("kb"));
        assert!(!has_kb_word, "unexpected kb word lock-in in {rel_path}");
    }
    assert!(
        !skill.contains("dev-launcher"),
        "unexpected dev-launcher in agents-md"
    );
    assert!(
        !interview.contains("dev-launcher"),
        "unexpected dev-launcher in agents-md-interview"
    );
    assert!(
        !example.contains("dev-launcher"),
        "unexpected dev-launcher in agents-md-example"
    );
}

#[test]
fn agents_md_dev_launcher_extends_agents_md_with_verified_toolchain() {
    let skill = standalone("agents-md-dev-launcher");
    for required in [
        "dev-launcher-cli",
        "list --json",
        "status --json",
        "doctor --json",
        "kb",
        "coding-principles",
        "clean-software-concerns",
        "clean-skillcraft",
        "law-of-demeter",
        "check-it",
        "dsh-bridge",
        "dshctl",
        "notion-page",
        "Never auto-install or auto-update tools",
        "command -v <binary>",
        "Pair `dev-launcher-cli list --json` and `dev-launcher-cli status --json` with actual `PATH` verification",
        "`dsh-bridge` → `dshctl`",
        "${XDG_DATA_HOME:-$HOME/.local/share}/knowledge-bank",
        "Group 2 (knowledge sources, deterministic tools & architectural constraints)",
        "default profile",
        "**mandatory**",
        "**optional**",
        "**recorded as a gap**",
        "**excluded**",
        "Root `AGENTS.md` sections",
        "stop without editing files",
        "missing",
        "stale",
        "depends-on",
        "dependents",
        "show <id> --full --json",
        "kb <bank> render",
        "KB_NO_UPDATE_CHECK=1",
        "html/",
    ] {
        assert!(skill.contains(required), "{required}");
    }

    let dev_example = include_str!("../dev-launcher/examples/agents-md-dev-launcher-example.md");
    for required in [
        "missing",
        "stale",
        "depends-on",
        "dependents",
        "show <id> --full --json",
        "kb <bank> render",
        "KB_NO_UPDATE_CHECK=1",
        "html/",
        "command -v kb law-of-demeter check-it dshctl notion-page clean-skillcraft",
        "${XDG_DATA_HOME:-$HOME/.local/share}/knowledge-bank",
        "`dsh-bridge` → `dshctl`",
        "Group 2",
        "**zorunlu**",
        "**opsiyonel**",
        "**boşluk olarak kayıtlı**",
        "**hariç**",
        "Mimari ve kalite kısıt kapıları (ör. Rust workspace)",
        "cargo tree -p <domain-crate> -e normal --prefix none",
        "cargo test --locked --test architecture_boundaries",
        "check-it --since <taban> --strict",
        "law-of-demeter --rust Cargo.toml --package <domain-crate>",
        "Eksik araç raporlama örneği",
    ] {
        assert!(
            dev_example.contains(required),
            "missing {required:?} in dev-launcher example"
        );
    }

    let sources = include_str!("../skill-sources/partials/development/sources.md");
    for required in [
        "missing --json",
        "stale --json",
        "depends-on <id> --json",
        "dependents <id> --json",
        "show <id> --full --json",
        "kb <bank> render",
        "KB_NO_UPDATE_CHECK=1",
        "without hand-editing `html/`",
    ] {
        assert!(
            sources.contains(required),
            "missing {required:?} in sources.md"
        );
    }

    let root = env!("CARGO_MANIFEST_DIR");
    for rel_path in [
        "dev-launcher/partials/dev-launcher-tools.md",
        "dev-launcher/examples/agents-md-dev-launcher-example.md",
        "skills/agents-md-dev-launcher/SKILL.md",
    ] {
        let content = std::fs::read_to_string(format!("{root}/{rel_path}"))
            .unwrap_or_else(|error| panic!("cannot read {rel_path}: {error}"));
        let lower = content.to_ascii_lowercase();
        for forbidden in ["rpb-data", "atctrsim"] {
            assert!(
                !lower.contains(forbidden),
                "found {forbidden:?} in {rel_path}"
            );
        }
        let has_rpb_word = content
            .split(|ch: char| !ch.is_alphanumeric())
            .any(|word| word.eq_ignore_ascii_case("rpb"));
        assert!(!has_rpb_word, "found word \"rpb\" in {rel_path}");
    }
}

#[test]
fn closure_enforces_four_point_concerns_consistency_gate() {
    for name in [
        "java-developer",
        "rust-developer",
        "java-orchestrator",
        "rust-orchestrator",
    ] {
        let skill = standalone(name);
        for required in [
            "for read-only sources report proposed changes",
            "all four consistency and freshness checks",
            "code and test alignment",
            "link, dependency and index integrity",
            "conflict and duplication check",
            "configured validator or rebuild step without hand-editing generated views",
        ] {
            assert!(skill.contains(required), "missing {required:?} in {name}");
        }
    }
}

fn assert_no_project_leaks(content: &str, label: &str) {
    let forbidden = ["rpb-data", "atctrsim", "dshctl", "check-it"];
    let lower = content.to_ascii_lowercase();
    for leak in forbidden {
        assert!(!lower.contains(leak), "found {leak:?} in {label}");
    }
    let has_rpb_word = content
        .split(|ch: char| !ch.is_alphanumeric())
        .any(|word| word.eq_ignore_ascii_case("rpb"));
    assert!(!has_rpb_word, "found word \"rpb\" in {label}");
}

#[test]
fn project_specific_names_do_not_leak_into_skills_or_example() {
    let root = env!("CARGO_MANIFEST_DIR");
    let files = [
        "skill-sources/partials/development/sources.md",
        "skill-sources/partials/development/planner.md",
        "skill-sources/partials/clean-code/architectural-constraints.md",
        "skill-sources/partials/clean-code/law-of-demeter.md",
        "skill-sources/partials/java/java-architectural-constraints.md",
        "skill-sources/partials/java/java-boundary-tests.md",
        "skill-sources/partials/rust/rust-architectural-constraints.md",
        "skill-sources/partials/rust/rust-boundary-tests.md",
        "agents-md/partials/local-cli-contract.md",
        "agents-md/partials/agents-md-standard.md",
        "skills/thinking-before-coding/SKILL.md",
        "skills/java-thinking-before-coding/SKILL.md",
        "skills/java-planner/SKILL.md",
        "skills/rust-thinking-before-coding/SKILL.md",
        "skills/rust-planner/SKILL.md",
        "skills/agents-md/SKILL.md",
        "skills/plan-formatter/SKILL.md",
        "skills/sub-agent-brief/SKILL.md",
        "skills/sub-agent-brief-development/SKILL.md",
        "sub-agent-templates/partials/brief-contract.md",
        "sub-agent-templates/partials/development-brief.md",
        "sub-agent-templates/examples/sub-agent-brief-example.md",
        "sub-agent-templates/examples/sub-agent-brief-development-example.md",
        "skills/java-developer-red/SKILL.md",
        "skills/java-developer-green/SKILL.md",
        "skills/java-developer/SKILL.md",
        "skills/rust-developer-red/SKILL.md",
        "skills/rust-developer-green/SKILL.md",
        "skills/rust-developer/SKILL.md",
        "skills/java-refactoring/SKILL.md",
        "skills/rust-refactoring/SKILL.md",
        "agents-md/examples/agents-md-example.md",
    ];
    for rel_path in files {
        let content = std::fs::read_to_string(format!("{root}/{rel_path}"))
            .unwrap_or_else(|error| panic!("cannot read {rel_path}: {error}"));
        assert_no_project_leaks(&content, rel_path);
    }
}

#[test]
fn law_of_demeter_reaches_production_writers_and_refactorers_only() {
    for owner in [
        "agents-md",
        "agents-md-dev-launcher",
        "demeter-clean",
        "java-developer-green",
        "rust-developer-green",
        "java-developer",
        "rust-developer",
        "java-refactoring",
        "rust-refactoring",
    ] {
        let skill = standalone(owner);
        for required in [
            "Tell, Don't Ask",
            "hybrid",
            "4-way decision rule",
            "hidden multi-responsibility types",
            "method explosion",
            "Extract a cohesive collaborator or value object",
            "narrow read/DTO boundary",
            "avoid speculative splits",
        ] {
            assert!(skill.contains(required), "missing {required:?} in {owner}");
        }
    }

    for excluded in ["java-developer-red", "rust-developer-red"] {
        let skill = standalone(excluded);
        for forbidden in [
            "Tell, Don't Ask",
            "hybrid",
            "4-way decision rule",
            "method explosion",
            "narrow read/DTO boundary",
            "avoid speculative splits",
        ] {
            assert!(
                !skill.contains(forbidden),
                "unexpected {forbidden:?} in {excluded}"
            );
        }
    }
}

#[test]
fn green_design_check_guards_against_dumping_unrelated_responsibilities() {
    for name in [
        "java-developer",
        "rust-developer",
        "java-developer-green",
        "rust-developer-green",
    ] {
        let skill = standalone(name);
        for required in [
            "Choose the smallest change that satisfies the contract and preserves the architecture.",
            "never justifies dumping unrelated responsibilities",
            "extract a cohesive collaborator within scope",
            "defer splitting to the scheduled refactor",
        ] {
            assert!(skill.contains(required), "missing {required:?} in {name}");
        }
    }
    for isolated_green in ["java-developer-green", "rust-developer-green"] {
        assert!(
            !standalone(isolated_green).contains("## Refactor on green"),
            "unexpected Refactor section in {isolated_green}"
        );
    }
}

#[test]
fn refactor_checklist_ties_envy_and_navigation_to_cohesion() {
    for name in [
        "clean-code-production-refactoring",
        "clean-code-refactoring",
        "java-developer",
        "java-refactoring",
        "rust-developer",
        "rust-refactoring",
    ] {
        let skill = standalone(name);
        for required in [
            "**Envy and navigation:**",
            "check **Reason to change** and **Cohesion**",
            "extract a cohesive collaborator rather than dumping unrelated concerns onto one type",
        ] {
            assert!(skill.contains(required), "missing {required:?} in {name}");
        }
    }
}

#[test]
fn next_step_routes_new_workflow_skills() {
    for (name, red, green) in [
        (
            "java-next-step",
            "java-developer-red",
            "java-developer-green",
        ),
        (
            "rust-next-step",
            "rust-developer-red",
            "rust-developer-green",
        ),
    ] {
        let skill = standalone(name);
        for required in [
            "Format an approved plan into repository decision, plan and brief templates",
            "`plan-formatter`",
            "Write or audit a root or nested `AGENTS.md` guide",
            "`agents-md`",
            "`agents-md-dev-launcher`",
            "Draft, update or audit a standalone sub-agent brief",
            "`sub-agent-brief`",
            "`sub-agent-brief-development`",
            "Red developer or Green developer",
            "Approved free-form plan needs repository decision, item plan or brief files",
            red,
            green,
        ] {
            assert!(skill.contains(required), "missing {required:?} in {name}");
        }
    }
}

#[test]
fn architectural_constraints_propagate_to_design_and_split_red_green() {
    let neutral = include_str!("../skill-sources/partials/clean-code/architectural-constraints.md");
    for forbidden in [
        "ArchUnit",
        "cargo tree",
        "import-linter",
        "no-restricted-imports",
        "rpb",
        "check-it",
        "dshctl",
    ] {
        assert!(
            !neutral.contains(forbidden),
            "unexpected {forbidden:?} in architectural-constraints.md"
        );
    }
    let has_kb_word = neutral
        .split(|ch: char| !ch.is_alphanumeric())
        .any(|word| word.eq_ignore_ascii_case("kb"));
    assert!(
        !has_kb_word,
        "unexpected kb word in architectural-constraints.md"
    );

    for name in [
        "thinking-before-coding",
        "java-thinking-before-coding",
        "java-planner",
        "rust-thinking-before-coding",
        "rust-planner",
    ] {
        let skill = standalone(name);
        for required in [
            "Team memory is not an enforcement mechanism",
            "Structure over convention (Clean Code, Ch. 17, G27, p. 301)",
            "Guard the boundary with a test (Clean Code, Ch. 8, p. 120)",
            "co-change",
            "exhaustive",
            "Add constraints early",
            "Explicit gaps over silent prose",
        ] {
            assert!(skill.contains(required), "missing {required:?} in {name}");
        }
        for forbidden in [
            "ArchUnit",
            "cargo tree",
            "import-linter",
            "no-restricted-imports",
        ] {
            assert!(
                !skill.contains(forbidden),
                "unexpected {forbidden:?} in {name}"
            );
        }
    }

    for planner in [JAVA, RUST] {
        assert!(planner.contains("compile-time exhaustiveness construct"));
        assert!(planner.contains("automated boundary/parity test"));
    }

    for name in ["java-developer-red", "java-developer", "java-refactoring"] {
        let skill = standalone(name);
        for required in ["ArchUnit", "Java 11+", "co-change/parity"] {
            assert!(skill.contains(required), "missing {required:?} in {name}");
        }
    }
    for name in ["java-developer-green", "java-developer", "java-refactoring"] {
        let skill = standalone(name);
        for required in [
            "Java 21+",
            "Java 17–20",
            "sealed",
            "package-private",
            "OrderEvent",
            "law-of-demeter",
        ] {
            assert!(skill.contains(required), "missing {required:?} in {name}");
        }
    }
    let java_red = standalone("java-developer-red");
    for forbidden in ["package-private", "sealed", "law-of-demeter"] {
        assert!(
            !java_red.contains(forbidden),
            "unexpected {forbidden:?} in java-developer-red"
        );
    }

    for name in ["rust-developer-red", "rust-developer", "rust-refactoring"] {
        let skill = standalone(name);
        for required in [
            "tests/architecture_boundaries.rs",
            "tests/domain_language.rs",
            "cargo tree",
            "co-change/parity",
        ] {
            assert!(skill.contains(required), "missing {required:?} in {name}");
        }
    }
    for name in ["rust-developer-green", "rust-developer", "rust-refactoring"] {
        let skill = standalone(name);
        for required in [
            "pub(crate)",
            "enum OrderEvent",
            "cargo tree",
            "law-of-demeter",
        ] {
            assert!(skill.contains(required), "missing {required:?} in {name}");
        }
    }
    let rust_red = standalone("rust-developer-red");
    for forbidden in ["pub(crate)", "law-of-demeter"] {
        assert!(
            !rust_red.contains(forbidden),
            "unexpected {forbidden:?} in rust-developer-red"
        );
    }
}

#[test]
fn human_only_shortcut_skills_enforce_boundaries_and_stay_project_agnostic() {
    let root = env!("CARGO_MANIFEST_DIR");
    let shortcuts = [
        "confirm-understanding",
        "verify-and-ship",
        "review-recent-work",
        "swarm-dispatch",
        "audit-concerns",
        "ask-ss",
    ];

    for name in shortcuts {
        let skill = standalone(name);
        assert!(
            skill.contains("\ndisable-model-invocation: true\n"),
            "missing disable-model-invocation in {name}"
        );
        let sidecar = std::fs::read_to_string(format!("{root}/skills/{name}/agents/openai.yaml"))
            .unwrap_or_else(|error| panic!("cannot read sidecar for {name}: {error}"));
        assert!(
            sidecar.contains("allow_implicit_invocation: false"),
            "missing allow_implicit_invocation: false in {name}"
        );

        assert_no_project_leaks(&skill, name);
    }

    let confirm = standalone("confirm-understanding");
    for required in [
        "**Goal**",
        "**Scope and exclusions**",
        "**Key assumptions**",
        "**Open questions or decisions**",
        "**Write and stop boundaries**",
        "Never edit files",
        "Never run mutating commands",
        "Never design an implementation",
        "Never invoke other skills",
    ] {
        assert!(
            confirm.contains(required),
            "missing {required:?} in confirm-understanding"
        );
    }

    let ship = standalone("verify-and-ship");
    for required in [
        "git diff --cached",
        "GIT_AUTHOR_IDENT",
        "GIT_COMMITTER_IDENT",
        "72 characters",
        "git ls-remote",
        "git rev-parse HEAD",
        "local only",
        "Stop immediately on the first failing gate",
        "force-push",
        "all four consistency and freshness checks",
    ] {
        assert!(
            ship.contains(required),
            "missing {required:?} in verify-and-ship"
        );
    }

    let cited = standalone("clean-code-cited-review");
    assert!(
        !cited.contains("disable-model-invocation:"),
        "clean-code-cited-review should be model-invocable"
    );
    assert!(
        !std::path::Path::new(&format!(
            "{root}/skills/clean-code-cited-review/agents/openai.yaml"
        ))
        .exists(),
        "clean-code-cited-review should not have agents/openai.yaml"
    );
    for required in [
        "show <id> --full --json",
        "shorthand rule codes return zero hits",
        "concept terms or page-number search",
        "`unverified`",
        "strictly read-only review",
    ] {
        assert!(
            cited.contains(required),
            "missing {required:?} in clean-code-cited-review"
        );
    }
    assert_no_project_leaks(&cited, "clean-code-cited-review");

    let recent = standalone("review-recent-work");
    for required in [
        "git status",
        "git diff",
        "git log -n <N>",
        "clean-code-cited-review",
        "`ready`",
        "`fix before ship`",
        "`follow-up`",
        "Never edit files or mutate Git state",
    ] {
        assert!(
            recent.contains(required),
            "missing {required:?} in review-recent-work"
        );
    }

    let dispatch = standalone("swarm-dispatch");
    for required in [
        "disjoint file ownership",
        "workspace: \"share\"",
        "`inherit`",
        "self-contained English briefs",
        "independent read-only verifier",
        "Never let two authors edit the same file",
        "Never push remotely unless explicitly authorized",
        "## Sub-agent brief contract",
    ] {
        assert!(
            dispatch.contains(required),
            "missing {required:?} in swarm-dispatch"
        );
    }

    let audit = standalone("audit-concerns");
    for required in [
        "${XDG_DATA_HOME:-$HOME/.local/share}/knowledge-bank",
        "stale --json",
        "show <id> --full --json",
        "`git_failed`",
        "missing --json",
        "depends-on <id> --json",
        "dependents <id> --json",
        "search \"<text>\" --json",
        "html/",
        "never run `kb <bank> render`",
        "never hand-edit generated `html/`",
    ] {
        assert!(
            audit.contains(required),
            "missing {required:?} in audit-concerns"
        );
    }

    let ask_ss = standalone("ask-ss");
    for required in [
        ".clean-skillcraft-source.json",
        "Cargo.toml",
        "<lang>-*",
        "only if the user asks how to use",
        "Never edit files",
        "invoke another skill",
        "java-next-step",
        "rust-next-step",
        "## Live skill-selection contract",
    ] {
        assert!(ask_ss.contains(required), "missing {required:?} in ask-ss");
    }
    assert!(
        !ask_ss.contains("notes.md"),
        "ask-ss should not inherit simple's file-editing example"
    );
    let core_pos = ask_ss.find("## Live skill-selection contract").unwrap();
    let stop_pos = ask_ss.find("## Hard stop").unwrap();
    assert!(
        core_pos < stop_pos,
        "ask-ss core contract must precede ## Hard stop"
    );
}

#[test]
fn topic_clean_lenses_inherit_cited_review_contract_and_stay_project_agnostic() {
    let root = env!("CARGO_MANIFEST_DIR");
    let lenses: &[(&str, &[&str])] = &[
        (
            "first-clean",
            &[
                "FIRST for behavior tests",
                "Fast",
                "Independent",
                "Repeatable",
                "Self-Validating",
                "Timely",
            ],
        ),
        (
            "constraints-clean",
            &[
                "Enforce architectural constraints automatically",
                "Structure over convention (Clean Code, Ch. 17, G27, p. 301)",
                "Guard the boundary with a test (Clean Code, Ch. 8, p. 120)",
                "co-change/parity",
            ],
        ),
        (
            "solid-clean",
            &[
                "Apply SOLID to a concrete change",
                "Single responsibility (SRP)",
                "Open/closed (OCP)",
                "Liskov substitution (LSP)",
                "Interface segregation (ISP)",
                "Dependency inversion (DIP)",
            ],
        ),
        (
            "demeter-clean",
            &[
                "Law of Demeter and static-analysis findings",
                "Objects and data structures",
                "Tell, Don't Ask",
                "hybrid",
                "law-of-demeter",
                "SRP & cohesion check:",
                "cohesive collaborator/value object or narrow read boundary",
            ],
        ),
        (
            "errors-clean",
            &[
                "Error handling",
                "Missing values and null safety",
                "Domain vs infrastructure failures",
                "omitted field from an explicit `null`",
            ],
        ),
        (
            "smells-clean",
            &[
                "Diagnose production code smells",
                "Assess control flow and complexity",
                "Cyclomatic complexity",
                "Cognitive complexity",
                "Long Method",
                "Duplicated Code",
            ],
        ),
        (
            "concurrency-clean",
            &[
                "Concurrency and thread safety",
                "Trace the risks of a change",
                "Partial failure",
                "Concurrent access",
                "Resource growth",
                "Ownership and disposal",
            ],
        ),
        (
            "naming-clean",
            &[
                "Intention-revealing names",
                "Searchable & meaningfully distinct",
                "Consistent team vocabulary",
                "Single level of abstraction",
                "Hidden side effects",
                "command-query separation",
                "Parameter lists",
            ],
        ),
        (
            "decision-clean",
            &[
                "Supporting principles",
                "Counterbalancing principles",
                "Verdict & boundaries",
                "unverified",
            ],
        ),
    ];

    for &(name, focused_markers) in lenses {
        let skill = standalone(name);
        assert!(
            !skill.contains("disable-model-invocation:"),
            "{name} should be model-invocable"
        );
        assert!(
            !std::path::Path::new(&format!("{root}/skills/{name}/agents/openai.yaml")).exists(),
            "{name} should not have agents/openai.yaml"
        );

        for inherited in [
            "show <id> --full --json",
            "shorthand rule codes return zero hits",
            "concept terms or page-number search",
            "`unverified`",
            "strictly read-only review",
        ] {
            assert!(
                skill.contains(inherited),
                "missing inherited rule {inherited:?} in {name}"
            );
        }

        for marker in focused_markers {
            assert!(
                skill.contains(marker),
                "missing focused lens marker {marker:?} in {name}"
            );
        }

        assert_no_project_leaks(&skill, name);
    }
}

#[test]
fn new_clean_code_rules_reach_their_intended_owners() {
    for owner in ["naming-clean", "clean-code-coding"] {
        let skill = standalone(owner);
        for marker in [
            "Names and responsibilities",
            "Inputs and effects",
            "Ban flag and selector arguments",
            "mutable local control-flow flags",
            "strict Command–Query Separation",
        ] {
            assert!(skill.contains(marker), "missing {marker:?} in {owner}");
        }
    }

    let errors = standalone("errors-clean");
    for marker in [
        "Extract `try/catch` blocks & error handling is one thing",
        "Special Case Pattern",
        "Don't pass `null`",
    ] {
        assert!(
            errors.contains(marker),
            "missing {marker:?} in errors-clean"
        );
    }

    let smells = standalone("smells-clean");
    for marker in [
        "Anti-Goodhart & Threshold-Compression Trap",
        "Mutable Control-Flow Flag",
        "Hidden Temporal Coupling",
        "Commented-Out Code",
    ] {
        assert!(
            smells.contains(marker),
            "missing {marker:?} in smells-clean"
        );
    }

    let prod_refactor = standalone("clean-code-production-refactoring");
    for marker in [
        "Anti-Lift-and-Shift",
        "Mandatory mechanical sweep",
        "Selector / flag parameters",
        "Near-cap classes",
    ] {
        assert!(
            prod_refactor.contains(marker),
            "missing {marker:?} in clean-code-production-refactoring"
        );
    }

    for owner in ["clean-code-tests", "concurrency-clean"] {
        let skill = standalone(owner);
        for marker in [
            "Test concurrent code thoroughly",
            "Separate concurrency from domain logic",
            "Design bounded shutdown early",
        ] {
            assert!(skill.contains(marker), "missing {marker:?} in {owner}");
        }
    }

    for owner in ["java-orchestrator", "rust-orchestrator", "swarm-dispatch"] {
        let skill = standalone(owner);
        for marker in [
            "4+` files or multi-concern reviews",
            "naming-clean",
            "smells-clean",
            "errors-clean",
            "solid-clean",
            "demeter-clean",
            "concurrency-clean",
            "first-clean",
            "constraints-clean",
        ] {
            assert!(skill.contains(marker), "missing {marker:?} in {owner}");
        }
    }
}
