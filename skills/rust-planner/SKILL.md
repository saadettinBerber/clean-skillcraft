---
name: rust-planner
description: Plan a Rust change using available project guidance. Present a compact inline or file-based plan with the work order, Green checks and required refactor points. Review the plan and stop for approval. Use when the user invokes rust-planner.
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

- **Markdown or URL** — Read the relevant section and linked definitions. Cite the actual path or URL, heading and revision where relevant. Follow incoming references to assess impact.
- **Knowledge bank** — For a selected `kb` source, verify the actual registered `<bank>` name in the host environment or repository; never invent or guess bank aliases.
  - Use the exact read and impact commands: `kb <bank> top --json`, `search "<text>" --json`, `list --json`, `show <id> --full --json` (`--full` is required to read the rule text, not just metadata), `depends-on <id> --json`, `dependents <id> --json` (repeat for transitive impact), `stale --json` and `missing --json`. Parse stdout JSON, and set `KB_NO_UPDATE_CHECK=1` if stderr update notices interfere.
  - Follow the three-tier split: (1) concise principle bank for day-to-day Clean Code, SOLID, naming, LoD, test and refactoring rules; (2) project software-concerns bank (paired with its in-repo Markdown `index.md` when present) for enduring domain rules, cross-module contracts and concurrency or lifecycle invariants — run `kb <bank> stale --json` before trusting code-citing pages, inspect `dependents <id>`, verify against current code and tests, and cite `<bank>/<id>`; (3) full books or specifications only when deeper rationale is needed.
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
- Pause the affected sequence at each point. Apply the full production and test checklists at that point, run covered tests and check whole affected units from the recorded base. For 1–3 files a single refactor agent may audit and apply directly; for wide group refactors (5+ files) have a high-reasoning auditor report read-only findings first, let the orchestrator filter and partition them into disjoint file groups, and dispatch parallel workers to apply before combined verification. Record the result even when no edit was needed. Never close work with an uncovered or pending refactor.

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
- Set a mandatory production and test refactor after each journey, item or group, or name the exact steps and covered range. Include the final partial group. For 5+ files prefer two-stage refactoring (read-only audit, orchestrator filtering into disjoint file groups, then parallel application). Place the selected independent reading after the covering refactor, whether per journey, item, group or once at the end. Ask about incompatible timing.
- Record unresolved Final or mutation scheduling as `Karar verilmedi`. This sets no new schedule and leaves existing checks in force. When Final or mutation testing runs long, recommend running it on a separate branch and worktree cut from the verified target branch so the user can test the target branch immediately while any resulting fixes return via a separate verified merge.

**Journey formats** — Offer existing choices first. The user can change these formats or add one. Keep the selected name in the summary and apply its details in the item plan.

- **Tam** — One behavior per journey. Write the full template with setup, expected failure, approved design, relevant logging and evidence for each criterion. Cite verified sources where available.
- **Kısa** — Group related behaviors. In the item plan give the test name and expectation, one sentence for implementation, Red evidence and Green test and check results.
- **Az** — Use the acceptance sentence directly. No separate item plan. The main agent writes each slice brief just before dispatch. Keep its Red evidence and Green verification.
- Every format includes mandatory refactor coverage. Put the checklist at the covering point. Keep custom briefing rules in the corresponding agent brief.

## Assign work item IDs

---

**Use `D<n>-<git-username>` for each new item. The username identifies the person opening the item.**

1. Use the Git username explicitly supplied for that person or verified for the repository's Git host. For the current user, `git config --get user.name` may be a display name. Use it only when known to be their username. If unclear, ask for the handle. Never infer it from an email, remote owner or agent name.
2. For that username, take the highest number used in the plan, existing files, known branches and history, then add one. Start at 1 for a new contributor. Keep the complete handle, including hyphens. Reject path separators or unsafe filename components.
3. Check the full ID and destination paths before writing. If another session took the number, choose the next unused one before publishing. Never overwrite another item. Preserve existing IDs, including legacy unqualified IDs, unless the user requests a migration.

Replace the placeholders with actual IDs in the summary and files. For example, `D1-ayse` and `D1-mert` coexist. The next item by `ayse` is `D2-ayse`.

## Plan files

---

**Keep the summary short and the execution details with their owners.**

