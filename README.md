# clean-skillcraft

Composable Clean Code and language-family development skills with a generator and local installer CLI.

## Skill Families

- **Research & design:** `codebase-research`, `thinking-before-coding`
- **Clean Code foundations:** `clean-code-principles`, `clean-code-formatting`, `clean-code-test-readability`, `clean-code-tests`, `clean-code-coding`, `clean-code-refactoring`
- **Java family:** `java-thinking-before-coding`, `java-planner`, `java-plan-review`, `java-developer`, `java-refactoring`, `java-orchestrator`, `java-next-step`
- **Rust family:** `rust-thinking-before-coding`, `rust-planner`, `rust-plan-review`, `rust-developer`, `rust-refactoring`, `rust-orchestrator`, `rust-next-step`

## Source Structure

- `skills/cores/` — language-neutral workflow cores (`plan-review`, `orchestrator`, `next-step`)
- `skills/partials/` — shared fragments (`research`, `planner`, `developer`, `refactoring`, `agent-prompts`, `plan-free-reading`) and language family tables/additions (`java-*`, `rust-*`)
- `skills/templates/` — decorator templates combining cores and partials
- `docs/skill-decorator.md` — decorator layering guide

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
