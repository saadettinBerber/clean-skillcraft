use super::{Role, RoleArg, validate_brief};

fn codes(text: &str, role: RoleArg, inline_method: bool) -> Vec<&'static str> {
    validate_brief(text, "test.md", role, inline_method)
        .findings
        .into_iter()
        .map(|finding| finding.code)
        .collect()
}

#[test]
fn infers_role_from_skill_header() {
    let blind = "/clean-code-test-readability BR-1 — neutral scope\n- **Mode** — read-only; write scope: none\n- **Read scope** — `tests/a.rs`\n- **Report** — summary";
    let refactor = "/rust-refactoring R1 — D1 Y1\n- **Intent** — clarity\n- **Changes** — a..b; delivery: local only\n- **Scope** — read scope: `a`; write scope: `a`\n- **Verification** — `cargo test`";
    let dev = "/java-developer-red D1 · Y1 — reject empty\n- **Read scope** — `a`\n- **Write scope** — `b`\n- **Delivery** — local only";
    let general = "/codebase-research SEC-1 — audit auth\n- **Read scope** — `a`\n- **Write scope** — none\n- **Delivery** — local only";

    assert_eq!(
        validate_brief(blind, "t", RoleArg::Auto, false).role,
        Role::BlindRead
    );
    assert_eq!(
        validate_brief(refactor, "t", RoleArg::Auto, false).role,
        Role::Refactor
    );
    assert_eq!(
        validate_brief(dev, "t", RoleArg::Auto, false).role,
        Role::Development
    );
    assert_eq!(
        validate_brief(general, "t", RoleArg::Auto, false).role,
        Role::General
    );
}

#[test]
fn ignores_generics_and_comparisons_in_placeholder_check() {
    let brief = "\
/rust-developer-green D1 — Handle Result<T, E> cleanly
- **Read scope** — `src/lib.rs` with Option<String>, Vec<u8> and Map<String, List<Integer>>
- **Write scope** — `src/lib.rs`
- **Delivery** — local only
- **Constraints** — Accept when x < y and t2 > t1 and a <= b; skip foo::<u32>()";

    assert!(codes(brief, RoleArg::Auto, false).is_empty());
}

#[test]
fn flags_template_placeholders_and_markers() {
    for snippet in [
        "<assigned-skill>",
        "<work-and-step-id>",
        "<base>",
        "<branch>",
        "<taban>",
        "<worktree, branch>",
        "<role ...>",
        "{{include:foo.md}}",
        "TBD",
        "TODO",
    ] {
        let brief = format!(
            "/codebase-research T1 — check {snippet}\n- **Read scope** — `a`\n- **Write scope** — none\n- **Delivery** — local only"
        );
        let found = codes(&brief, RoleArg::Auto, false);
        assert!(
            found.contains(&"unresolved-placeholder"),
            "expected placeholder for {snippet}, got {found:?}"
        );
    }
}

#[test]
fn allows_inline_method_when_flag_is_set() {
    let brief = "Task without slash\n- **Read scope** — `a`\n- **Write scope** — none\n- **Delivery** — local only";
    assert_eq!(codes(brief, RoleArg::Auto, false), vec!["first-char-slash"]);
    assert!(codes(brief, RoleArg::Auto, true).is_empty());
}

#[test]
fn blind_read_plan_and_decision_refs_emit_single_finding() {
    for reference in ["docs/plans/d1.md", "decision.md"] {
        let brief = format!(
            "/clean-code-test-readability BR-1 — neutral suite\n\
             - **Mode** — read-only; write scope: none\n\
             - **Read scope** — `tests/a.rs`\n\
             Check {reference}\n\
             - **Report** — inferred behaviors"
        );
        assert_eq!(
            codes(&brief, RoleArg::Auto, false),
            vec!["plan-or-decision-reference"],
            "unexpected findings for {reference}"
        );
    }
}

#[test]
fn skips_placeholders_inside_fenced_code_blocks_and_resumes_after_close() {
    let clean = "\
/codebase-research T1 — document template
- **Read scope** — `a`
- **Write scope** — none
- **Delivery** — local only
```markdown
<placeholder>
TODO: example
{{foo}}
~~~
```
  ~~~~text
  <inner-placeholder>
  ```
  TBD
  ~~~~";
    assert!(codes(clean, RoleArg::Auto, false).is_empty());

    let after_fence = "\
/codebase-research T1 — document template
- **Read scope** — `a`
- **Write scope** — none
- **Delivery** — local only
```text
<ignored>
TODO
```
<base>";
    let report = validate_brief(after_fence, "t", RoleArg::Auto, false);
    assert_eq!(report.findings.len(), 1);
    assert_eq!(report.findings[0].code, "unresolved-placeholder");
    assert_eq!(report.findings[0].line, Some(9));

    let inline_backticks = "\
/codebase-research T1 — check ```<base>``` inline
- **Read scope** — `a`
- **Write scope** — none
- **Delivery** — local only";
    assert_eq!(
        codes(inline_backticks, RoleArg::Auto, false),
        vec!["unresolved-placeholder"]
    );
}

#[test]
fn ignores_common_html_tags_without_weakening_placeholder_checks() {
    let clean = "\
/codebase-research T1 — formatting check
- **Read scope** — `a` <br> <br/> <br /> <details><summary>note</summary><sup>1</sup><kbd>Ctrl</kbd></details>
- **Write scope** — none
- **Delivery** — local only";
    assert!(codes(clean, RoleArg::Auto, false).is_empty());

    let mixed = "\
/codebase-research T1 — formatting check
- **Read scope** — `a` <details><summary>note</summary> for <branch></details>
- **Write scope** — none
- **Delivery** — local only";
    assert_eq!(
        codes(mixed, RoleArg::Auto, false),
        vec!["unresolved-placeholder"]
    );
}
