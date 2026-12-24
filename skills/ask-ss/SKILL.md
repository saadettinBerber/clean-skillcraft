---
name: ask-ss
description: Live clean-skillcraft skill selector (`ss` = skillcraft skills). Reads installed clean-skillcraft skill metadata or the repository checkout without hard-coding the catalog, summarizes or recommends matching skills in a concise table, and stops without running any skill. Unlike `java-next-step` or `rust-next-step` (which route the next workflow step from active repository state), `ask-ss` browses and recommends across the skill catalog. Use when the user invokes ask-ss.
disable-model-invocation: true
---

# Select a clean-skillcraft skill

`ask-ss` (`ss` = skillcraft skills) discovers available `clean-skillcraft` skills live at invocation time so recommendations stay accurate as the repository changes.

## Live skill-selection contract

- **Verify from live metadata only:** Read skill frontmatter (`name`, `description`, `disable-model-invocation`) from the active catalog or installed skill root. Never hard-code, guess or invent skill names.
- **Plain, terse output:** Lead with the matching skill(s) in a compact plain-Markdown table. Briefly explain unfamiliar labels or abbreviations and distinguish close siblings without unsolicited how-to prose.
- **Read-only boundary:** Recommend skills and stop without editing files, changing repository state, installing packages or invoking another skill.

## Discover clean-skillcraft skills live

1. If the current workspace's `Cargo.toml` declares package `clean-skillcraft` and `skills/` exists, read only the frontmatter (`name`, `description`, `disable-model-invocation`) from each `skills/*/SKILL.md`.
2. Otherwise, scan `$HOME/.agents/skills/*/` (or the active installed skill root) and include **only** directories containing `.clean-skillcraft-source.json` whose `"source"` belongs to `clean-skillcraft`, reading only each matching skill's `SKILL.md` frontmatter (`name`, `description`, `disable-model-invocation`). Ignore unrelated third-party skills.
3. Never hard-code, guess or invent skill names. If no `clean-skillcraft` skills are found in either location, report the gap honestly and stop.

## Present a concise table

- **General overview (no specific task):** Group discovered skills cleanly in a compact plain-Markdown table. Collapse symmetric language pairs (`java-*` / `rust-*` sharing the same role) into single `<lang>-*` (`java` / `rust`) rows, group focused `<topic>-clean` lenses together, and mark human-only skills (`disable-model-invocation: true`) as `/<name>`.
- **Task-specific request:** Recommend the best 1–3 matching skills in a short table (`Skill | Why it fits | Invocation`), noting human-only `/<name>` shortcuts and distinguishing close neighbors briefly.
- **No unsolicited how-to prose:** Keep rows terse so the user immediately sees which skill to pick. Provide step-by-step usage instructions or flags only if the user asks how to use a skill.

## Hard stop

- Strictly read-only. Never edit files, mutate Git state, install skills or invoke another skill on the user's behalf.