| File when used | Contents |
|---|---|
| `<decision-file>` (default `docs/decision.md`) | Target, sources, standards, work, order and merge rules |
| `docs/plans/research.md` | Observations, design, source evidence and affected dependencies |
| `docs/plans/D<n>-<git-username>.md` | Item scope, test boundary, journeys, verification and finish |
| `docs/plans/sub-agent/D<n>-<git-username>-Y<m>.md` | One journey's self-contained brief |
| `docs/plans/sub-agent/D<n>-<git-username>-R.md` or `S<k>-R.md` | Item or group refactor brief |
| `docs/plans/sub-agent/R<n>.md` | Explicit refactor point covering named journeys, slices or items |
| `docs/plans/sub-agent/D<n>-<git-username>-<k>.md` | A slice brief for work without an item plan |

- Resolve the project's decision file from the prompt or `AGENTS.md` first, keep an existing decision file at its current path and adapt relative links, and use `docs/decision.md` only for a new file when no other path is specified.
- The planner updates plans in place. Preserve item IDs and never reuse them. Keep evidence tied to the revision it verified.
- Check the Markdown links, work IDs and references between the summary, plans and briefs.

## Decision summary

---

**Record the actual choices only. Adapt this example to the existing conventions for a file or an inline plan.**

- **Kaynaklar** — List the selected source for each topic and its actual location. Include scope, priority or write access only when relevant. The planner keeps detailed citations in the research or item plan. If there are no selected references, omit this section.
- **Geliştirme standartları** — Use a two-column table for one standard. For multiple standards keep shared decisions once and compare differing values in named columns. Mark the applicable standard beside the work ID and record any journey overrides beside it, for example `D1-ayse — T (Y3 → H)`. Preserve project-specific choices.
- **Yapılacak işler** — Give each item a stable ID, short name, observable acceptance criterion and status. Link the name to the item plan only if one exists.
- **Çalışma sırası** — Give simultaneous work the same order number. Put mandatory refactors directly in sequence as `R<n>` rows. Include the exact trigger and covered items or journeys in the prerequisite. For dynamic slices define the trigger up front and assign each slice before dispatch.
  - Cover intermediate steps, shared ranges and the tail after the last group. The planner keeps the base, owners, affected files, full checklist, tests and evidence in the linked plan or refactor brief.
  - The planner records the branch and worktree location in the item plan or brief. If no supporting file exists, keep essential execution details in short bullets beneath the table.
- **Birleştirme kuralları** — For parallel work list the common base, shared boundaries, merge owner and order, conflict policy and combined tests. Resolve a pending base to its actual commit before dispatch.
- **Changes** — When sources, scope, standards or ordering change, the planner revisits affected evidence and refreshes affected plans and briefs. Leave cleanup of completed rows to the authorized owner after integration, required readings and all covering refactors. Preserve pending prerequisites and standing choices.

````markdown
# <Konu>

**Hedef dal** `<dal>`

**Geliştirme dili** <dil>

## Kaynaklar

| Kaynak | Erişim | Konum |
|---|---|---|
| Kodlama ilkeleri | <yöntem> | <konum> |
| Yazılım kaygıları | <yöntem> | <konum> |
| <Dil> ilkeleri | <yöntem> | <konum> |

## Geliştirme standartları

| Karar | Seçim |
|---|---|
| Yolculuk biçimi | <seçilen biçim> |
| Geliştirme modeli | <model> |
| Ajan kullanımı | <devir kuralı> |
| Bağlam sınırı | <geçerliyse eşik ve devir koşulu> |
| Kaynak sınırları | <gerekiyorsa seçilen düzen, yedek seçenek ve geçiş koşulu> |
| Çalışma düzeni | <düzen> |
| Çatışma çözümü | <seçilen yöntem> |
| Refactoring | <zaman veya planlanan noktalar> |
| Green denetimi | Etkilenen testler ve <Red öncesinden itibaren değişiklikleri denetleyen komut> |
| Refactor denetimi | <kapsamdaki birimleri doğrulayan komut ve taban> |
| Belgesiz okuma | <zaman> |
| Final | <zaman, sorumlu, kapsam ve komut veya karar durumu> |
| Mutation testing | <zaman, sorumlu, kapsam ve komut veya karar durumu> |

## Yapılacak işler

| İş | Kabul koşulu | Durum |
|---|---|---|
| `D1-<git-kullanıcı-adı>` — <iş adı> | <koşul ve gözlenebilir sonuç> | Bekliyor |

## Çalışma sırası

