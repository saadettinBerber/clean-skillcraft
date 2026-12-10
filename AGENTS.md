# Generated skills

Maintain shared rules and added behavior in these sources:

- `skills/codebase-research/SKILL.md` + `skills/templates/thinking-before-coding.template.md`
  → `skills/thinking-before-coding/SKILL.md`.
- `skills/clean-code-principles/SKILL.md` + `skills/templates/clean-code-formatting.template.md`
  → `skills/clean-code-formatting/SKILL.md`.
- `skills/clean-code-formatting/SKILL.md` + `skills/templates/clean-code-test-readability.template.md`
  → `skills/clean-code-test-readability/SKILL.md`.
- `skills/clean-code-formatting/SKILL.md` + `skills/templates/clean-code-tests.template.md`
  → `skills/clean-code-tests/SKILL.md`.
- `skills/clean-code-formatting/SKILL.md` + `skills/templates/clean-code-coding.template.md`
  → `skills/clean-code-coding/SKILL.md`.
- `skills/clean-code-formatting/SKILL.md` + `skills/templates/clean-code-refactoring.template.md`
  → `skills/clean-code-refactoring/SKILL.md`.
- `skills/thinking-before-coding/SKILL.md` + `skills/templates/java-thinking-before-coding.template.md`
  → `skills/java-thinking-before-coding/SKILL.md`.
- `skills/java-thinking-before-coding/SKILL.md` + `skills/templates/java-planner.template.md`
  → `skills/java-planner/SKILL.md`.
- `skills/clean-code-refactoring/SKILL.md` + `skills/templates/java-refactoring.template.md`
  → `skills/java-refactoring/SKILL.md`.
- `skills/clean-code-formatting/SKILL.md` + the tests, coding and refactoring templates
  + `skills/templates/java-developer.template.md` → `skills/java-developer/SKILL.md`.
- `skills/cores/<plan-review|orchestrator|next-step>.md` + `skills/templates/java-<name>.template.md`
  → `skills/java-<name>/SKILL.md`.
- Each `rust-<name>` skill has the same sources as its `java-<name>` twin, with `skills/templates/rust-<name>.template.md`.

Language families share neutral text in `skills/partials/` and `skills/cores/`, written with role names;
a template pulls a fragment in with `{{include:skills/partials/<name>.md}}`.
Each language adds only its family table (`skills/partials/<language>-family.md`), references and tool additions.

Generate formatting before its descendants. Each output contains all inherited rules.
Readability and test development are independent siblings; do not embed readability in tests.
A skill that combines several templates embeds each template's added rules after its core;
include the shared principles and formatting only once.
Regenerate all complete skills with `cargo run --locked -- generate`.
Check freshness without writing with `cargo run --locked -- generate --check`.
Install skills locally with `cargo run --locked -- install`, and update existing installations with `cargo run --locked -- update`.
