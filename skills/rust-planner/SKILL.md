---
name: rust-planner
description: Plan a Rust change using available project guidance. Present a free-form, readable engineering plan covering decisions, work order, Green checks and mandatory refactor points. Review the plan, stop for approval and hand off template rendering to plan-formatter. Use when the user invokes rust-planner.
---

Prepare the requested plan for approval. Use the inherited design steps for open questions, then continue through planning and review. Stop before development.

# Design a change before coding

When invoked on its own, end with a design proposal. When planning, carry that proposal into the plan. Leave production code and tests unchanged.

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

## Decide what needs to change

- State the intended behavior, invariants, constraints, edge cases and assumptions. Ask about ambiguity that affects the choice. Continue work that is independent of an open question.
- Prefer existing structures. Evaluate cohesion, coupling, encapsulation and testability. Introduce a pattern only when it solves an identified design problem.

## Check the design against a concrete change

Use the traced path to answer the questions that affect the proposal.

- **Ownership** — Who owns each business rule? Which data crosses that boundary and which details stay private?
- **Dependencies** — Which modules depend on which contracts? Where should external services, library types or infrastructure details be isolated from business rules?
- **Validity** — Where does each invalid state or call become impossible or get rejected? Consider module boundaries, types and access before adding runtime checks.
- **Atomicity** — Which operations must succeed together? Could concurrent callers violate the rule between a check and a write?
- **Failures** — Which layer can recover or translate the error? What should callers observe and what state must remain intact?
- **Evidence** — What enforces each guarantee, which paths could bypass it and what test or static check would detect a regression?

## Enforce architectural constraints automatically

**Team memory is not an enforcement mechanism — durable team rules must live in the codebase.** Whenever adding a new event, variant, module, or registry entry would otherwise require teammates to remember a second place to update, encode that rule at the earliest, cheapest automated gate instead of relying on prose or discipline.

- **Structure over convention (Clean Code, Ch. 17, G27, p. 301)** — Make forgetting a co-change or violating a boundary fail to compile. Prefer closed types with exhaustive dispatch (no silent catch-all fallback that hides missing variants), narrow module/package visibility, and narrow abstract contracts over open hierarchies, runtime class-to-handler lookup maps, or prose conventions.
- **Guard the boundary with a test (Clean Code, Ch. 8, p. 120)** — A rule that lives only in documentation erodes over time. Express both durable module/layer dependency boundaries and co-change/parity invariants ("whenever A changes, B must stay in sync" — registries, schemas, catalogs, event mappings) as automated architecture or contract tests so every test run catches drift, paired with deterministic static gates.
- **Static-gate exit-code contract** — Treat static-gate results conservatively: `0` is a clean pass only when no unresolved errors or skipped checks remain; non-zero exits for violations (for example `1`), usage or environment errors (for example `2`), and incomplete analysis (for example `3`) are all non-passing.
- **Add constraints early** — Decide and introduce the closed type, boundary test, or parity check during design and planning when the first event, contract, or boundary is created (while reference count is still one), before callers scatter.
- **Explicit gaps over silent prose** — Record any durable rule without an automated gate yet as an explicit enforcement gap (reason + closing condition) instead of treating prose alone as sufficient protection.
- **Workspace-tailored enforcement** — Keep concrete language versions, compiler constructs, and tool syntax in language layers or project guides rather than in this language-neutral rule.

## Propose the change

- Compare viable approaches against the same criteria. Explain the chosen change, affected components, complexity and tradeoffs.
- State the acceptance criteria, how to verify them and which questions remain open.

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

