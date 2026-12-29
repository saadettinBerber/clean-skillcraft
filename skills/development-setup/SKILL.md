---
name: development-setup
description: Onboard a project by inspecting its code, tests and constraints and recommending a development workflow. Use before planning to choose standards, checks, worktrees and agent handoffs. Propose by default. Configure supported project settings only on explicit request.
---

# Set up a development workflow

Help a new contributor answer how to work here and which choices still need agreement. Keep this investigation read-only. Apply the research steps to the workflow, using one representative change to check assumptions.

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

## Establish what already works

1. Locate repository instructions, existing decisions, target branch, languages, build manifests and CI. Trace a representative entry point to its owning module and tests. Cite the files that establish conventions and prerequisites. Distinguish observed practice from required policy.
2. Identify the normal local test, change check, integration suite and release checks. Verify commands, tooling, scope, baseline and warning rules against scripts or CI. Check whether a command also runs end-to-end or mutation tests. Note whether heavy UI or framework dependencies slow local tests or mutation runs and, when observed, propose workspace/core separation or local build-cache/linker options without modifying machine settings automatically. Mark unrun checks and missing dependencies explicitly. Do not install tools or run a suite for onboarding.
3. Identify the contributor's goals, available disk, agent capacity and relevant usage limits where observable. Check whether the work shares files, state or fixtures. Ask only about unresolved constraints that could change a recommendation.

## Project sources

---

**Apply Clean Code principles in every project. Let the user and the project identify the sources.**

- Use names that reveal intent, focused responsibilities and explicit boundaries. Keep related behavior together, dependencies visible and tests readable.
- When a scoped development or refactor brief limits access, use only its supplied rules, evidence and any read-only sources it explicitly lists. Otherwise resolve each topic independently from the current conversation, applicable `AGENTS.md` and the project's decision file (explicit path from the prompt or `AGENTS.md`, otherwise an existing decision file, defaulting to `docs/decision.md` only when creating a new file). Respect explicit task choices and the scope of project rules. Ask about an unresolved conflict only if it affects the decision.
- A decision file, external reference and knowledge bank are all optional. Never create a file just to discover sources. With no specified source, use the code, tests and these principles. Distinguish observations from inferences and state any consequential gaps.
- If a selected source is unavailable, report the gap. Continue independent work without inventing a replacement, citation or bank alias.

**Verify only the selected references.**

- **Enduring software concerns (any store)** — Treat the project's software-concerns store (Markdown, ADR, wiki, knowledge bank or custom store) as read-only by default during normal tasks: report staleness or code contradictions without editing it. Only authorized maintenance updates the store, and every add, update or remove must pass four checks: (1) code and test alignment (remove or update orphaned references on delete/rename), (2) link, dependency and index integrity (no broken links, missing nodes or dangling references; index kept in sync), (3) conflict and duplication check against existing concerns, and (4) any configured validator or rebuild step without hand-editing generated views.
- **Markdown, ADR, wiki or URL** — Read the relevant section and linked definitions. Cite the actual path or URL, heading and revision where relevant. Follow incoming references to assess impact.
- **Knowledge bank** — For a selected `kb` source, verify the actual registered `<bank>` name in the host environment or repository; never invent or guess bank aliases.
  - Use the exact read and impact commands: `kb <bank> top --json`, `search "<text>" --json`, `list --json`, `show <id> --full --json` (`--full` is required to read the rule text, not just metadata), `depends-on <id> --json`, `dependents <id> --json` (repeat for transitive impact), `stale --json` and `missing --json`. Parse stdout JSON, and set `KB_NO_UPDATE_CHECK=1` if stderr update notices interfere.
  - Follow the three-tier split: (1) concise principle bank for day-to-day Clean Code, SOLID, naming, LoD, test and refactoring rules; (2) project software-concerns bank (paired with its in-repo Markdown `index.md` when present) for enduring domain rules, cross-module contracts and concurrency or lifecycle invariants — map the four-point gate to `kb`: run `kb <bank> stale --json` and `show <id> --full --json` against current code and tests (1), check `missing --json`, `depends-on <id> --json` and `dependents <id> --json` plus index sync (2), check `search "<text>" --json` for conflicts/duplication (3), and regenerate via `kb <bank> render` without hand-editing `html/` (4); cite `<bank>/<id>`; (3) full books or specifications only when deeper rationale is needed.
  - Keep normal tasks read-only: report `stale` nodes or code contradictions without editing the bank, and never edit generated `html/`. Authorized bank maintenance follows the bank's maintenance rules and regenerates with `kb <bank> render`.
  - For enduring software concerns, the project's decision file (explicit path from the prompt or `AGENTS.md`, otherwise an existing decision file, defaulting to `docs/decision.md` only when creating a new file) may point to the bank under `Kaynaklar`. Keep rule text, enforcement choices and evidence out of the decision summary.

## Choose development standards

Reuse the project's current choices. For each unresolved choice that affects the work, explain how the alternatives change the handoff, verification cost or risk. Recommend a feasible option and distinguish it from an approved decision.

