//! Deterministic contract rules for `check-brief`.

use super::{Role, report::Finding};

const PLAN_OR_DECISION_PATHS: &[&str] = &[
    "docs/plans/",
    "docs/decision.md",
    "decision.md",
    "plans/sub-agent/",
    "plans/research.md",
];

const REFACTOR_FORBIDDEN_LABELS: &[&str] = &["trace", "assumptions to check"];
const REFACTOR_REQUIRED_LABELS: &[&str] = &["intent", "changes", "scope", "verification"];

const BLIND_READ_FORBIDDEN_LABELS: &[&str] = &[
    "intent",
    "acceptance criteria",
    "decisions & rationale",
    "decisions and rationale",
    "constraints",
    "sources",
    "delivery",
    "red",
    "green",
    "refactor",
    "expected behavior",
];

const BLIND_READ_FORBIDDEN_SUBSTRINGS: &[&str] = &["expected behavior", "commit message"];

const HTML_TAGS: &[&str] = &[
    "a",
    "abbr",
    "b",
    "blockquote",
    "br",
    "cite",
    "code",
    "dd",
    "del",
    "details",
    "div",
    "dl",
    "dt",
    "em",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "hr",
    "i",
    "img",
    "ins",
    "kbd",
    "li",
    "mark",
    "ol",
    "p",
    "pre",
    "q",
    "s",
    "samp",
    "small",
    "span",
    "strong",
    "sub",
    "summary",
    "sup",
    "table",
    "tbody",
    "td",
    "tfoot",
    "th",
    "thead",
    "tr",
    "u",
    "ul",
    "var",
];

pub(crate) fn validate(text: &str, role: Role, inline_method: bool) -> Vec<Finding> {
    if text.trim().is_empty() {
        return vec![Finding::new(
            "empty-input",
            None,
            "brief is empty or whitespace-only",
        )];
    }
    let mut findings = Vec::new();
    if !inline_method {
        check_first_char_slash(text, &mut findings);
    }
    check_placeholders(text, &mut findings);
    match role {
        Role::General => {
            check_scope(text, &mut findings);
            check_delivery(text, &mut findings);
        }
        Role::Development => {
            check_plan_or_decision_refs(text, &mut findings);
            check_scope(text, &mut findings);
            check_delivery(text, &mut findings);
        }
        Role::Refactor => {
            check_plan_or_decision_refs(text, &mut findings);
            check_scope(text, &mut findings);
            check_delivery(text, &mut findings);
            check_refactor_bias(text, &mut findings);
        }
        Role::BlindRead => {
            check_plan_or_decision_refs(text, &mut findings);
            check_blind_read_leak(text, &mut findings);
        }
    }
    findings
}

fn check_first_char_slash(text: &str, findings: &mut Vec<Finding>) {
    if text.as_bytes().first() != Some(&b'/') {
        let message = if text.starts_with('\u{feff}') {
            "byte 0 must be '/' (found UTF-8 BOM before '/')"
        } else {
            "byte 0 must be '/' (no leading whitespace, greeting, heading, or fence)"
        };
        findings.push(Finding::new("first-char-slash", Some(1), message));
        return;
    }
    check_invocation_line(first_line(text), findings);
}

fn first_line(text: &str) -> &str {
    text.split('\n').next().unwrap_or("").trim_end_matches('\r')
}

fn check_invocation_line(line: &str, findings: &mut Vec<Finding>) {
    let after_slash = &line[1..];
    let (skill, rest) = split_skill_and_header(after_slash);
    if !is_valid_skill_name(skill) {
        findings.push(Finding::new(
            "first-char-slash",
            Some(1),
            "first line must start with '/<skill>' using lowercase [a-z0-9-]+",
        ));
        return;
    }
    if header_is_empty(rest) {
        findings.push(Finding::new(
            "first-char-slash",
            Some(1),
            "skill invocation line must include a non-empty task header",
        ));
    }
}

fn split_skill_and_header(after_slash: &str) -> (&str, &str) {
    match after_slash.find(char::is_whitespace) {
        Some(index) => (&after_slash[..index], &after_slash[index..]),
        None => (after_slash, ""),
    }
}

