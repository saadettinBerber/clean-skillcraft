---
name: rust-plan-review
description: Review a Rust plan with independent reviewers. Verify project sources, worktree integration, acceptance tests and refactor coverage without editing files. Use when rust-planner completes a plan or on request.
---

# Review a Rust plan

Review the supplied plan without editing files. Return findings to `rust-planner` for the user’s decision.

## Rust family

---

| Role | Rust |
|---|---|
| Research skill | `rust-thinking-before-coding` |
| Planner | `rust-planner` |
| Plan review | `rust-plan-review` |
| Plan formatter | `plan-formatter` |
| Refactoring skill | `rust-refactoring` |
| Developer | `rust-developer` |
| Red developer | `rust-developer-red` |
| Green developer | `rust-developer-green` |
| Orchestrator | `rust-orchestrator` |
| Next-step skill | `rust-next-step` |
| Types | Structs, enums and traits, with their `impl` blocks |
| Test | A `#[test]` function whose snake_case English name states the behavior; unit tests sit in the module's `#[cfg(test)] mod tests`, tests through the public API under `tests/` |
| Source reference | `src/file.rs:42` |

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

## Review the proposed work

Read the supplied plan, including inline decisions, available research, briefs and referenced code. Assess the proposed behavior and evidence. Leave implementation, file updates and dispatch to their owners.

| Area | What to verify |
|---|---|
| Names and tests | Names express intent. The test boundary and behavior match the acceptance criterion and the language's test conventions. Which credible mistake could pass the proposed example? Check that the decisive input can reach this boundary. |
| Functions | Each operation has one responsibility, explicit inputs, clear effects and a failure path. |
| Types and language | Each type serves one concern and follows the selected language guidance. Check whether construction, visibility, mutation and module boundaries exclude invalid use. Trace any proposed conversion to the last caller that needs the distinction. Flag unnecessary wrappers. |
| Logic and logging | Trace each rule to its owner. Check consistency across callers, alternate entry points and concurrent updates. Verify project logging conventions and protection of sensitive data. |
| Plan consistency | Trace acceptance, verification, dependencies and integration across items. The main reviewer reconciles all findings. |

- **Sources:** Check that each claim follows from code, tests, explicit decisions or verified references. Check that each brief carries the applicable constraints. A missing optional file or bank alone is no finding.
- **Free-form plans:** Evaluate free-form or inline plans on engineering substance. Do not flag missing Markdown template tables or ungenerated sub-agent brief files when template formatting is deferred to `plan-formatter`.
- **Constraint enforcement:** In the existing type and logic reviews, trace each affected constraint from its source to the proposed mechanism and a check that would expose its failure. Flag reliance on memory or prose, an unprotected path, or evidence that misses the violation. Accept proven compiler guarantees without redundant runtime tests. Keep the mapping in the item or brief, outside the decision summary.
- **Item IDs:** For new work verify the Git username suffix, unique full IDs and matching file paths. Trace references by exact ID. Equal numbers for different owners are valid. Flag duplicate full IDs, ambiguous dependencies and mismatched briefs.
- **Journeys:** Check every acceptance condition has a test, Red has a reason, Green includes the test/check loop, and briefs match their format and role. For parallel Red/Green verify isolation, common base and Red evidence before integration. For context reuse verify the handoff rule.
- **Verification:** Check the selected project commands against their actual scope, base and success criteria. Flag missing required checks, unsupported options, duplicate suites, hidden mutation runs or a schedule inferred from an undecided choice.
- **Refactor coverage:** Trace every journey and slice to a mandatory point, including any tail after the last explicit trigger. Check the base, branch availability and reading order. Confirm the same point covers production quality, FIRST and evidence that the tests still catch the intended defects. Check that deferred criteria live at the covering point. Flag early reading or cleanup.
- **Parallel plan:** Check prerequisites, shared contracts, distinct worktrees and write ownership, ordered merges, a consistent group conflict policy, concern references and tests covering both sides. Flag dependent edits scheduled concurrently and unowned overlap. Independent edits in a shared file require an explicit integration owner.

## Independent review

- Follow the selected review model and reuse verified findings for unchanged scope. For independent review, announce the assignments. By default group the first four areas into two reviews for one or two items and one per area for larger plans. Respect a requested reviewer count.
- Give each reviewer only its assigned area, relevant plan sections, code paths, verified rules and reporting format. Withhold other reviewers’ findings. If independent review is unavailable, record that limitation and leave required independent checks open.
- Review the selected format in `Geliştirme standartları`. Check that the summary is readable in plain Markdown and preserves exceptions and order. For an item without a plan file, use its acceptance sentence, work order and any available inline details or slice briefs.
- Request the precise location (for example `D2-ayse · Y1 · Red`), rule, evidence, impact and proposed change for each finding.

## Merge the findings

---

**Check every finding yourself before it reaches the user; a report is not proof.**

- Merge duplicates and keep the clearest wording.
- Drop a finding whose place is not in the plan or whose rule the evidence does not support; say why it was dropped.
- Order by the cost of missing it: wrong behavior and misplaced rules first, then structure, then names.

## Report

---

**Show the findings with the plan, then stop.**

| Location | Impact | Finding and evidence | Rule | Proposed change |
|---|---|---|---|---|

- Say how many findings each reviewer gave and how many were dropped.
- The user picks the findings to accept; the **planner** applies them and the plan goes to approval.

**Rust evidence** — Check public contracts, ownership, borrowing, visibility and error handling against the affected types and their tests. Cite the project's selected Rust guidance when available.