- Prefer sequential items for shared state or dependencies. For independent work in parallel worktrees, agree on the base, ownership, order of integration, conflict policy and combined verification.
- Choose the development model separately from worktree scheduling. Parallel worktrees may combine built-in agents and external coding runners while reserving independent high-reasoning reviewers for plan review, wide refactors and blind reading. For sequential Red and Green record agent reuse and any context threshold or observable handoff point. For parallel Red and Green record both roles, isolated worktrees, the common base and the verified Red handoff in the brief.
- Name the verified checks for Green and refactor with their respective scopes. Flag refactor-only change checks for review. For each additional check record the selected trigger, owner, scope and any included tests.
- Set a mandatory production and test refactor after each journey, item or group, or name the exact steps and covered range. Include the final partial group. For `1–3` files a single refactor agent may audit and apply directly; for `4+` files prefer two-stage refactoring (read-only multi-lens audit, orchestrator filtering into disjoint file groups, then parallel application). Place the selected independent reading after the covering refactor, whether per journey, item, group or once at the end. Ask about incompatible timing.
- Record unresolved Final or mutation scheduling as `Karar verilmedi`. This sets no new schedule and leaves existing checks in force. When Final or mutation testing runs long, recommend running it on a separate branch and worktree cut from the verified target branch so the user can test the target branch immediately while any resulting fixes return via a separate verified merge.

**Journey formats** — Offer existing choices first. The user can change these formats or add one. Keep the selected name in the summary and apply its details in the item plan.

- **Tam** — One behavior per journey. Write the full template with setup, expected failure, approved design, relevant logging and evidence for each criterion. Cite verified sources where available.
- **Kısa** — Group related behaviors. In the item plan give the test name and expectation, one sentence for implementation, Red evidence and Green test and check results.
- **Az** — Use the acceptance sentence directly. No separate item plan. The main agent writes each slice brief just before dispatch. Keep its Red evidence and Green verification.
- Every format includes mandatory refactor coverage. Put the checklist at the covering point. Keep custom briefing rules in the corresponding agent brief.

## Choose a workflow within resource limits

Explain the bottleneck, its effect, the feasible choices and their trade-offs. Recommend the smallest arrangement that meets the task. Distinguish measured limits, user estimates and unknowns. Ask only about missing choices that would change the plan. Keep transient readings out of permanent defaults.

| Signal | Recommendation and fallback |
|---|---|
| Low disk space | Check free space on the checkout and build volumes. Estimate peak use from a comparable checkout, build outputs, dependencies and temporary copies. Reuse one Red and one Green worktree across items. If even that pair will not fit, delay work or agree on sequential isolation. Protect unmerged work, local files and logs. Clean only authorized, inactive outputs. |
| Few agent slots | Count the coordinator and reserve capacity for independent review when due. Queue work if a role cannot start. With `Ardışık Red ve Green`, one developer can alternate Red and Green in separate worktrees. A required independent review still needs a different reviewer. |
| API rate limit | Check both request and token rates across all agents. Stagger starts, batch reads, respect retry delays and reduce concurrency on throttling. Two roles can alternate requests. With headroom, Red can test the next independent item while Green implements the last verified Red. Extra agents consume the same shared budget. |
| Small remaining quota or five-hour usage window | Use reported remaining usage and reset time when available. Budget for final checks and review, split at verified commits, reuse agents and proceed sequentially. If the next slice will not fit, save a handoff and resume after capacity returns. Serial work reduces bursts but cannot guarantee a quota will last. |

Apply the tightest constraint. Preserve the verified Red handoff, separate worktrees when required and the agreed E2E schedule. Recheck capacity before increasing concurrency. Record the selected arrangement, fallback and trigger for changing it.

**Context management.** For a requested 50% threshold, check the harness and effective window for each agent. Prefer a native percentage trigger. For a token threshold use half the usable window, rounded down, and recalculate after model or window changes. Distinguish in-turn checks from turn-end compaction. Treat this guidance as advice. Only an explicitly requested setup step may apply authorized settings, verify the loaded configuration and report which agents inherit it. If unsupported or unobservable, say so and use a checkpoint or fresh agent at a verified boundary. Never claim that a prompt triggered compaction. Carry forward the task, worktrees, verified revision, evidence, pending risks and next action. Compaction does not replenish API quota.

## Configure only on explicit request

For a requested harness change, verify the installed version, supported keys, effective model and project layer before editing. Change only authorized project settings. Preserve unrelated values and global defaults. If support or the usable window is unknown, leave the affected setting alone and explain the checkpoint fallback.

For example, check the [Codex configuration reference](https://developers.openai.com/codex/config-reference/) against the installed harness. In a trusted project that supports these keys, use the project's `.codex/config.toml` for a requested 50% threshold.

- For turn-end compaction, set `model_post_turn_compact_threshold_percent = 50`.
- For in-turn compaction, set `model_auto_compact_token_limit` to half the verified usable window in tokens, rounded down, with `model_auto_compact_token_limit_scope = "total"`. Check the model and usable fraction for each affected agent. Avoid one fixed threshold across unequal windows.

Verify syntax and inspect the effective settings from the project directory. Confirm which agents load the values and whether a restart is needed. If verification fails, undo only your failed edit, explain the gap and provide the handoff fallback. Report the path, previous and effective values and evidence. Distinguish loaded settings from an observed compaction event.

## Hand off the choices

Return a compact inline proposal with the observed baseline, confirmed choices, recommended changes and reasons, fallback triggers and unanswered questions. Explain the first verification step and when to reassess. For example, when two items edit the same module, sequence them even if two worktrees fit.

For a requested decision file, pass only approved choices and their sources to `/decision`. For a project `AGENTS.md` or nested module guides, pass observed commands, local tools and boundaries to `/agents-md`. For a feature plan, pass the confirmed workflow to the appropriate planner. Stop after the proposal and any requested configuration. Leave development, worktree creation and dispatch to their owners.
