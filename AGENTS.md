# Generated skills

For skill creation, revision and review, follow [skill-crafting](skills/skill-crafting/SKILL.md).
Explain why the name describes the task and how the Decorator extends its core.

Maintain shared rules and added behavior in these sources:

- `skills/simple/SKILL.md` is the plain Markdown writing core. Each role below adds its
  `skills/templates/<name>.template.md` and produces `skills/<name>/SKILL.md`.
  - `simple` → `readable` → `basic-make-notes`.
  - `simple` → `turkish-writing` and `simple` → `markdown-page`.
  - `markdown-page` + the Turkish writing template → `generate-markdown`.
  - `generate-markdown` + `skills/partials/markdown-review.md` → `generate-markdown-with-review`.
  - `simple` + `skills/partials/markdown-review.md` → `visual-verification`.
  - `generate-markdown-with-review` + `skills/partials/notes-review.md` → `verified-notes`.
  - `simple` + `skills/partials/notes-review.md` → `verified-notes-reviewer`.
- `skills/cores/skill-design.md` + `skills/templates/skill-crafting.template.md`
  + `skills/partials/skill-verification.md` → `skills/skill-crafting/SKILL.md`.
- `skills/cores/decision-management.md` + `skills/templates/decision.template.md`
  → `skills/decision/SKILL.md`. Share the decision format and development standards with the planners.
- `skills/codebase-research/SKILL.md` + `skills/templates/development-setup.template.md`
  → `skills/development-setup/SKILL.md`. Include development standards without the decision format.
- `skills/codebase-research/SKILL.md` + `skills/templates/agents-md.template.md`
  + `skills/partials/agents-md-standard.md`, `local-cli-contract.md`, `law-of-demeter.md`, `document-style.md` and `sources.md`
  → `skills/agents-md/SKILL.md`.
- `skills/codebase-research/SKILL.md` + `skills/templates/thinking-before-coding.template.md`
  → `skills/thinking-before-coding/SKILL.md`.
- `skills/cores/clean-code-principles.md` + `skills/templates/clean-code-principles.template.md`
  + the `solid`, `design-principles`, `dependency-boundaries` and `lifecycle` partials
  → `skills/clean-code-principles/SKILL.md`.
- `skills/clean-code-principles/SKILL.md` + `skills/templates/clean-code-formatting.template.md`
  → `skills/clean-code-formatting/SKILL.md`.
- `skills/clean-code-formatting/SKILL.md` + `skills/templates/clean-code-test-readability.template.md`
  → `skills/clean-code-test-readability/SKILL.md`.
- `skills/clean-code-formatting/SKILL.md` + `skills/templates/clean-code-tests.template.md`
  → `skills/clean-code-tests/SKILL.md`.
- `skills/clean-code-formatting/SKILL.md` + `skills/templates/clean-code-coding.template.md`
  → `skills/clean-code-coding/SKILL.md`.
- `skills/clean-code-formatting/SKILL.md` + `skills/templates/clean-code-production-refactoring.template.md`
  → `skills/clean-code-production-refactoring/SKILL.md`.
- `skills/clean-code-formatting/SKILL.md` + `skills/templates/clean-code-test-refactoring.template.md`
  → `skills/clean-code-test-refactoring/SKILL.md`.
- `skills/clean-code-formatting/SKILL.md` + the production and test refactoring templates
  + `skills/templates/clean-code-refactoring.template.md`
  → `skills/clean-code-refactoring/SKILL.md`.
- `skills/thinking-before-coding/SKILL.md` + `skills/templates/java-thinking-before-coding.template.md`
  → `skills/java-thinking-before-coding/SKILL.md`.
- `skills/java-thinking-before-coding/SKILL.md` + `skills/templates/java-planner.template.md`
  → `skills/java-planner/SKILL.md`.
- `skills/clean-code-refactoring/SKILL.md` + `skills/templates/java-refactoring.template.md`
  → `skills/java-refactoring/SKILL.md`.
- `skills/clean-code-formatting/SKILL.md` + the tests, coding, production refactoring, test refactoring and combined refactoring templates
  + `skills/templates/java-developer.template.md` → `skills/java-developer/SKILL.md`.
- `skills/clean-code-tests/SKILL.md` + `skills/templates/java-developer-red.template.md`
  → `skills/java-developer-red/SKILL.md`.
- `skills/clean-code-coding/SKILL.md` + `skills/templates/java-developer-green.template.md`
  → `skills/java-developer-green/SKILL.md`.
- `skills/cores/<plan-review|orchestrator|next-step>.md` + `skills/templates/java-<name>.template.md`
  → `skills/java-<name>/SKILL.md`.
- Each `rust-<name>` skill has the same sources as its `java-<name>` twin, with `skills/templates/rust-<name>.template.md`.

Both planners share `skills/partials/decision-format.md` for IDs, paths and the summary,
`skills/partials/development-standards.md` for workflow choices and journey formats and
`skills/partials/planner.md` for item plans and briefs.

Include `skills/partials/resource-guidance.md` directly in the `decision`, `development-setup`,
planner and orchestrator templates. Keep staggered role handoffs in `skills/partials/workflow.md`.

Language families share neutral text in `skills/partials/` and `skills/cores/`, written with role names;
a template pulls a fragment in with `{{include:skills/partials/<name>.md}}`.
Each language adds only its family table (`skills/partials/<language>-family.md`), references and tool additions.

Generate principles before formatting and formatting before its descendants. Each output contains all inherited rules.
Readability and test development are independent siblings; do not embed readability in tests.
A composed skill embeds each template's added rules after its core. Include principles and formatting once.
The coding template owns the `objects-and-data`, `null-safety`, `error-handling` and `concurrency` partials.
Keep the `design-tests` partial in the test writing template and the `code-smells` and `complexity`
partials in the production refactoring template.
Maintain FIRST only in `skills/partials/first.md` for both test writing and test refactoring.
Keep the common process in `skills/partials/refactor-common.md` and the two checklists in
`skills/partials/refactor-checklist.md` (production) and `skills/partials/test-refactor-checklist.md` (tests).
Keep developer rules split across `skills/partials/developer-scope.md` (shared assignment rules),
`skills/partials/developer-red.md` (Red), `skills/partials/developer-green.md` (Green) and
`skills/partials/developer-sequential.md` (sequential Red+Green commit, continuation and closure).
Share `skills/partials/law-of-demeter.md` across `agents-md`, Green developers, sequential developers
and language refactoring skills (`java-refactoring`, `rust-refactoring`); exclude it from Red-only skills.
Refer to the project's decision file by role in skills, defaulting to `docs/decision.md` only for new
files when unspecified.
Use a separate Markdown paragraph for each shared include. The generator emits repeated block includes
once per output across its layers and template. Inline includes retain each occurrence.
Regenerate all complete skills with `cargo run --locked -- generate`.
Check freshness without writing with `cargo run --locked -- generate --check`.
Install skills locally with `cargo run --locked -- install`, and update existing installations with `cargo run --locked -- update`.
