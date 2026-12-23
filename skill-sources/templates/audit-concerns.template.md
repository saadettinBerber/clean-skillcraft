---
name: audit-concerns
description: Perform a read-only audit of enduring software concerns or knowledge-bank alignment, link integrity, conflicts and derived-view freshness. Never edits concerns or renders generated views. Use when the user invokes audit-concerns.
disable-model-invocation: true
---

# Audit concerns

Perform a strictly read-only audit of the project's enduring software concerns or registered knowledge banks.

{{core}}

{{include:skill-sources/partials/development/sources.md}}

## Discover concern stores

- Resolve configured concern directories, ADRs, Markdown indexes or knowledge banks from the request, applicable `AGENTS.md` and the host environment (for example `${XDG_DATA_HOME:-$HOME/.local/share}/knowledge-bank` when present).
- Never guess or invent `kb` bank aliases. Report unavailable or unconfigured stores explicitly.

## Four-point read-only audit

1. **Code and test alignment** — Run `kb <bank> stale --json` (when using `kb`) and read full nodes with `kb <bank> show <id> --full --json` to verify rules against current code and tests. Flag broken repository paths (`git_failed`), stale nodes and orphaned references.
2. **Link, dependency and index integrity** — Check `kb <bank> missing --json`, transitive `depends-on <id> --json` and `dependents <id> --json`, and verify index files stay in sync with actual entries. For Markdown, ADR or wiki stores, check links and incoming/outgoing references directly.
3. **Conflict and duplication check** — Use `kb <bank> search "<text>" --json` (or store search) to surface contradicting rules, overlapping ownership or duplicated entries.
4. **Derived-view freshness** — Check whether derived views (such as generated `html/` directories) appear stale relative to their sources and report the gap without regenerating them.

## Report and hard stop

Report exact concern/node IDs, repository paths, `git_failed` errors, stale or orphaned entries, missing links, conflicts/duplications, derived-view freshness status and recommended maintenance actions.

- **Hard stop:** Strictly read-only. Never edit concern files, never run `kb <bank> render` and never hand-edit generated `html/`.
