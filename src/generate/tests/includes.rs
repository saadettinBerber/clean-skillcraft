use super::fixtures::{
    TEMPLATE_TEXT, assert_current, assert_invalid_update, assert_stale, fixture, generate_all,
    generated_fixture, output, refresh_stale, replace, write,
};
use super::{
    CODING, JAVA_DEVELOPER, JAVA_DEVELOPER_RED, JAVA_REFACTORING, MARKER, REFACTORING, RESEARCH,
    RUST_DEVELOPER, RUST_DEVELOPER_RED, RUST_REFACTORING, SkillSpec, TEMPLATE, TESTS, generate,
};
use std::path::Path;

const SHARED: &str = "skill-sources/partials/shared.md";
const SHARED_RULE: &str = "## Shared\n\nOne text for every language.";
const OWNERS: &[&SkillSpec] = &[
    TESTS,
    REFACTORING,
    JAVA_DEVELOPER,
    JAVA_DEVELOPER_RED,
    RUST_DEVELOPER,
    RUST_DEVELOPER_RED,
];

#[test]
fn includes_shared_fragments_and_tracks_their_changes() {
    let directory = fixture();
    generate_shared(directory.path());
    assert_shared_owners(directory.path());
    assert_shared_fragment_change(directory.path());
}

fn generate_shared(root: &Path) {
    write(root, SHARED, &format!("{SHARED_RULE}\n"));
    include_fragment(root, SHARED, &[TESTS, REFACTORING]);
    generate_all(root);
}

fn assert_shared_owners(root: &Path) {
    OWNERS
        .iter()
        .for_each(|skill| assert_shared_once(root, skill));
}

fn include_fragment(root: &Path, path: &str, skills: &[&SkillSpec]) {
    let include = format!("{MARKER}\n\n{{{{include:{path}}}}}");
    for skill in skills {
        replace(root, skill.template, (MARKER, &include));
    }
}

fn assert_shared_once(root: &Path, skill: &SkillSpec) {
    let text = output(root, skill);
    assert_eq!(text.matches(SHARED_RULE).count(), 1, "{}", skill.output);
    assert!(!text.contains("\n\n\n"));
    assert!(!text.contains("{{include:"));
}

fn assert_shared_fragment_change(root: &Path) {
    write(root, SHARED, "## Shared\n\nA revised shared text.\n");
    refresh_stale(root, REFACTORING);
    assert_stale(root, JAVA_DEVELOPER);
    assert_current(root, &[CODING]);
}

#[test]
fn repeated_inline_includes_survive_shared_block_deduplication() {
    let directory = fixture();
    let output = generate_inline(directory.path());
    assert!(output.contains("verified\n\nA verified and B verifiedverified"));
    assert_eq!(output.matches("verified").count(), 4);
}

fn generate_inline(root: &Path) -> String {
    write(root, "word.md", "verified");
    replace(root, TEMPLATE, ("## Plan", &inline_markers()));
    generate(root, RESEARCH).unwrap()
}

fn inline_markers() -> String {
    let marker = "{{include:word.md}}";
    format!("{marker}\n\nA {marker} and B {marker}{marker}\n\n{marker}")
}

const INVALID_INCLUDES: &[&str] = &[
    "{{include:skill-sources/partials/missing.md}}",
    "{{include:skill-sources/partials/nested.md}}",
    "{{include:skill-sources/partials/marker.md}}",
    "{{include:skill-sources/partials/unclosed.md",
];

#[test]
fn invalid_includes_preserve_the_existing_output() {
    let directory = generated_fixture();
    let root = directory.path();
    invalid_fragments(root);
    assert_invalid_includes(root);
}

fn assert_invalid_includes(root: &Path) {
    INVALID_INCLUDES
        .iter()
        .for_each(|include| assert_rejected(root, include));
}

fn invalid_fragments(root: &Path) {
    let nested = "{{include:skill-sources/partials/other.md}}\n";
    write(root, "skill-sources/partials/nested.md", nested);
    write(root, "skill-sources/partials/marker.md", "{{core}}\n");
}

fn assert_rejected(root: &Path, include: &str) {
    let invalid = TEMPLATE_TEXT.replace("## Plan", &format!("{include}\n\n## Plan"));
    write(root, TEMPLATE, &invalid);
    assert_invalid_update(root, RESEARCH);
}

const CHECKLIST: &str = "skill-sources/partials/refactoring.md";
const FAMILIES: &[&SkillSpec] = &[JAVA_REFACTORING, RUST_REFACTORING];

#[test]
fn language_families_share_one_fragment() {
    let directory = fixture();
    generate_checklists(directory.path());
    revise_checklists(directory.path());
    assert_current(directory.path(), &[REFACTORING]);
}

fn generate_checklists(root: &Path) {
    write(root, CHECKLIST, "## Checklist\n\nRefactor on green.\n");
    include_fragment(root, CHECKLIST, FAMILIES);
    generate_all(root);
}

fn revise_checklists(root: &Path) {
    write(root, CHECKLIST, "## Checklist\n\nKeep tests green.\n");
    for skill in FAMILIES {
        assert!(refresh_stale(root, skill).contains("Keep tests green."));
    }
}
