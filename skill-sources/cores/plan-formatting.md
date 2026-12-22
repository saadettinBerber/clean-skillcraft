---
name: plan-formatting
description: Language-neutral rules for rendering approved engineering plans into repository Markdown templates without altering decisions.
---

## Format an approved plan

---

**Render an approved plan into repository templates without inventing, dropping, or changing any decision.**

Read the approved plan, the project's decision file (if present), and `AGENTS.md` (if present). Map each confirmed decision into the requested template files while keeping the meaning identical.

- **Preserve every decision:** Keep every engineering decision, constraint, command, owner, acceptance condition, warning policy, work order, and scope boundary intact. Do not add new tasks, relax checks, omit caveats, or re-sequence work.
- **Resolve edge details from context:** Pull language-specific skill names, test forms, check commands, and file paths from the approved plan, `AGENTS.md`, or the project's decision file. Keep this core free of language-specific assumptions.
- **Flag gaps instead of guessing:** If a required field (such as a Git username handle, base commit, verification command, branch/worktree, or owner) is missing or ambiguous, stop and ask the user or mark it as an explicit open question rather than fabricating a value.
- **Keep output consistent:** Align item IDs, links, order numbers, acceptance criteria, refactor triggers, and handoff targets across the decision summary, item plans, and sub-agent briefs. Leave unused template sections out when no decision backs them.
- **Hard stop:** Only create or update the requested decision summary, item plan, and sub-agent brief Markdown files (or return formatted Markdown inline when requested). Do not edit production or test code, run implementation or test commands, commit, push, or dispatch sub-agents.