| Sıra | İş | Worktree | Ön koşul |
|---|---|---|---|
| 1 | `D1-<git-kullanıcı-adı>` | `<yer>` | <ön koşul> |
| 2 | R1 — <refactor kapsamı> | `<yer>` | `D1-<git-kullanıcı-adı>` doğrulandı |

## Birleştirme kuralları

- <Ortak taban ve değişiklik sınırları>
- <Birleştirme sorumlusu ve sıra>
- <Çatışmada korunacak davranış ve karar dayanağı>
- <Birleşik testler ve denetim>
````

## Plan, then stop

---

**Reuse current research, present the plan and stop for approval. Planning never starts implementation or dispatches development work.**

- For standalone onboarding or harness configuration use `/development-setup`. For a decision record alone use `/decision`. When planning, reuse their confirmed choices and flag stale evidence. Neither skill is a prerequisite. Keep settings and implementation unchanged during planning.
- Follow the project's decision guide when available. Reuse existing decisions from the conversation and project instructions. Ask only about missing choices that affect the work.
- Write the requested plan files. When the project or user keeps decisions in `AGENTS.md` or the conversation, use that context and present the summary in the response. Do not create a duplicate decision file or edit `AGENTS.md` unasked.
- Run the **plan review** before approval. Show findings, apply accepted revisions and identify open questions that block an item.
- Report the plan locations or inline summary. Leave production and test code unchanged.

## docs/plans/D<n>-<git-username>.md

---

**Each item's plan has a test boundary, small journeys and a finish.**

- **Constraints:** For each material constraint affected by the item, use a short label and verified concern reference (bank and node ID when available). Identify the component that enforces it, the invalid action it prevents or rejects and the evidence that would expose a regression. Reuse existing protection where sufficient. Omit the section when none apply.
- **Placement:** Keep this mapping in the item plan, including a short plan. With `Az` or inline work carry it in the assigned slice or inline item. Never move it into the project's decision file or its inline summary. Link each applicable row to the journey that verifies it, including a combined check for a cross-branch constraint.
- **Risks** — Include only credible failure, concurrency, data integrity and resource risks. Tie each to the relevant journey, observable outcome and verification. Revisit new entry points and recovery paths in the covering refactor. Where mutation runs are due, name a plausible defect and the test expected to expose it.
- **Test boundary:** The public interface the tests drive. What it catches, what it leaves to other tests and which existing test to copy.
- **Small journey:** Group behavior according to the selected format. Link Red and Green to the required refactor point. Order journeys so each builds on the last.
- **Format:** Adapt the full template below to the selected journey format. Omit unused fields and sections.
- **Red:** State the test, setup, expected result, reason for failure and applicable principle. Choose a reachable case that separates the intended behavior from a plausible mistake. Check that the producer can supply the decisive input. When the type system already excludes an invalid state, verify that guarantee and test the raw input boundary if relevant. For a planned passing boundary test, document the protected behavior and verify the test-only change.
- **Green:** Describe the approved behavior and design, relevant source rules and the test/check loop. Identify the owner of each affected decision and what its callers must still be able to distinguish. Keep the loop in every format.
- **Log:** When the behavior must leave a log, name the event, its level by the project's convention, its fields and the test that checks it. Otherwise write no log line.
- **Refactor:** Link each journey to its planned point. With deferred refactoring keep Red and Green (including the check) in the journey. Write one checklist per point covering both production code and tests. Include applicable source locations and identify which defects the tests must still expose. For shared points link each item to that same checklist. Include the full checklist even if the journey format is brief.
- **Criteria:** Record evidence and a checkbox for each criterion. Verify the expected Red failure, planned behavior, passing tests and error-free check within Green. Check rule consistency across production code, tests and documented concerns at refactor.
- **Return:** If refactor broke a test, fix or revert and go back to green. If it needs new behavior, open a new journey that starts with red.
- **Finish:** The item's tests and the dependents' tests pass, the full branch range and any extra checks due at closure are verified, the project concerns are reconciled with the available evidence and all refactor points have evidence.
- **Family names:** Use the family’s actual skill names and test forms. Use project instructions for commands. Include the base, coverage, success criteria and warning policy in each assigned brief. Resolve missing required checks before dispatch.

````markdown
# `D<n>-<git-username>` — <davranış>

**Kabul koşulu** <denenebilir davranış>

**Ön koşul** <varsa bağımlılık>

**Kaygı** <sorumluluk ve varsa kaynak konumu>

**Dayanak** <mevcut plan ve bulgu bağlantıları>

## Kısıtlar ve korunma yöntemleri

