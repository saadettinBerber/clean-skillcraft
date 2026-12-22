---
name: skill-crafting
description: Create, revise or review skills in clean-skillcraft. Use for meaningful skill names, responsibility boundaries, shared Markdown rules and Decorator composition in the repository generator.
---

# Craft a skill in clean-skillcraft

This skill is a Decorator. It extends the skill design core with this repository's authoring workflow and verification steps. For a review, report findings with source locations and effects, then stop without edits.

{{core}}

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

{{include:skill-sources/partials/crafting/skill-verification.md}}