fn is_valid_skill_name(skill: &str) -> bool {
    !skill.is_empty()
        && skill
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn header_is_empty(rest: &str) -> bool {
    rest.trim_matches(|c: char| c.is_whitespace() || matches!(c, '—' | '–' | '-'))
        .is_empty()
}

#[derive(Clone, Copy)]
struct CodeFence {
    ch: char,
    len: usize,
}

fn check_placeholders(text: &str, findings: &mut Vec<Finding>) {
    let mut open_fence: Option<CodeFence> = None;
    for (index, line) in text.lines().enumerate() {
        if let Some(fence) = open_fence {
            if is_fence_close(line, fence) {
                open_fence = None;
            }
            continue;
        }
        if let Some(fence) = parse_fence_open(line) {
            open_fence = Some(fence);
            continue;
        }
        let line_no = index + 1;
        if let Some(detail) = find_placeholder(line) {
            findings.push(Finding::new(
                "unresolved-placeholder",
                Some(line_no),
                format!("unresolved placeholder: {detail}"),
            ));
        }
    }
}

fn parse_fence_open(line: &str) -> Option<CodeFence> {
    let trimmed = line.trim_start_matches(' ');
    let ch = trimmed.chars().next()?;
    if ch != '`' && ch != '~' {
        return None;
    }
    let len = trimmed.bytes().take_while(|&b| b == ch as u8).count();
    if len < 3 {
        return None;
    }
    if ch == '`' && trimmed[len..].contains('`') {
        return None;
    }
    Some(CodeFence { ch, len })
}

fn is_fence_close(line: &str, open: CodeFence) -> bool {
    let trimmed = line.trim_start_matches(' ');
    let len = trimmed.bytes().take_while(|&b| b == open.ch as u8).count();
    len >= open.len && trimmed[len..].chars().all(char::is_whitespace)
}

fn find_placeholder(line: &str) -> Option<String> {
    if line.contains("{{") || line.contains("}}") {
        return Some("template brace token '{{' or '}}'".to_owned());
    }
    if let Some(token) = find_marker_token(line) {
        return Some(format!("'{token}'"));
    }
    find_angle_placeholder(line).map(|found| format!("'<{found}>'"))
}

fn find_marker_token(line: &str) -> Option<&'static str> {
    ["TBD", "TODO"]
        .into_iter()
        .find(|&token| has_standalone_token(line, token))
}

fn has_standalone_token(line: &str, token: &str) -> bool {
    let mut offset = 0;
    while let Some(pos) = line[offset..].find(token) {
        let start = offset + pos;
        let end = start + token.len();
        let left_ok = line[..start]
            .chars()
            .next_back()
            .is_none_or(|c| !is_ident_char(c));
        let right_ok = line[end..].chars().next().is_none_or(|c| !is_ident_char(c));
        if left_ok && right_ok {
            return true;
        }
        offset = start + token.len();
    }
    false
}

fn is_ident_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn find_angle_placeholder(line: &str) -> Option<&str> {
    let mut search = 0;
    while let Some(rel) = line[search..].find('<') {
        let open = search + rel;
        let prev = line[..open].chars().next_back();
        search = open + 1;
        if is_generic_prefix(prev) {
            continue;
        }
        let rel_close = line[search..].find('>')?;
        let inner = &line[search..search + rel_close];
        if inner.contains('<') {
            continue;
        }
        if is_placeholder_inner(inner) {
            return Some(inner);
        }
        search += rel_close + 1;
    }
    None
}

fn is_generic_prefix(prev: Option<char>) -> bool {
    prev.is_some_and(|c| c.is_alphanumeric() || matches!(c, '_' | ':' | ')' | '>' | ']'))
}

fn is_placeholder_inner(inner: &str) -> bool {
    if inner == "..." {
        return true;
    }
    if !has_placeholder_bounds(inner) || is_excluded_angle_content(inner) || is_html_tag(inner) {
        return false;
    }
    if !inner.chars().all(is_placeholder_char) {
        return false;
    }
    if has_placeholder_separator(inner) {
        return true;
    }
    is_placeholder_word(inner)
}

fn is_html_tag(inner: &str) -> bool {
    let tag = inner
        .strip_suffix('/')
        .map_or(inner, |prefix| prefix.trim_end_matches(' '));
    HTML_TAGS.contains(&tag)
}

fn has_placeholder_bounds(inner: &str) -> bool {
    let Some(first) = inner.chars().next() else {
        return false;
    };
    let Some(last) = inner.chars().next_back() else {
        return false;
    };
    first.is_alphabetic() && !last.is_whitespace()
}

