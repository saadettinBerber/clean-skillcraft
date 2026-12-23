use serde_json::Value;
use std::{
    fs,
    io::Write,
    path::Path,
    process::{Command, Output, Stdio},
};
use tempfile::tempdir;

fn checkout() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_clean-skillcraft"))
}

fn run_args(args: &[&str]) -> Output {
    cli().args(args).output().unwrap()
}

fn run_stdin(args: &[&str], input: &[u8]) -> Output {
    let mut child = cli()
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}

fn parse_json(output: &Output) -> Value {
    serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!(
            "invalid json: {error}\nstdout={}\nstderr={}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

fn extract_fenced_blocks(markdown: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut current: Option<String> = None;
    for line in markdown.lines() {
        if line == "````markdown" {
            current = Some(String::new());
            continue;
        }
        if line == "````" {
            if let Some(block) = current.take() {
                blocks.push(block);
            }
            continue;
        }
        if let Some(block) = current.as_mut() {
            if !block.is_empty() {
                block.push('\n');
            }
            block.push_str(line);
        }
    }
    assert!(current.is_none(), "unclosed markdown fence");
    blocks
}

fn assert_valid_example(name: &str, content: &str, expected_role: &str) {
    let temp = tempdir().unwrap();
    let file = temp.path().join(name);
    fs::write(&file, content).unwrap();
    let path_str = file.to_str().unwrap();

    let human = run_args(&["check-brief", path_str]);
    assert_eq!(
        human.status.code(),
        Some(0),
        "{name} human stdout={} stderr={}",
        String::from_utf8_lossy(&human.stdout),
        String::from_utf8_lossy(&human.stderr)
    );

    let json_out = run_args(&["check-brief", path_str, "--json"]);
    assert_eq!(
        json_out.status.code(),
        Some(0),
        "{name} json stdout={} stderr={}",
        String::from_utf8_lossy(&json_out.stdout),
        String::from_utf8_lossy(&json_out.stderr)
    );
    let report = parse_json(&json_out);
    assert_eq!(report["ok"], true, "{name}: {report}");
    assert_eq!(report["role"], expected_role, "{name}: {report}");
    assert_eq!(
        report["findings"].as_array().unwrap().len(),
        0,
        "{name}: {report}"
    );
}

fn assert_finding_code(input: &[u8], extra_args: &[&str], expected_role: &str, code: &str) {
    let mut args = vec!["check-brief", "--stdin", "--json"];
    args.extend_from_slice(extra_args);
    let output = run_stdin(&args, input);
    assert_eq!(
        output.status.code(),
        Some(1),
        "expected exit 1 for {code}, got {:?}, stdout={}, stderr={}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let report = parse_json(&output);
    assert_eq!(report["ok"], false, "{report}");
    assert_eq!(report["role"], expected_role, "{report}");
    let codes: Vec<&str> = report["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|finding| finding["code"].as_str().unwrap())
        .collect();
    assert!(
        codes.contains(&code),
        "expected {code} in {codes:?} ({report})"
    );
}

#[test]
fn all_six_repository_example_briefs_pass_with_expected_roles() {
    let general_path = checkout().join("sub-agent-templates/examples/sub-agent-brief-example.md");
    let general_blocks = extract_fenced_blocks(&fs::read_to_string(general_path).unwrap());
    assert_eq!(general_blocks.len(), 2);
    assert_valid_example("general-1.md", &general_blocks[0], "general");
    assert_valid_example("general-2.md", &general_blocks[1], "general");

    let dev_path =
        checkout().join("sub-agent-templates/examples/sub-agent-brief-development-example.md");
    let dev_blocks = extract_fenced_blocks(&fs::read_to_string(dev_path).unwrap());
    assert_eq!(dev_blocks.len(), 4);
    assert_valid_example("dev-red.md", &dev_blocks[0], "development");
    assert_valid_example("dev-green.md", &dev_blocks[1], "development");
    assert_valid_example("dev-refactor.md", &dev_blocks[2], "refactor");
    assert_valid_example("dev-blind-read.md", &dev_blocks[3], "blind-read");
}

#[test]
fn missing_or_unreadable_file_returns_exit_code_2() {
    let temp = tempdir().unwrap();
    let missing = temp.path().join("does-not-exist.md");
    let output = run_args(&["check-brief", missing.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(2));
    assert!(!output.stderr.is_empty());

    let dir_output = run_args(&["check-brief", temp.path().to_str().unwrap()]);
    assert_eq!(dir_output.status.code(), Some(2));
    assert!(!dir_output.stderr.is_empty());
}

#[test]
fn empty_and_whitespace_briefs_fail_with_empty_input() {
    assert_finding_code(b"", &[], "general", "empty-input");
    assert_finding_code(b"   \n\t\r\n  ", &[], "general", "empty-input");
}

#[test]
fn first_char_slash_rejects_bom_whitespace_preamble_and_bad_headers() {
    let mut bom = vec![0xEF, 0xBB, 0xBF];
    bom.extend_from_slice(
        b"/codebase-research T1 \xe2\x80\x94 audit\n- **Read scope** `a`\n- **Write scope** none\n- **Delivery** local only",
    );
    assert_finding_code(&bom, &[], "general", "first-char-slash");

    let leading_space = b" /codebase-research T1 \xe2\x80\x94 audit\n- **Read scope** `a`\n- **Write scope** none\n- **Delivery** local only";
    assert_finding_code(leading_space, &[], "general", "first-char-slash");

    let heading = b"# Brief\n/codebase-research T1 \xe2\x80\x94 audit\n- **Read scope** `a`\n- **Write scope** none\n- **Delivery** local only";
    assert_finding_code(heading, &[], "general", "first-char-slash");

    let fence = b"```markdown\n/codebase-research T1 \xe2\x80\x94 audit\n- **Read scope** `a`\n- **Write scope** none\n- **Delivery** local only\n```";
    assert_finding_code(fence, &[], "general", "first-char-slash");

    let bad_skill = b"/BadSkill T1 \xe2\x80\x94 audit\n- **Read scope** `a`\n- **Write scope** none\n- **Delivery** local only";
    assert_finding_code(bad_skill, &[], "general", "first-char-slash");

    let missing_header = b"/codebase-research\n- **Read scope** `a`\n- **Write scope** none\n- **Delivery** local only";
    assert_finding_code(missing_header, &[], "general", "first-char-slash");
}

#[test]
fn inline_method_relaxes_byte_zero_slash_requirement() {
    let brief = b"Task: audit auth module\n- **Read scope** `src/auth.rs`\n- **Write scope** none\n- **Delivery** local only";
    assert_finding_code(brief, &[], "general", "first-char-slash");

    let output = run_stdin(
        &["check-brief", "--stdin", "--inline-method", "--json"],
        brief,
    );
    assert_eq!(output.status.code(), Some(0));
    let report = parse_json(&output);
    assert_eq!(report["ok"], true);
    assert_eq!(report["source"], "stdin");
}

#[test]
fn unresolved_placeholders_are_detected_without_generic_false_positives() {
    let clean = b"/rust-developer-green D1 \xe2\x80\x94 preserve Result<T, E> error kind\n- **Read scope** `src/lib.rs` Option<String> Vec<u8> Map<String, List<Integer>>\n- **Write scope** `src/lib.rs`\n- **Delivery** local only\n- **Constraints** Compare x < y and t2 > t1";
    let ok_out = run_stdin(&["check-brief", "--stdin", "--json"], clean);
    assert_eq!(
        ok_out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&ok_out.stdout)
    );

    for token in [
        "{{include:foo.md}}",
        "TBD",
        "TODO",
        "<assigned-skill>",
        "<work-and-step-id>",
        "<base>",
        "<branch>",
        "<taban>",
        "<worktree, branch>",
        "<role ...>",
    ] {
        let brief = format!(
            "/codebase-research T1 — check {token}\n- **Read scope** `a`\n- **Write scope** none\n- **Delivery** local only"
        );
        assert_finding_code(brief.as_bytes(), &[], "general", "unresolved-placeholder");
    }
}

#[test]
fn plan_or_decision_references_fail_for_scoped_roles() {
    for path in [
        "docs/plans/d1.md",
        "docs/decision.md",
        "decision.md",
        "plans/sub-agent/item.md",
        "plans/research.md",
    ] {
        let dev = format!(
            "/rust-developer-red D1 — reject bad input\n- **Read scope** `src/a.rs` and `{path}`\n- **Write scope** `tests/a.rs`\n- **Delivery** local only"
        );
        assert_finding_code(
            dev.as_bytes(),
            &[],
            "development",
            "plan-or-decision-reference",
        );
    }

    let refactor = b"/rust-refactoring R1 \xe2\x80\x94 D1 Y1\n- **Intent** \xe2\x80\x94 clarity\n- **Changes** \xe2\x80\x94 a..b; see docs/plans/x.md; delivery: local only\n- **Scope** \xe2\x80\x94 read scope: `a`; write scope: `a`\n- **Verification** \xe2\x80\x94 `cargo test`";
    assert_finding_code(refactor, &[], "refactor", "plan-or-decision-reference");

    let blind = b"/clean-code-test-readability BR-1 \xe2\x80\x94 neutral\n- **Mode** \xe2\x80\x94 read-only; write scope: none\n- **Read scope** \xe2\x80\x94 `tests/a.rs` and `decision.md`\n- **Report** \xe2\x80\x94 list behaviors";
    assert_finding_code(blind, &[], "blind-read", "plan-or-decision-reference");
}

#[test]
fn missing_scope_and_missing_delivery_fail_for_non_blind_read_roles() {
    let no_write = b"/codebase-research T1 \xe2\x80\x94 audit\n- **Read scope** `src/a.rs`\n- **Delivery** local only";
    assert_finding_code(no_write, &[], "general", "missing-scope");

    let no_read = b"/codebase-research T1 \xe2\x80\x94 audit\n- **Write scope** `docs/a.md`\n- **Delivery** local only";
    assert_finding_code(no_read, &[], "general", "missing-scope");

    let no_delivery = b"/codebase-research T1 \xe2\x80\x94 audit\n- **Read scope** `src/a.rs`\n- **Write scope** none";
    assert_finding_code(no_delivery, &[], "general", "missing-delivery");

    let push_ok = b"/codebase-research T1 \xe2\x80\x94 audit\n- **Read scope** `src/a.rs`\n- **Write scope** none\n- **Delivery** push authorized to main";
    let output = run_stdin(&["check-brief", "--stdin", "--json"], push_ok);
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn refactor_bias_catches_forbidden_and_missing_sections() {
    let trace = b"/rust-refactoring R1 \xe2\x80\x94 D1\n- **Intent** \xe2\x80\x94 keep logic clear\n- **Changes** \xe2\x80\x94 a..b; delivery: local only\n- **Trace** \xe2\x80\x94 call foo then bar\n- **Scope** \xe2\x80\x94 read scope: `a`; write scope: `a`\n- **Verification** \xe2\x80\x94 `cargo test`";
    assert_finding_code(trace, &[], "refactor", "refactor-bias");

    let assumptions = b"/clean-code-production-refactoring R2 \xe2\x80\x94 D2\n- **Intent** \xe2\x80\x94 keep logic clear\n- **Changes** \xe2\x80\x94 a..b; delivery: local only\n- **Assumptions to check** \xe2\x80\x94 check lock order\n- **Scope** \xe2\x80\x94 read scope: `a`; write scope: `a`\n- **Verification** \xe2\x80\x94 `cargo test`";
    assert_finding_code(assumptions, &[], "refactor", "refactor-bias");

    let missing_verification = b"/rust-refactoring R1 \xe2\x80\x94 D1\n- **Intent** \xe2\x80\x94 keep logic clear\n- **Changes** \xe2\x80\x94 a..b; delivery: local only\n- **Scope** \xe2\x80\x94 read scope: `a`; write scope: `a`";
    assert_finding_code(missing_verification, &[], "refactor", "refactor-bias");
}

#[test]
fn blind_read_leak_catches_forbidden_fields_and_missing_requirements() {
    let missing_mode = b"/clean-code-test-readability BR-1 \xe2\x80\x94 neutral\n- **Read scope** \xe2\x80\x94 `tests/a.rs`\n- **Report** \xe2\x80\x94 inferred behaviors";
    assert_finding_code(missing_mode, &[], "blind-read", "blind-read-leak");

    let missing_report = b"/clean-code-test-readability BR-1 \xe2\x80\x94 neutral\n- **Mode** \xe2\x80\x94 read-only; write scope: none\n- **Read scope** \xe2\x80\x94 `tests/a.rs`";
    assert_finding_code(missing_report, &[], "blind-read", "blind-read-leak");

    let missing_read_scope = b"/clean-code-test-readability BR-1 \xe2\x80\x94 neutral\n- **Mode** \xe2\x80\x94 read-only; write scope: none\n- **Report** \xe2\x80\x94 inferred behaviors";
    assert_finding_code(missing_read_scope, &[], "blind-read", "blind-read-leak");

    for leak in [
        "- **Intent** — explain invoice rule",
        "- **Acceptance criteria** — rejects duplicates",
        "- **Decisions & rationale** — fail fast",
        "- **Decisions and rationale** — fail fast",
        "- **Constraints** — keep API",
        "- **Sources** — none",
        "- **Delivery** — local only",
        "- **Red** — call twice",
        "- **Green** — add variant",
        "- **Refactor** — simplify",
        "- **Expected behavior** — returns error",
        "Consult kb principles before reading",
        "Previous commit message says fixed",
    ] {
        let brief = format!(
            "/clean-code-test-readability BR-1 — neutral suite\n- **Mode** — read-only; write scope: none\n- **Read scope** — `tests/a.rs`\n{leak}\n- **Report** — inferred behaviors"
        );
        assert_finding_code(brief.as_bytes(), &[], "blind-read", "blind-read-leak");
    }

    for path in ["docs/plans/d1.md", "decision.md"] {
        let brief = format!(
            "/clean-code-test-readability BR-1 — neutral suite\n- **Mode** — read-only; write scope: none\n- **Read scope** — `tests/a.rs`\nCheck {path}\n- **Report** — inferred behaviors"
        );
        let output = run_stdin(&["check-brief", "--stdin", "--json"], brief.as_bytes());
        assert_eq!(output.status.code(), Some(1));
        let report = parse_json(&output);
        assert_eq!(report["role"], "blind-read", "{report}");
        let codes: Vec<&str> = report["findings"]
            .as_array()
            .unwrap()
            .iter()
            .map(|finding| finding["code"].as_str().unwrap())
            .collect();
        assert_eq!(
            codes,
            vec!["plan-or-decision-reference"],
            "{path}: {report}"
        );
    }
}

#[test]
fn placeholder_check_skips_fenced_blocks_and_common_html_tags() {
    let clean = concat!(
        "/codebase-research T1 — document examples\n",
        "- **Read scope** — `docs/a.md` <br> <br/> <br /> <details><summary>more</summary><sup>1</sup> <kbd>Enter</kbd></details>\n",
        "- **Write scope** — none\n",
        "- **Delivery** — local only\n",
        "```markdown\n",
        "<placeholder>\n",
        "TODO: keep example\n",
        "{{foo}}\n",
        "```\n",
        "~~~\n",
        "<other>\n",
        "~~~\n",
    );
    let ok_out = run_stdin(&["check-brief", "--stdin", "--json"], clean.as_bytes());
    assert_eq!(
        ok_out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&ok_out.stdout)
    );

    let after_fence = concat!(
        "/codebase-research T1 — document examples\n",
        "- **Read scope** — `docs/a.md`\n",
        "- **Write scope** — none\n",
        "- **Delivery** — local only\n",
        "```text\n",
        "<ignored>\n",
        "TODO\n",
        "{{foo}}\n",
        "```\n",
        "<branch>\n",
    );
    assert_finding_code(
        after_fence.as_bytes(),
        &[],
        "general",
        "unresolved-placeholder",
    );
}

#[test]
fn explicit_role_flag_overrides_auto_inference() {
    let brief = b"/codebase-research R1 \xe2\x80\x94 neutral\n- **Mode** \xe2\x80\x94 read-only; write scope: none\n- **Read scope** \xe2\x80\x94 `tests/a.rs`\n- **Report** \xe2\x80\x94 inferred behaviors";
    let output = run_stdin(
        &["check-brief", "--stdin", "--role", "blind-read", "--json"],
        brief,
    );
    assert_eq!(output.status.code(), Some(0));
    let report = parse_json(&output);
    assert_eq!(report["role"], "blind-read");
}