- **Enduring software concerns (any store)** — Treat the project's software-concerns store (Markdown, ADR, wiki, knowledge bank or custom store) as read-only by default during normal tasks: report staleness or code contradictions without editing it. Only authorized maintenance updates the store, and every add, update or remove must pass four checks: (1) code and test alignment (remove or update orphaned references on delete/rename), (2) link, dependency and index integrity (no broken links, missing nodes or dangling references; index kept in sync), (3) conflict and duplication check against existing concerns, and (4) any configured validator or rebuild step without hand-editing generated views.
- **Markdown, ADR, wiki or URL** — Read the relevant section and linked definitions. Cite the actual path or URL, heading and revision where relevant. Follow incoming references to assess impact.
- **Knowledge bank** — For a selected `kb` source, verify the actual registered `<bank>` name in the host environment or repository; never invent or guess bank aliases.
  - Use the exact read and impact commands: `kb <bank> top --json`, `search "<text>" --json`, `list --json`, `show <id> --full --json` (`--full` is required to read the rule text, not just metadata), `depends-on <id> --json`, `dependents <id> --json` (repeat for transitive impact), `stale --json` and `missing --json`. Parse stdout JSON, and set `KB_NO_UPDATE_CHECK=1` if stderr update notices interfere.
  - Follow the three-tier split: (1) concise principle bank for day-to-day Clean Code, SOLID, naming, LoD, test and refactoring rules; (2) project software-concerns bank (paired with its in-repo Markdown `index.md` when present) for enduring domain rules, cross-module contracts and concurrency or lifecycle invariants — map the four-point gate to `kb`: run `kb <bank> stale --json` and `show <id> --full --json` against current code and tests (1), check `missing --json`, `depends-on <id> --json` and `dependents <id> --json` plus index sync (2), check `search "<text>" --json` for conflicts/duplication (3), and regenerate via `kb <bank> render` without hand-editing `html/` (4); cite `<bank>/<id>`; (3) full books or specifications only when deeper rationale is needed.
  - Keep normal tasks read-only: report `stale` nodes or code contradictions without editing the bank, and never edit generated `html/`. Authorized bank maintenance follows the bank's maintenance rules and regenerates with `kb <bank> render`.
  - For enduring software concerns, the project's decision file (explicit path from the prompt or `AGENTS.md`, otherwise an existing decision file, defaulting to `docs/decision.md` only when creating a new file) may point to the bank under `Kaynaklar`. Keep rule text, enforcement choices and evidence out of the decision summary.

## Write for the reader

---

**Write project documents and agent briefs in plain Markdown. Read and verify the Markdown directly, without rendering or exporting HTML.**

Preserve the existing language and layout when updating a record unless the user asks for a change. For new records or missing conventions, follow the project style first and use these defaults where it leaves a choice.

- Start decision summaries, research notes and item plans with a single `#` title. Put any summary in the body. Keep the required slash command first in agent briefs.
- Omit YAML front matter, renderer-specific directives and embedded HTML. Use ordinary headings, links, lists, tables and fenced code blocks.
- Use concise Turkish. Explain an unfamiliar identifier beside its first use. Preserve commands, conditions, exceptions, evidence and order.
- Use a short heading for a group of related decisions. Put single facts on their own lines with bold labels. Keep all content visible without collapsible sections.
- Use a narrow table when rows share the same fields. Use bullets for independent rules and numbers for ordered actions. Keep each condition with its action.
- State a decision once. Link long reasoning, validation evidence and agent instructions from the relevant step. Omit unused sections and empty placeholders.
- Check that the document still conveys every applicable requirement.

## Scope the investigation

Reuse evidence that still matches the current code and request. Name the sources, open questions and who will investigate each. Keep a focused question with the main agent. For authorized parallel research, give each independent area a clear question and permitted sources. Ask for observations with locations, separate from inferences. The main agent verifies the evidence and owns the design.

## Check the sources

---

**Trace actual behavior through code and tests. Compare it with selected project guidance where available.**

- Identify affected consumers and their tests. Record gaps or stale evidence.
- For each material constraint in scope, cite its verified source, identify the current enforcement point and check whether a caller can bypass it. Flag rules that rely on people remembering them. Combine repeated observations and omit the constraint table when none apply.
- For affected logging paths, check project guidance, library, levels, format and request ID. Report material gaps.
- For parallel work, identify shared contracts, files, state and test fixtures. Record the concern and invariant each branch must preserve when integrated.

## Check business-logic consistency

---

**Each business rule is decided in one place, and every place that applies it agrees.**

- Find every place that decides or repeats the rule: code, tests, the concern and its dependents.
- Report each disagreement as a finding:
  - The same rule written twice, or with different conditions.
  - Similar cases handled in different ways or under different names.
  - A boundary treated differently in two places.
  - The rule sitting where a reader would not look for it.