| Kısıt ve kaynak | Nerede ve nasıl korunacak? | Doğrulama |
|---|---|---|
| <kısa ad ve kaygı kaynağı> | <sorumlu bileşen ve önlediği ihlal> | <ilgili adım, test veya otomatik kontrol ve beklenen sonuç> |

## Test sınırı

Davranışı `<tür.metot>` üzerinden sına.

- **Yakalar:** <...>
- **Yakalamaz:** <...; hangi testlerde kalır?>
- **Örnek alınacak test:** <...>

## Küçük yolculuklar

Her yolculukta Red ve Green uygulanır. Refactor, planda belirtilen noktada yapılır.

### Y1 · <davranış>

**Red** `<test>`

- **Test adı:** <ailenin test biçiminde davranış cümlesi>
- **Kurulum:** <FIRST ilkelerine göre gerekli test verisi ve izolasyon>
- **Beklenen:** <...>
- **Ayırt edici örnek** — <yanlış bir çözümün geçeceği durum ve onu ele veren gözlenebilir fark>
- **Kırılma nedeni:** <bugün neden kırılır?>
- **Kural** <ilke ve varsa kaynak konumu>

**Green** <onaylanan davranış ve tasarım>

- **Korunacak güvence** — <kararın sahibi, sonucu kullanan taraf ve arada korunması gereken bilgi>
- <dile özgü ilkenin uygulanışı ve varsa kaynak konumu>
- Testleri ve `<Red öncesi tabandan itibaren değişiklikleri denetleyen proje komutu>` komutunu çalıştır. Hataları giderip ikisini de tekrarla. Testler geçip denetim hatasız bitince Green commit’ini oluştur.
- **Log:** <olay, seviye, alanlar ve testi; log gerekmiyorsa bu satır yazılmaz>

**Refactor** <planlanan noktanın kimliği veya bağlantısı>

| Ölçüt | Kanıt | Tamam |
|---|---|---|
| **Red** `<test>` beklenen nedenle kırıldı | Test çıktısı ve Red commit’i veya doğrulanan yama | [ ] |
| **Green** Planlanan davranış gerçekleşti, testler geçti ve denetim hata vermedi | Test ve denetim çıktıları, Green commit’i | [ ] |
| **Denetim** Green içinde uyarılar düzeltildi ya da gerekçeleri kaydedildi | `<Red öncesi tabandan itibaren değişiklikleri denetleyen proje komutu>` çıktısı | [ ] |

**Sonraki adım** <çalışma sırasındaki yolculuk, devir veya refactor noktası>

## Refactor

| Nokta | Tetikleyen adım | Kapsam | Taban | Sorumlu |
|---|---|---|---|---|
| `R<n>` | <son ön koşul> | <iş ve yolculuk kimlikleri> | <değişiklik öncesi commit> | <atanan rol> |

Kapsamdaki tüm yolculuklar için üretim kodunu ve testleri aynı noktada değerlendir. İkisini ayrı ayrı düzenle. Her değişiklikten sonra testleri çalıştır. Değişiklik gerekmiyorsa gerekçesini kaydet.

| Ölçüt | Kanıt | Tamam |
|---|---|---|
| Değişken adları amacı, birimleri ve kullanılan kavramı açıklıyor. | <ilke ve ilgili kod> | [ ] |
| Fonksiyonlar tek iş yapıyor. Girdileri ve etkileri açık. | <ilke ve ilgili kod> | [ ] |
| Her tür tek bir kaygıyı karşılıyor. | <sorumluluk tarifi ve alanları kullanan metotlar> | [ ] |
| Bağımlılık yönü ve çağıranların güvendiği sözleşmeler korunuyor. | <üreticiden tüketiciye izlenen yol, sorgulanan varsayım ve kanıt> | [ ] |
| Kod kokuları ve karmaşıklık, değişen davranış yolları üzerinden değerlendirildi. | <somut etki, varsa proje ölçümü ve değişiklik kararı> | [ ] |
| İş kuralı tek yerde tanımlı. Değişen yollar ilgili kısıtları koruyor. | <koruma noktası ve doğrulama sonucu> | [ ] |
| Loglar projenin seviye, içerik ve gizlilik kurallarına uyuyor. | <log testi veya kapsam dışı olma gerekçesi> | [ ] |
| Testler FIRST ilkelerine uyuyor. Senaryo, veriler ve beklenen sonuç açık. | <kurulum, bağımlılıklar, kaynak temizliği ve çalıştırma sonuçları> | [ ] |
| Testlerin hataları yakalama gücü korundu. | <önceki senaryo ve doğrulamaların karşılıkları, varsa testlerin kaçırdığı somut hata> | [ ] |
| Kapsamdaki testler ve değişen birimlerin denetimi geçti. | <taban, komutlar, çıktılar ve uyarı kararları> | [ ] |