fn is_excluded_angle_content(inner: &str) -> bool {
    let lower = inner.to_ascii_lowercase();
    lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("mailto:")
        || inner.contains(['<', '>', '=', '"', ';', '@', '\n', '\r'])
        || inner.contains("&&")
        || inner.contains("||")
}

fn is_placeholder_char(c: char) -> bool {
    c.is_alphanumeric() || c.is_whitespace() || "-_,/.:|()'’&+~*`".contains(c)
}

fn has_placeholder_separator(inner: &str) -> bool {
    inner
        .chars()
        .any(|c| c.is_whitespace() || "-_,/.:|".contains(c))
}

fn is_placeholder_word(inner: &str) -> bool {
    let len = inner.chars().count();
    if len < 2 {
        return false;
    }
    let starts_lower = inner.chars().next().is_some_and(|c| c.is_ascii_lowercase());
    let all_upper = inner
        .chars()
        .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit());
    starts_lower || all_upper
}

fn check_plan_or_decision_refs(text: &str, findings: &mut Vec<Finding>) {
    for (index, line) in text.lines().enumerate() {
        if let Some(matched) = find_plan_or_decision_path(line) {
            findings.push(Finding::new(
                "plan-or-decision-reference",
                Some(index + 1),
                format!("brief must not reference '{matched}'"),
            ));
        }
    }
}

fn find_plan_or_decision_path(line: &str) -> Option<&'static str> {
    let lower = line.to_ascii_lowercase();
    PLAN_OR_DECISION_PATHS
        .iter()
        .copied()
        .find(|&pattern| contains_path_token(&lower, pattern))
}

fn contains_path_token(lower_line: &str, pattern: &str) -> bool {
    let mut offset = 0;
    while let Some(rel) = lower_line[offset..].find(pattern) {
        let start = offset + rel;
        let prev = lower_line[..start].chars().next_back();
        if !prev.is_some_and(|c| c.is_alphanumeric() || c == '-') {
            return true;
        }
        offset = start + pattern.len();
    }
    false
}

fn check_scope(text: &str, findings: &mut Vec<Finding>) {
    let lower = text.to_ascii_lowercase();
    let has_read = contains_scope_phrase(&lower, "read");
    let has_write = contains_scope_phrase(&lower, "write");
    if has_read && has_write {
        return;
    }
    let missing = match (has_read, has_write) {
        (false, false) => "both read scope and write scope",
        (false, true) => "read scope",
        (true, false) => "write scope",
        (true, true) => unreachable!(),
    };
    findings.push(Finding::new(
        "missing-scope",
        None,
        format!("brief must declare {missing}"),
    ));
}

fn contains_scope_phrase(lower: &str, kind: &str) -> bool {
    let spaced = format!("{kind} scope");
    let hyphenated = format!("{kind}-scope");
    lower.contains(&spaced) || lower.contains(&hyphenated)
}

fn check_delivery(text: &str, findings: &mut Vec<Finding>) {
    let lower = text.to_ascii_lowercase();
    if lower.contains("local only") || lower.contains("push authorized") {
        return;
    }
    if has_delivery_field_with_boundary(text) {
        return;
    }
    findings.push(Finding::new(
        "missing-delivery",
        None,
        "brief must declare explicit delivery boundary ('local only' or 'push authorized')",
    ));
}

fn has_delivery_field_with_boundary(text: &str) -> bool {
    for line in text.lines() {
        if extract_field_label(line).as_deref() == Some("delivery") {
            let lower = line.to_ascii_lowercase();
            if lower.contains("local") || lower.contains("push") {
                return true;
            }
        }
    }
    false
}

fn check_refactor_bias(text: &str, findings: &mut Vec<Finding>) {
    let mut labels = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let Some(label) = extract_field_label(line) else {
            continue;
        };
        if REFACTOR_FORBIDDEN_LABELS.contains(&label.as_str()) {
            findings.push(Finding::new(
                "refactor-bias",
                Some(index + 1),
                format!("refactor brief must not include '{label}' section"),
            ));
        }
        labels.push(label);
    }
    for required in REFACTOR_REQUIRED_LABELS {
        if !labels.iter().any(|label| label == required) {
            findings.push(Finding::new(
                "refactor-bias",
                None,
                format!("refactor brief is missing required '{required}' section"),
            ));
        }
    }
}