- Compare documented boundaries with actual behavior when available. Report disagreements and the evidence for each.

## Map the types the change touches

---

**For every type the change will touch, say what it is for and which concern it serves.**

- **Types:** The family table names them, such as classes or structs.
- **Description:** Summarize the responsibility in about 25 words. Investigate independent reasons to change before recommending a split.
- **Concern:** Cite the evidence for this responsibility. When only code and tests are available, label the inferred concern. A type serving two concerns, such as business logic and persistence, has two reasons to change; report it as a finding.

## Write the findings

---

**Use the sections that help explain the change. Write in Turkish unless asked otherwise.**

- **Output:** Present findings inline unless a file is requested or the project specifies one. In planning, carry verified findings forward without repeating the investigation.
- **Evidence:** Each observation names its source: a file and line, an explicit user decision or a verified source location. Mark inferences as `Çıkarım`.
- **Lifetime:** The permanent rationale belongs in the designated project concerns source when available. Findings are temporary.

````markdown
# <Konu> araştırması

<Bugünkü davranışı, ilgili kaygıları ve öneriyi tek cümlede özetle.>

## Araştırma planı

| Kaynak | Araştırma sorusu | Sorumlu |
|---|---|---|
| <kod, test veya seçilen kaynak> | <yanıtı kararı etkileyecek soru> | <atanan kişi veya ajan> |

## Bulgular

- **Gözlem:** <...> (`<dosya:satır>`)
- **Gözlem:** <etki ve kanıtı> (`<kod, test veya seçilen kaynağın konumu>`)
- **Çıkarım:** <...>

## Mevcut kısıtlar

| Kısıt ve kaynak | Bugünkü koruma | Açık kalan yol |
|---|---|---|
| <kısa ad ve doğrulanmış kaynak> | <hangi bileşen neyi engelliyor, kanıtı ne?> | <ihlal senaryosu veya incelenen kapsamda saptanmadı> |

## Mantık tutarlılığı

| Kural | Karar veren | Uygulayan ya da tekrar eden | Tutarlı mı? |
|---|---|---|---|
| <kural> | <yer ya da Yok> | <yerler> | <Evet / Hayır: neden> <kural ve kanıt> |

## Değişen türler

| Tür | 25 kelimelik tarif | Kaygı kaynağı | Tek iş mi? |
|---|---|---|---|
| `<Tür>` | <türün tek sorumluluğu> | `<kod, test veya seçilen kaynağın konumu>` | <Evet / Hayır: hangi ikinci iş> |

## Varsayımlar ve açık sorular

- **Varsayım:** <...>
- **Açık soru:** <...; hangi işi engeller?>

## Tasarım önerisi

- **Seçilen** <tasarım ve gerekçesi>
- **Seçilmeyen:** <...; neden?>
- **Bedel** <ek karmaşıklık ve etkisi>
- **Kabul ölçütü** <gözlenebilir davranış ve nasıl doğrulanacağı>
````

## Execution standards

---

**Plan or coordinate the following constraints using the conversation, project instructions or decision file. Planning records the decisions without starting development.**

- Read `Geliştirme standartları` as decision/value pairs. For multiple choices, match the standard beside the item in `Yapılacak işler` and apply any journey override first. Carry forward existing choices when adapting an older plan.
- Match the item's ID in `Çalışma sırası` with its detailed plan or brief. Read shared constraints in `Birleştirme kuralları`. Distinguish worktree scheduling, development model, agent reuse and refactoring.

**Keep work items distinct.**

- Match the entire `D<n>-<git-username>` ID exactly across the plan, dependencies, work order, refactor coverage, briefs, reports and handoffs. Keep it stable when the assignee changes. Keep branch names short, descriptive and free of usernames by default (for example, `feat/d12-error-model`), adding a username only when the project explicitly requires it.
- Treat the username as part of the ID even when it contains hyphens. An unqualified number is ambiguous when several people have used it. Resolve the full ID before acting. Preserve older IDs as recorded.

**Worktrees and integration**

