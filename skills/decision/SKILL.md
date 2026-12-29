---
name: decision
description: Create, update or validate the project's decision file (default docs/decision.md) in place or inline. Use for decision records, development standards and work order consistency. Leave detailed planning and implementation to their owners.
---

# Maintain project decisions

## Manage a decision record

Identify the requested operation, scope and authoritative record. Read the project's decision guide and current record first. If several records disagree, trace their scope and references. Ask only when the unresolved difference changes the requested result.

- **Create** — Use confirmed choices and their sources. Check for an existing record before writing. Reuse it when it covers the same scope. Keep proposals and unanswered questions separate from approved choices.
- **Update** — Compare the requested change with the current value. Edit only the affected entries in place. Preserve unrelated choices, overrides, status, links and history. Follow the existing convention for superseded choices and their rationale. Check for concurrent edits before saving. Report an unchanged result when the request already holds.
- **Validate** — Keep validation read-only. Check the record against the governing instructions, approved choices and referenced evidence. Report contradictions, stale references and missing essentials with location, impact and proposed correction. Distinguish unverified information from a confirmed error.

After a write, reread the result, review the diff against the request and repeat validation. Report the record location, changes or findings, unresolved choices and any downstream work that needs review. A recorded choice alone grants no authority to execute it.

## Apply the project format

- Use the existing location or approved inline record. Create a file only when requested or required by the project. Leave `AGENTS.md` unchanged unless explicitly asked to edit it. Keep the project's language and layout when updating an existing record.
- Check the target branch and language, chosen sources, applicable standard for each item and any overrides. Verify commands and coverage from project scripts or CI. Compare full IDs, acceptance criteria, prerequisites, ordering, refactor coverage and integration rules across existing links. Check for missing dependencies and cycles.
- With no planned work, keep the standing choices alone. Never invent an item to fill the example. Flag any affected plans and briefs for the planner. Stop at the decision record. Leave code, tool settings, plans, briefs and dispatch untouched.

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
- Update plans in place (via `plan-formatter` when formatting approved changes). Preserve item IDs and never reuse them. Keep evidence tied to the revision it verified.
- Check the Markdown links, work IDs and references between the summary, plans and briefs.

## Decision summary

---

**Record the actual choices only. Adapt this example to the existing conventions for a file or an inline plan.**

- **Kaynaklar** — List the selected source for each topic and its actual location. Include scope, priority or write access only when relevant. The planner keeps detailed citations in the research or item plan. If there are no selected references, omit this section.
- **Geliştirme standartları** — Use a two-column table for one standard. For multiple standards keep shared decisions once and compare differing values in named columns. Mark the applicable standard beside the work ID and record any journey overrides beside it, for example `D1-ayse — T (Y3 → H)`. Preserve project-specific choices.
- **Yapılacak işler** — Give each item a stable ID, short name, observable acceptance criterion and status. Link the name to the item plan only if one exists.
- **Çalışma sırası** — Give simultaneous work the same order number. Put mandatory refactors directly in sequence as `R<n>` rows. Include the exact trigger and covered items or journeys in the prerequisite. For dynamic slices define the trigger up front and assign each slice before dispatch.
  - Cover intermediate steps, shared ranges and the tail after the last group. Keep the base, owners, affected files, full checklist, tests and evidence in the linked plan or refactor brief.
  - Record the branch and worktree location in the item plan or brief. If no supporting file exists, keep essential execution details in short bullets beneath the table.
- **Birleştirme kuralları** — For parallel work list the common base, shared boundaries, merge owner and order, conflict policy and combined tests. Resolve a pending base to its actual commit before dispatch.
- **Changes** — When sources, scope, standards or ordering change, the planner revisits affected evidence and `plan-formatter` (or the authorized owner) refreshes affected plans and briefs. Leave cleanup of completed rows to the authorized owner after integration, required readings and all covering refactors. Preserve pending prerequisites and standing choices.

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
