# clean-skillcraft

Composable Clean Code and language-family development skills with a generator and local installer CLI.

## Skill Families

- **Skill authoring** — [`skill-crafting`](skills/skill-crafting/SKILL.md)
- **Research & design:** `codebase-research`, `thinking-before-coding`
- **Clean Code foundations:** `clean-code-principles`, `clean-code-formatting`, `clean-code-test-readability`, `clean-code-tests`, `clean-code-coding`
- **Refactoring** — `clean-code-production-refactoring`, `clean-code-test-refactoring`, `clean-code-refactoring`
- **Java family:** `java-thinking-before-coding`, `java-planner`, `java-plan-review`, `java-developer`, `java-refactoring`, `java-orchestrator`, `java-next-step`
- **Rust family:** `rust-thinking-before-coding`, `rust-planner`, `rust-plan-review`, `rust-developer`, `rust-refactoring`, `rust-orchestrator`, `rust-next-step`

The [skill review](docs/skill-review.md) maps all 25 skills to their responsibilities and handoffs.

## Writing skills for this repository

Use `skill-crafting` to create, revise or review a skill. Explain why its name matches the task, what it inherits and what the Decorator adds. For example, a request to review a test should make clear whether the agent may edit it.

The [skill design core](skills/cores/skill-design.md) defines naming and responsibility boundaries. The [Decorator template](skills/templates/skill-crafting.template.md) adds this repository’s workflow and includes the [verification steps](skills/partials/skill-verification.md). The [architecture tests](src/generate/architecture.rs) check generated names and paths, ordering, ownership and composition.

## Test writing and refactoring

[Writing behavior tests](skills/clean-code-tests/SKILL.md) and [refactoring tests](skills/clean-code-test-refactoring/SKILL.md) share [FIRST](skills/partials/first.md). The [independent readability review](skills/clean-code-test-readability/SKILL.md) stays separate.

Use [production refactoring](skills/clean-code-production-refactoring/SKILL.md) to simplify code with the tests fixed. Use [test refactoring](skills/clean-code-test-refactoring/SKILL.md) to improve existing tests with production code fixed. [Combined refactoring](skills/clean-code-refactoring/SKILL.md) covers both at one planned point with one baseline and one report.

## Source Structure

- `skills/cores/` — language-neutral cores (`skill-design`, `plan-review`, `orchestrator`, `next-step`)
- `skills/partials/` — shared fragments (`research`, `planner`, `developer`, `refactoring`, `agent-prompts`, `plan-free-reading`) and language family tables/additions (`java-*`, `rust-*`)
- `skills/templates/` — decorator templates combining cores and partials
- `docs/skill-decorator.md` — decorator layering guide

## Planning a change

The [example decision file](docs/decision-example.md) shows the target, selected sources, development standards, open work, execution order and merge rules. The usernames, bank names and context limit are examples. New work uses `D<number>-<git-username>`. Each contributor numbers their own items. For example, `D1-ayse` and `D1-mert` have separate plans and briefs. Refactors appear alongside the work they cover.

The planner can use a project decision file or an approved inline plan. The [decision template](skills/partials/planner.md#decision-summary), research notes and item plans start with a Markdown heading. Agent briefs start with the skill command. [Read and review the Markdown directly](skills/partials/document-style.md), without a separate HTML conversion step.

- [Project sources](skills/partials/sources.md) — take guidance from the conversation, applicable `AGENTS.md` and any `decision.md`. Clean Code principles apply even without an external source or `kb`.
- [Constraint enforcement](docs/skill-review.md#kısıtlar-ve-korunma-yöntemleri) — keep the rule and its rationale in the designated concerns bank. The item plan or slice brief identifies the enforcement point and how to verify it. The decision summary can point to the bank.
- [Execution standards](skills/partials/workflow.md) — choose worktree order and agent assignment separately. Green includes the test and change-check loop. Every journey belongs to a planned refactor.
- [Project verification](skills/partials/verification.md) — resolve commands and their scope from the project. The commands in the example apply to that project only. An undecided Final or mutation schedule preserves existing requirements without adding new runs.
- [Integration](skills/cores/orchestrator.md#merge) — choose whether conflicts pause the merge or the orchestrator reconciles them using the plan and project concerns.

## CLI Commands

```bash
# Regenerate standalone SKILL.md files from cores, partials, and templates
cargo run --locked -- generate

# Check that all generated skills are up to date without writing
cargo run --locked -- generate --check

# Install skills into ~/.agents/skills (or custom --skills-dir targets)
cargo run --locked -- install [--skills-dir <dir>] [--force]

# Update the CLI binary, refresh installed skills, and retire removed skills
cargo run --locked -- update [--pull] [--root <dir>] [--skills-dir <dir>]
```