- With `sıralı`, process one item at a time. With `paralel worktree`, start ready items of the same order in separate worktrees from a recorded common target commit.
- Record prerequisites, branches, paths, file or symbol ownership, shared contracts, merge order, combined tests and relevant concerns. Sequence dependent edits. Assign an integration owner for independent changes to a shared file.
- Apply one conflict policy per group. With `dur ve bildir`, pause on conflict. With `orkestratör çözer`, reconcile the changes using the approved plan, tests and software concerns. Preserve the pause policy for older plans without a choice.
- During orchestration only the orchestrator updates shared plan state.

**Development and handoff**

- For `Ardışık Red ve Green` the same agent performs both steps. Follow `Ajan kullanımı` for subsequent journeys.
  - Parallel worktrees may mix built-in agents and external coding runners under the selected standard; developers run Red/Green, tests, change checks and commits while the orchestrator owns final verification and integration.
  - Use one agent per item or per journey when selected.
  - For context-based reuse, keep one developer session across consecutive journeys or items up to the chosen `Bağlam sınırı` (or an observable handoff point such as 1–2 items or 3–4 journeys) without relying on forced compaction. Separate parallel worktrees, independent plan reviews, refactors and blind readings still use distinct agents.
  - Give the next agent a fresh brief with the branch, base, last verified commit, test and check evidence, open warnings, pending refactors and next step.
- For `Paralel Red ve Green`, assign two agents in separate worktrees at the same journey base. They can overlap or stagger their starts within available capacity. Record the role, full ID, base, worktree, ownership and handoff in each brief.
  1. Red writes tests and proves the expected failure against unchanged production code. Green may draft production code concurrently in isolation.
  2. Before combining, match the verified Red handoff to the full ID, unchanged base, test commit or patch and failure evidence. Apply the draft to verified Red in the item worktree. Preserve Red before Green. If a hook prevents a Red commit, keep the failing test patch and output.
  3. The Green agent verifies the combined work inside Green. Apply the selected conflict policy if needed. The orchestrator verifies the result before advancing.

For a pipeline across independent items, keep each handoff tied to its own base. Red can move on only after preserving the previous handoff. Reuse a worktree only when the previous work is safe and no active agent needs it. When a dependency or shared edit changes the base, wait for the prerequisite and renew Red evidence before Green. Never let the next item bypass a scheduled refactor or review.

**Green is complete only when the affected tests and project change check pass together on the same code.** Include the range since the pre-Red base, warning dispositions and verification evidence in every handoff.

**Refactoring is mandatory.**

- Map every journey or slice to a refactor point during planning. Use journey, item or group ends, or exact `R<n>` steps in `Çalışma sırası`. A point can fall within an item or span items.
- Record its trigger, covered range, pre-change base, worktree and checklist evidence. For a cross-branch range integrate all covered changes first and use their common pre-change base.
- Pause the affected sequence at each point. Apply the full production and test checklists at that point, run covered tests and check whole affected units from the recorded base. Follow the refactor scale rule: `1–3` files may be audited and applied by a single refactor agent; `4+` files use two-stage refactoring (read-only multi-lens audit across the relevant focused single-responsibility review skills — `naming-clean`, `smells-clean`, `errors-clean`, `solid-clean`, `demeter-clean`, `concurrency-clean`, `first-clean`, `constraints-clean` — with any configured deterministic sensor or check output sliced to each matching lens, then orchestrator filtering into disjoint file groups and parallel application before combined verification). Record the disposition result even when no edit was needed. Never close work with an uncovered or pending refactor.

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

## Project verification

Use the approved checks from the conversation, applicable `AGENTS.md` or an existing decision file. Confirm their invocation, coverage and success criteria against the project's scripts, CI or tool documentation. A scoped agent uses only the verified instructions in its brief.

- **Change check** — Identify the project's way to check the affected code. Include committed and uncommitted work since the relevant base. If the tool cannot select that range, use a verified broader check or report the coverage gap. On structural move/rename branches (`git mv`), whole-file or `--no-renames` diff checks treat moved legacy code as newly written; verify changed lines and newly authored files on the move branch, and anchor whole-file refactors or mutation audits on a post-move base or the newly changed logic.
- **Final and mutation testing** — Respect existing requirements and the selected owner, trigger and scope for each. `Karar verilmedi` adds no schedule and cancels no requirement. If a combined command includes mutation testing, account for it before scheduling either. Clarify incompatible schedules before running it.
- **Evidence** — Record the check, base, tested tree, configuration, actual scope, result and warnings. Reuse results only for identical inputs and proven coverage. A suite already covered by a combined check needs no second run. A changed tree needs fresh evidence.
- **Gaps** — An empty comparison, missing tool, skipped check or failed invocation cannot establish success. Use an approved equivalent when available. Otherwise report the missing coverage and ask for the necessary choice before declaring a required check complete.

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