Bir test kırılırsa değişikliği düzelt veya geri al ve yeniden doğrula. Yeni davranış için ayrı bir Red adımı planla.

## Bitiş

`D<n>-<git-username>` işi, testler davranışı anlattığında ve son kontroller geçtiğinde biter.

- [ ] Yolculukların testleri geçiyor; etkilenen bileşenlerin testleri de koşuldu.
- [ ] Dalın başlangıcından itibaren etkilenen tüm birimler doğrulandı.
- [ ] Kapanışta yapılması kararlaştırılan ek kontroller varsa sonuçları doğrulandı.
- [ ] Belgesiz okuma standardın dediği zamanda yapıldı; bulduğu eksikler kapandı.
- [ ] Varsa kaygı kaynağı doğrulandı ve gereken güncelleme veya öneri kaydedildi.
- [ ] Refactor standardın dediği yerde yapıldı; ölçütleri işaretli.
- [ ] Gereken birleştirmeler ve bağımlılıklar doğrulandı. Artık gerekmeyen kayıtlar kapanışta kaldırılabilir.

````

## Prepare an assigned brief

Use one self-contained brief per assignment. Fill the common fields below from the approved plan and copy only the assigned steps, criteria and rules. Remove irrelevant rows. Update affected briefs with the plan. The agent needs no other planning document.

| Assignment | First line and contents |
|---|---|
| Journey | `/<developer> D<n>-<git-username> · Y<m> — <behavior>`. Copy the test boundary, affected types, assigned steps and criteria. |
| Slice | `/<developer> D<n>-<git-username> · dilim <k> — <behavior>`. Use the approved acceptance sentence, known facts, earlier changes and exclusions. Prepare it just before dispatch. |
| Parallel Red and Green | Start Red with `/<red-developer>` and Green with `/<green-developer>`, using separate `-red.md` and `-green.md` suffixes before dispatch. Retain the full journey or slice ID. Red stops after failure evidence. Green receives the verified test commit or, if a hook blocked it, the patch and failure evidence on the same base. |
| Refactor | Use the shared **Refactor brief** below in place of the development template. Include the covered IDs, domain intent, change range, any non-negotiable constraints and selected read-only sources. Omit Red, Green and preconceived design assumptions. |

Use actual skill names and project commands. Write the assigned brief in English, translating the following project-language prompts. The orchestrator commits saved briefs before dispatch. Leave any missing authorization unset. A brief cannot grant permission to push on its own.

````markdown
/<atanan skill> <iş ve adım kimliği> — <davranış>

**Görev** <yalnızca atanan rol, kapsam ve durulacak nokta>

Plan ve karar dosyalarını veya dış kaynakları açma. Gerekli kanıt okuma sınırının dışındaysa hangi bağlantıyı doğrulayamadığını görev sahibine bildir.

- **Çalışma alanı** <worktree, dal, taban commit’i ve varsa push kararı>
- **Okuma kapsamı** <davranışı izlemek için ilgili proje kodu, çağıranlar, bağımlılıklar ve testler, varsa açık sınırlar>
- **Yazma kapsamı** <yalnız atanmış dosyalar veya semboller, salt okunur incelemede hiçbir dosya>
- **Kabul koşulu** <gözlenebilir sonuç, bilinenler ve kapsam dışı işler>
- **Test sınırı** <arayüz, ilgili testler, değişen türler ve sorumlulukları>
- **İlkeler** <uygulanacak kurallar, kaygılar ve doğrulanmış kaynaklar>
- **Kısıt** <bu görevde önlenecek ihlal, koruma noktası ve beklenen kanıt>
- **Doğrulama** <komutlar, kapsam, başarı ölçütü ve uyarı kuralı>
- **Red** <ayırt edici örnek, beklenen kırılma veya onaylı sınır testi istisnası>
- **Green** <Red devri, onaylı tasarım ve korunan güvence>. Hataları giderip testleri ve denetimi aynı kod üzerinde tekrarla. İkisi de geçince commit oluştur.
- **Refactor** <atanmışsa tetikleyici, kapsam ve kontrol listesi, aksi hâlde bekleyen noktanın kimliği>
- **Devir** <doğrulanacak ölçütler, beklenen çıktı ve sonraki sorumlu>

