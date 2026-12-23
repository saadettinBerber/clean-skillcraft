---
name: audit-concerns
description: Perform a read-only audit of enduring software concerns or knowledge-bank alignment, link integrity, conflicts and derived-view freshness. Never edits concerns or renders generated views. Use when the user invokes audit-concerns.
disable-model-invocation: true
---

# Audit concerns

Perform a strictly read-only audit of the project's enduring software concerns or registered knowledge banks.

## Research the codebase

- Clarify the question, constraints, and unknowns. Read relevant project instructions.
- Find the entry points and responsible modules. Use architecture notes to orient yourself, then verify the code.
- Search filenames, symbols, and domain terms. Read matches in context and let findings guide the next search.
- Trace callers, data flow, dependencies, and configuration to establish which implementation runs.
- For a relevant constraint, follow a concrete invalid action to the code that prevents or detects it. Look for paths around that protection, including alternate callers and concurrent writes where relevant.
- Compare implementation, tests, and documentation. Consider alternate paths and failure cases.
- Challenge assumptions with counterevidence. Trace a concrete case and use the smallest safe check that distinguishes explanations.
- When a search misses, reconsider terms, scope, ignored files, and dynamic references before claiming absence.
- End the investigation when evidence answers the question. In a standalone inquiry, report the conclusion, locations, checks and uncertainty without editing files. For a design or plan, use that evidence in the requested output.

## Project sources

---

**Apply Clean Code principles in every project. Let the user and the project identify the sources.**

- Use names that reveal intent, focused responsibilities and explicit boundaries. Keep related behavior together, dependencies visible and tests readable.
- When a scoped development or refactor brief limits access, use only its supplied rules, evidence and any read-only sources it explicitly lists. Otherwise resolve each topic independently from the current conversation, applicable `AGENTS.md` and the project's decision file (explicit path from the prompt or `AGENTS.md`, otherwise an existing decision file, defaulting to `docs/decision.md` only when creating a new file). Respect explicit task choices and the scope of project rules. Ask about an unresolved conflict only if it affects the decision.
- A decision file, external reference and knowledge bank are all optional. Never create a file just to discover sources. With no specified source, use the code, tests and these principles. Distinguish observations from inferences and state any consequential gaps.
- If a selected source is unavailable, report the gap. Continue independent work without inventing a replacement, citation or bank alias.

**Verify only the selected references.**

- **Enduring software concerns (any store)** — Treat the project's software-concerns store (Markdown, ADR, wiki, knowledge bank or custom store) as read-only by default during normal tasks: report staleness or code contradictions without editing it. Only authorized maintenance updates the store, and every add, update or remove must pass four checks: (1) code and test alignment (remove or update orphaned references on delete/rename), (2) link, dependency and index integrity (no broken links, missing nodes or dangling references; index kept in sync), (3) conflict and duplication check against existing concerns, and (4) running any configured validator or rebuild step without hand-editing derived views.
- **Markdown, ADR, wiki or URL** — Read the relevant section and linked definitions. Cite the actual path or URL, heading and revision where relevant. Follow incoming references to assess impact.
- **Knowledge bank** — For a selected `kb` source, verify the actual registered `<bank>` name in the host environment or repository; never invent or guess bank aliases.
  - Use the exact read and impact commands: `kb <bank> top --json`, `search "<text>" --json`, `list --json`, `show <id> --full --json` (`--full` is required to read the rule text, not just metadata), `depends-on <id> --json`, `dependents <id> --json` (repeat for transitive impact), `stale --json` and `missing --json`. Parse stdout JSON, and set `KB_NO_UPDATE_CHECK=1` if stderr update notices interfere.
  - Follow the three-tier split: (1) concise principle bank for day-to-day Clean Code, SOLID, naming, LoD, test and refactoring rules; (2) project software-concerns bank (paired with its in-repo Markdown `index.md` when present) for enduring domain rules, cross-module contracts and concurrency or lifecycle invariants — map the four-point gate to `kb`: run `kb <bank> stale --json` and `show <id> --full --json` against current code and tests (1), check `missing --json`, `depends-on <id> --json` and `dependents <id> --json` plus index sync (2), check `search "<text>" --json` for conflicts/duplication (3), and regenerate via `kb <bank> render` without hand-editing `html/` (4); cite `<bank>/<id>`; (3) full books or specifications only when deeper rationale is needed.
  - Keep normal tasks read-only: report `stale` nodes or code contradictions without editing the bank, and never edit generated `html/`. Authorized bank maintenance follows the bank's maintenance rules and regenerates with `kb <bank> render`.
  - For enduring software concerns, the project's decision file (explicit path from the prompt or `AGENTS.md`, otherwise an existing decision file, defaulting to `docs/decision.md` only when creating a new file) may point to the bank under `Kaynaklar`. Keep rule text, enforcement choices and evidence out of the decision summary.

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
