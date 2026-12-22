---
name: skill-crafting
description: Create, revise or review skills in clean-skillcraft. Use for meaningful skill names, responsibility boundaries, shared Markdown rules and Decorator composition in the repository generator.
---

# Craft a skill in clean-skillcraft

This skill is a Decorator. It extends the skill design core with this repository's authoring workflow and verification steps. For a review, report findings with source locations and effects, then stop without edits.

## Give the skill a meaningful name

State the request that should select the skill, its result and where it stops. Pick a short lowercase, hyphenated name that identifies the task. Write a description that distinguishes it from its nearest sibling. A reader should be able to choose from the names and descriptions alone.

Compare the proposed name with every instruction. Move unrelated work to its owner. If the responsibility itself changed, check callers and installed names before renaming. For example, `clean-code-test-readability` reports what a reader understands. `clean-code-test-refactoring` can change existing tests.

## Design the Decorator

Trace one request through the Decorator. In the proposal or handoff, explain why the name fits the task, identify the core and state what each layer adds and which guarantees it preserves.

| SOLID principle | Design decision |
|---|---|
| Single responsibility | Give each maintained Markdown file one job and one reason to change. Split independently changing rules. Keep related steps together. |
| Open/closed | Add a specialized behavior in a decorator. Change the core when the rule belongs to every consumer. |
| Liskov substitution | Preserve inherited scope, safeguards and results. If the new behavior contradicts the base, choose a narrower shared core or a sibling. |
| Interface segregation | Include only the instructions the role needs. Keep independent review separate from implementation. |
| Dependency inversion | Express the required outcome in shared rules. Resolve project tools, sources and language conventions at the edge. |

Apply DRY to maintained sources. Give each rule one owner and reuse it wherever the meaning and reason to change coincide. Prefer the simplest composition that solves the current request (KISS and YAGNI). Extract a fragment when it has a distinct responsibility or real consumers.

## Find the source of the change

Read the repository instructions and trace the nearest skills through `SkillSpec` in `src/generate.rs`. Find the source that owns the rule and list the outputs that should change. Extend an existing skill when the trigger and result already match. Create a new one when users need to select the task independently.

| Source | What belongs there |
|---|---|
| Source skill or `skill-sources/cores/` | A coherent base contract. Reuse a public skill when its whole body applies. |
| `skill-sources/partials/<area>/`, `sub-agent-templates/partials/`, `agents-md/partials/`, `dev-launcher/partials/` | One focused rule or procedure in its owning area. Keep fragments free of nested includes and core markers. |
| `skill-sources/templates/`, `sub-agent-templates/templates/`, `agents-md/templates/`, `dev-launcher/templates/` (`<name>.template.md`) | The public name and description, one core marker, selected fragments and the behavior specific to this role. |
| `src/generate/catalog.rs` (`src/generate.rs`) | The core, ordered template layers, final template and output path. Register generated bases before their consumers. |

Use the same name in the template filename, frontmatter and `skills/<name>/SKILL.md` directory. Put each shared block include in its own paragraph. Use neutral roles for shared language workflows. Keep language details in their family additions.

For example, a change to FIRST belongs in `skill-sources/partials/clean-code/first.md`. A repair for a test smell belongs in the test refactoring checklist. The first change reaches test writing and test refactoring. The second leaves test writing untouched.

## Verify the composition

- Add or adapt tests for changed ownership and boundaries. Check that affected skills inherit each shared block once and unrelated skills stay unchanged. Cover new outputs in the generator fixtures and installation test.
- Regenerate with `cargo run --locked -- generate`. Inspect the diff against the intended consumers. Each generated skill must stand alone. Fix discrepancies in the maintained sources.
- Run `cargo run --locked -- generate --check` and `cargo test --locked`. For packaging changes, run `cargo run --locked -- install --skills-dir <temporary-directory>` and inspect the installed files.
- Try a representative request and one meant for a neighboring skill. Check that the name, description, steps and stopping point agree. Automated checks cannot judge whether a name conveys the right purpose.
- Update the source map and skill catalog when the composition or public surface changes. Report verification results and any remaining gaps.