## Plan, then stop

---

**Reuse current research, present a free-form, readable engineering plan, run plan review and stop for approval. Planning never starts implementation or dispatches development work.**

- For standalone onboarding or harness configuration use `/development-setup`. For a standalone decision record use `/decision`. For rendering an approved plan into repository Markdown templates or sub-agent brief files use `/plan-formatter`. Reuse confirmed choices and flag stale evidence; none of these skills is a prerequisite.
- Follow the project's decision guide when available. Reuse existing decisions from the conversation and project instructions. Ask only about missing choices that affect the work.
- Present the plan in plain, concise engineering prose, lists or small tables that fit the change. Rigid repository templates and brief files are not required during planning.
- Run the **plan review** before approval. Show findings, apply accepted revisions and identify open questions that block an item.
- Leave production code, test code, `AGENTS.md` and harness settings unchanged during planning.

## What a complete plan decides

---

**Cover every engineering decision the reviewer and implementers need, regardless of formatting.**

- **Item identity and scope:** Assign a unique item ID when needed (explicit or verified Git username suffix if creating repo files), observable acceptance criterion, prerequisites and explicit exclusions.
- **Constraints and protection:** For each material software concern affected, name the verified reference (bank and node ID when available), the enforcing component, the invalid action it prevents and the check that would expose a regression. Omit when none apply. When a durable rule or closed event/variant set would break if teammates forget a second update site, tie it to a compile-time exhaustiveness construct or an automated boundary/parity test in the journey where the boundary is created (or record an explicit enforcement gap).
- **Risks:** Include only credible failure, concurrency, data integrity and resource risks, tied to the journey, observable outcome and verification. Note plausible defects for mutation testing when due.
- **Test boundary:** Name the public interface tests drive, what they catch, what remains for other tests and an existing test to follow.
- **Ordered journeys:** Sequence small journeys so each builds on the last, with explicit links to mandatory refactor points:
  - **Red:** Test name in the family's form, setup (FIRST), expected outcome, failure reason, applicable principle and a reachable distinguishing case that separates intended behavior from a plausible mistake. When the type system already excludes an invalid state, verify that guarantee and note any approved passing boundary-test exception.
  - **Green:** Approved behavior and design, the owner of each affected decision, the guarantee callers must still distinguish, the test and check loop before committing, and any required log (event, project level, fields and test; omit when no log is needed).
  - **Refactor:** Link every journey and slice (including tails) to a mandatory point covering both production quality and tests (FIRST and defect-detection preservation), with trigger, scope, base and owner. If refactor breaks a test, fix or revert back to Green; new behavior starts a new Red.
- **Work order and parallelism:** Specify execution order, equal order for concurrent work, distinct worktrees and write ownership, shared boundaries, common base commit, merge owner and order, conflict policy and combined tests.
- **Verification and policy:** Record verified commands, exact scope, base, success criteria and warning policy for Green, Refactor, blind reading and closure checks (including mutation testing when selected). Flag missing required checks before dispatch.
- **Finish criteria:** State when the item completes: journey and dependent tests pass, full branch range and closure checks are verified, concerns are reconciled with evidence and all refactor points have evidence.

## Hand off to formatting

---

**Stop after presenting the reviewed plan and obtaining approval.**

- Do not emit rigid repository decision tables, item-plan templates or sub-agent brief files during planning unless the user explicitly asks for them.
- Once the user approves the plan (or confirms the decisions to persist), hand the approved plan and any target paths to `/plan-formatter` to render `docs/decision.md` (or the project's decision file), `docs/plans/D<n>-<git-username>.md` and `docs/plans/sub-agent/*.md` briefs without changing any engineering decision.

**Rust evidence** — Check public contracts, ownership, borrowing, visibility and error handling against the affected types and their tests. Cite the project's selected Rust guidance when available.