fn check_blind_read_leak(text: &str, findings: &mut Vec<Finding>) {
    let mut labels = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line_no = index + 1;
        if let Some(label) = extract_field_label(line) {
            if BLIND_READ_FORBIDDEN_LABELS.contains(&label.as_str()) {
                findings.push(Finding::new(
                    "blind-read-leak",
                    Some(line_no),
                    format!("blind-read brief must not include '{label}'"),
                ));
            }
            labels.push(label);
        }
        check_blind_read_line_leaks(line, line_no, findings);
    }
    check_blind_read_required(text, &labels, findings);
}

fn check_blind_read_line_leaks(line: &str, line_no: usize, findings: &mut Vec<Finding>) {
    let lower = line.to_ascii_lowercase();
    if contains_kb_command(&lower) {
        findings.push(Finding::new(
            "blind-read-leak",
            Some(line_no),
            "blind-read brief must not reference 'kb '",
        ));
    }
    for needle in BLIND_READ_FORBIDDEN_SUBSTRINGS {
        if lower.contains(needle) && !is_already_label_match(line, needle) {
            findings.push(Finding::new(
                "blind-read-leak",
                Some(line_no),
                format!("blind-read brief must not mention '{needle}'"),
            ));
        }
    }
}

fn contains_kb_command(lower: &str) -> bool {
    let mut offset = 0;
    while let Some(rel) = lower[offset..].find("kb ") {
        let start = offset + rel;
        let left_ok = lower[..start]
            .chars()
            .next_back()
            .is_none_or(|c| !is_ident_char(c));
        if left_ok {
            return true;
        }
        offset = start + 3;
    }
    false
}

fn is_already_label_match(line: &str, needle: &str) -> bool {
    extract_field_label(line).as_deref() == Some(needle)
}

fn check_blind_read_required(text: &str, labels: &[String], findings: &mut Vec<Finding>) {
    let lower = text.to_ascii_lowercase();
    if !labels.iter().any(|label| label == "read scope") && !contains_scope_phrase(&lower, "read") {
        findings.push(Finding::new(
            "blind-read-leak",
            None,
            "blind-read brief is missing required 'Read scope'",
        ));
    }
    if !labels.iter().any(|label| label == "report") {
        findings.push(Finding::new(
            "blind-read-leak",
            None,
            "blind-read brief is missing required 'Report'",
        ));
    }
    if !lower.contains("read-only") && !lower.contains("write scope: none") {
        findings.push(Finding::new(
            "blind-read-leak",
            None,
            "blind-read brief must specify read-only mode or 'write scope: none'",
        ));
    }
}

fn extract_field_label(line: &str) -> Option<String> {
    let trimmed = line.trim_start();
    let candidate = if trimmed.starts_with('#') {
        trimmed.trim_start_matches('#').trim_start()
    } else if let Some(rest) = strip_bullet_marker(trimmed) {
        rest.trim_start()
    } else if trimmed.starts_with("**") || trimmed.starts_with("__") {
        trimmed
    } else {
        return None;
    };
    let raw = if let Some(bold) = extract_emphasis(candidate, "**") {
        bold
    } else if let Some(bold) = extract_emphasis(candidate, "__") {
        bold
    } else if trimmed.starts_with('#') {
        take_until_separator(candidate)
    } else {
        take_before_required_separator(candidate)?
    };
    let normalized = raw.trim().trim_end_matches(':').trim().to_ascii_lowercase();
    (!normalized.is_empty()).then_some(normalized)
}

fn strip_bullet_marker(trimmed: &str) -> Option<&str> {
    for marker in ["- ", "* ", "+ "] {
        if let Some(rest) = trimmed.strip_prefix(marker) {
            return Some(rest);
        }
    }
    None
}

fn extract_emphasis<'a>(text: &'a str, marker: &str) -> Option<&'a str> {
    let inner = text.strip_prefix(marker)?;
    let end = inner.find(marker)?;
    Some(&inner[..end])
}

fn take_until_separator(text: &str) -> &str {
    let end = text.find([':', '—', '–']).unwrap_or(text.len());
    &text[..end]
}

fn take_before_required_separator(text: &str) -> Option<&str> {
    let end = text.find([':', '—', '–'])?;
    Some(&text[..end])
}