Her ölçütün sonucunu, kanıtını, doğrulanan sürümü, commit’leri ve açık kalanları bildir. Ortak planı güncelleme.
````

## Brief development and verification agents

---

**A brief supplies the task and its limits. The skill supplies the method.**

- **Standard:** Use the defaults below unless the user or project supplied role-specific instructions. Keep the details in the assigned brief.
- **Language:** Write sub-agent prompts, follow-ups and handoffs in English. Keep user communication and project documents in the project's language.
- **Carries:** The task, permitted reads and writes, relevant checklist and report form. For development and refactor include the full work IDs, branch, base, ownership, handoff, verified project checks and success criteria.
- **Constraints:** Supply the applicable rule and its verified basis inline. Give Red the observable outcome and a case that distinguishes it, Green the approved owner and the guarantee to preserve. A scoped refactor agent may consult read-only project sources or `kb` banks listed in its brief, while remaining blind to plans and decision files. Other scoped agents need no bank access. Keep the independent reader blind to the plan.
- **Read scope** — Allow developers and refactorers to follow the affected behavior through relevant project code and tests, including callers and dependencies. Honor explicit limits. Blind readers receive only tests and the code they reach. Never mention or reference external plan, decision or research paths inside a scoped developer, refactor or blind-reader brief.
- **Write scope** — Name the files or symbols the assignee may change. Reading a dependency grants no edit rights. Give read-only reviewers no write assignment.
- **Skills:** An agent that can run the skill starts with its slash command; otherwise the brief carries the sections it applies, never the skill's path. For test writing or test refactoring include the assigned skill’s FIRST section once when supplying those sections inline.

| Ajan | İstem ne taşır | Ajan neyi okur | Rapor |
|---|---|---|---|
| Geliştirici | Yolculuğun tamamı, test sınırı, dokunulan türler, ek kurallar; plansız işte dilimin kabul cümlesi, bilinenler, kapsam dışı | İzin verilen kapsamda davranışın geçtiği kod ve testler | Her ölçüt satırı ya da kabul kanıtıyla, commit'ler, kalanlar |
| Paralel Red | `/<red-developer>`; test sınırı, ortak taban, kabul koşulu | Ayrı worktree’de testler ve başlangıç kodu | Beklenen kırılma, taban ve test commit’i veya doğrulanmış yama |
| Paralel Green | `/<green-developer>`; tasarım, yazılacak kod, Red devri ve denetim döngüsü | Ayrı worktree’de üretim kodu, devirde doğrulanan testler | Birleşik test ve denetim kanıtı, Green commit’i |
| Refactor | Domain amacı, değişiklik aralığı, varsa kabul kısıtları ve salt okunur kaynaklar, doğrulama | Davranışla ilgili proje kodu, testler ve brief’teki salt okunur kaynaklar | Her ölçütün kanıtı, yapılan değişiklikler, ayrı ele alınacak bulgular ve kalan riskler |
| Belgesiz okuma | Görev ve test okunurluğu kontrol listesi | Testler ve ulaştıkları kod; proje karar dosyası ve docs/plans/ yok | Okuduğu davranış |

### Refactor brief

Use this short, unbiased outline for a scoped refactor, including an inline assignment. State the domain intent, the change range and any non-negotiable constraints without prescribing the code trace or design assumptions—let the refactoring skill discover the code paths, evaluate smells and report findings independently. Include read-only project sources (such as `kb` banks) when selected. Omit optional fields that do not apply. For an implementation pass after an audit, add only the accepted findings assigned to that worker.

````markdown
/<refactoring skill> <point> — <covered work IDs>

- **Intent** — <what this change is meant to accomplish in the domain>
- **Changes** — <base..tip range and touched units, audit or edit mode, branch and worktree>
- **Constraints** — <optional: non-negotiable acceptance criteria or invariants to preserve>
- **Sources** — <optional: read-only project sources or `kb` banks, e.g. coding principles, language rules, software concerns>
- **Scope** — <read scope (related code and tests); write scope (assigned files/symbols, or none for audit)>
- **Verification** — <verified test and check commands, scope and warning policy>
````

**Rust evidence** — Check public contracts, ownership, borrowing, visibility and error handling against the affected types and their tests. Cite the project's selected Rust guidance when available.
