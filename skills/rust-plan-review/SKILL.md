---
name: rust-plan-review
description: Review a Rust plan with independent reviewers. Verify project sources, worktree integration, acceptance tests and refactor coverage without editing files. Use when rust-planner completes a plan or on request.
---

# Review a Rust plan

Review the plan, not the code: a weak name, a function with two jobs or a rule in the wrong type is cheapest to fix before any code exists. Change no file; `rust-planner` applies the findings the user accepts.

## Rust family

---

**Role names in this skill stand for these Rust skills, commands and conventions.**

| Role | Rust |
|---|---|
| Research skill | `rust-thinking-before-coding` |
| Planner | `rust-planner` |
| Plan review | `rust-plan-review` |
| Refactoring skill | `rust-refactoring` |
| Developer | `rust-developer` |
| Orchestrator | `rust-orchestrator` |
| Next-step skill | `rust-next-step` |
| Change check | `rust-check` |
| Final check | `rust-final` |
| Types | Structs, enums and traits, with their `impl` blocks |
| Test | A `#[test]` function whose snake_case English name states the behavior; unit tests sit in the module's `#[cfg(test)] mod tests`, tests through the public API under `tests/` |
| Source reference | `src/file.rs:42` |
| Build | Cargo |

- **Change check (`rust-check`):** A local command that checks only the Rust code changed since `HEAD`, or since a given commit with `--since`, so old debt stays out of the way. It runs rustfmt and Clippy with Clean Code thresholds (function length, argument count, flag arguments, panics, printing, ignored results, wildcard imports). `--class` widens it to the whole changed files.
- **Final check (`rust-final`):** Runs once when the work ends, over everything changed since the branch's merge base, committed or not. It runs the whole test suite, then cargo-mutants, which finds code the tests do not really check. Surviving mutants are warnings. Execution or test failures exit 2. A change to tests alone mutates nothing. It needs Cargo and cargo-mutants and leaves `Cargo.toml` untouched. When the branch did not start from the default branch, run `rust-final <base>`.
- **Missing command:** When a command is not installed, explain what it does and ask the user which checks take its place.
- **Law of Demeter:** The `law-of-demeter` CLI reads only Java; check envy and navigation by hand.

## Project sources

---

**Apply Clean Code principles in every project. Let the user and the project identify the sources.**

- Use names that reveal intent, focused responsibilities and explicit boundaries. Keep related behavior together, dependencies visible and tests readable.
- Resolve each topic independently from the current conversation, applicable `AGENTS.md` and any existing `decision.md` (including `docs/decision.md`). Respect explicit task choices and the scope of project rules. Ask about an unresolved conflict only if it affects the decision.
- A decision file, external reference and knowledge bank are all optional. Never create a file just to discover sources. With no specified source, use the code, tests and these principles. Distinguish observations from inferences and state any consequential gaps.
- If a selected source is unavailable, report the gap. Continue independent work without inventing a replacement, citation or bank alias.

**Verify only the selected references.**

- **Markdown or URL** — Read the relevant section and linked definitions. Cite the actual path or URL, heading and revision where relevant. Follow incoming references to assess impact.
- **Knowledge bank** — Only for a selected `kb` source, use `kb "<bank>" search "<topic>"` and `kb "<bank>" show <id>`. Read the node's Markdown under `${XDG_DATA_HOME:-$HOME/.local/share}/knowledge-bank/<bank>/` for the rule. Cite the bank and node ID.
  - For project concerns use `dependents <id>`. Check `stale` when the bank tracks code. Verify affected paths and tests against the working revision.
- **Handoff** — The main agent passes relevant rules, boundaries and verified locations in each scoped brief. A developer or refactor agent with such a brief uses it alone. The orchestrator rechecks relevant evidence at integration.
- **Closure** — Update only a designated writable project concerns source. Verify Markdown links or edit the bank node and run `kb "<bank>" render` if configured. For read-only sources, report proposed updates. Leave reference material unchanged.

## Write for the reader

---

**Write project documents and agent briefs in plain Markdown. Read and verify the Markdown directly, without rendering or exporting HTML.**

- Start decision summaries, research notes and item plans with a single `#` title. Put any summary in the body. Keep the required slash command first in agent briefs.
- Omit YAML front matter, renderer-specific directives and embedded HTML. Use ordinary headings, links, lists, tables and fenced code blocks.
- Use concise Turkish. Explain an unfamiliar identifier beside its first use. Preserve commands, conditions, exceptions, evidence and order.
- Use a short heading for a group of related decisions. Put single facts on their own lines with bold labels. Keep all content visible without collapsible sections.
- Use a narrow table when rows share the same fields. Use bullets for independent rules and numbers for ordered actions. Keep each condition with its action.
- State a decision once. Link long reasoning, validation evidence and agent instructions from the relevant step. Omit unused sections and empty placeholders.
- Check that the document still conveys every applicable requirement.

## Execution standards

---

**Use the approved plan in the conversation, project instructions or decision file. A scoped agent follows its brief.**

- Read `Geliştirme standartları` as decision/value pairs. For multiple choices, match the standard beside the item in `Yapılacak işler` and apply any journey override first. Carry forward existing choices when adapting an older plan.
- Match the item's ID in `Çalışma sırası` with its detailed plan or brief. Read shared constraints in `Birleştirme kuralları`. Distinguish worktree scheduling, development model, agent reuse and refactoring.

**Keep work items distinct.**

- Match the entire `D<n>-<git-username>` ID exactly across the plan, dependencies, work order, refactor coverage, briefs, reports and handoffs. Keep it stable when the assignee changes. Include the full ID in new item-specific branch and worktree names.
- Treat the username as part of the ID even when it contains hyphens. An unqualified number is ambiguous when several people have used it. Resolve the full ID before acting. Preserve older IDs as recorded.
- On completion remove only the exact item's rows and associated files. Never delete by number or filename prefix. Retain shared refactor briefs until all covered work is verified.

**Worktrees and integration**

- With `sıralı`, process one item at a time. With `paralel worktree`, start ready items of the same order in separate worktrees from a recorded common target commit.
- Record prerequisites, branches, paths, file or symbol ownership, shared contracts, merge order, combined tests and relevant concerns. Sequence dependent edits. Assign an integration owner for independent changes to a shared file.
- Apply one conflict policy per group. With `dur ve bildir`, pause on conflict. With `orkestratör çözer`, reconcile the changes using the approved plan, tests and software concerns. Preserve the pause policy for older plans without a choice.
- During orchestration only the orchestrator updates shared plan state.

**Development and handoff**

- For `Ardışık Red ve Green` the same agent performs both steps. Follow `Ajan kullanımı` for subsequent journeys.
  - Use one agent per item or per journey when selected.
  - For context-based reuse, continue until the chosen `Bağlam sınırı`. If usage is unavailable, agree on an observable handoff point.
  - Give the next agent a fresh brief with the branch, base, last verified commit, test and check evidence, open warnings, pending refactors and next step.
- For `Paralel Red ve Green`, start two agents in separate worktrees at the same journey base. Include role, ownership and handoff in each brief.
  1. Red writes tests and proves the expected failure against unchanged production code. Green may draft production code concurrently in isolation.
  2. Apply the draft to verified Red in the item worktree. Preserve Red before Green. If a hook prevents a Red commit, keep the failing test patch and output.
  3. The Green agent verifies the combined work inside Green. Apply the selected conflict policy if needed. The orchestrator verifies the result before advancing.

**Green includes the check loop for every journey and slice.**

1. Implement the approved behavior and design using Clean Code.
2. Run affected tests and the change check with `--since <journey base>` from the commit before Red. Inspect warning logs and fix or justify warnings.
3. Fix failures and repeat both on the same revision until tests pass and the check has no errors. A tool failure is not a pass. Only then commit Green.

**Refactoring is mandatory.**

- Map every journey or slice to a refactor point during planning. Use journey, item or group ends, or exact `R<n>` steps in `Çalışma sırası`. A point can fall within an item or span items.
- Record its trigger, covered range, pre-change base, worktree and checklist evidence. For a cross-branch range integrate all covered changes first and use their common pre-change base.
- Pause the affected sequence at each point. Apply the full checklist, run covered tests and verify `--class --since <base>`. Record the result even when no edit was needed. Never close work with an uncovered or pending refactor.

## Read the plan

---

**Read the plan in its supplied form, including inline decisions, available research, item plans, briefs and referenced code.**

## Announce the review

---

**Before starting, say how many agents review and which lens each takes.**

| Lens | Looks at | Rules |
|---|---|---|
| Names and tests | Test names in the family's form, new type, function and field names, the test boundary | The **refactoring skill**'s Variable section; the selected naming and test principles |
| Functions | Planned functions: one thing, arguments, level of abstraction, command or query, errors | The **refactoring skill**'s Function section |
| Types and language rules | Each changed type: its 25-word description, one software concern, cohesion; construction, access, immutability and composition | The **refactoring skill**'s Type section and the family's additions; selected language guidance when available |
| Logic and logging | One decision per rule, boundaries treated alike, the plan's log lines | The **refactoring skill**'s Logic and Logging sections |
| Plan consistency (main agent) | Trace acceptance criteria, evidence, standards and integration across all work items | Planner's template and execution standards |

- **Sources:** Check that each claim follows from code, tests, explicit decisions or verified references. Check that each brief carries the applicable constraints. A missing optional file or bank alone is no finding.
- **Item IDs:** For new work verify the Git username suffix, unique full IDs and matching file paths. Trace references by exact ID. Equal numbers for different owners are valid. Flag duplicate full IDs, ambiguous dependencies and mismatched briefs.
- **Journeys:** Check every acceptance condition has a test, Red has a reason, Green includes the test/check loop, and briefs match their format and role. For parallel Red/Green verify isolation, common base and Red evidence before integration. For context reuse verify the handoff rule.
- **Refactor coverage:** Trace every journey and slice to a mandatory point, including any tail after the last explicit trigger. Check the base, full checklist, evidence, branch availability and reading order. Reject an early reading or premature cleanup.
- **Parallel plan:** Check prerequisites, shared contracts, distinct worktrees and write ownership, ordered merges, a consistent group conflict policy, concern references and tests covering both sides. Flag dependent edits scheduled concurrently and unowned overlap. Independent edits in a shared file require an explicit integration owner.

- **Size:** A plan with one or two items gets two agents: names, tests and functions; types, logic and logging. Three or more items get four agents, one per lens. When one lens has too much to read, split it further by item.
- **Runner:** Use the agents the user chose for this work. When none is set, ask: Claude Code sub-agents, DSH sessions through dsh-bridge, Paseo agents or another style.

## Brief each reviewer

---

**Each reviewer works alone, through its own lens only.**

- **Give:** As the `Plan inceleme` row says: the plan files, the code paths the plan names, its lens and the checklist sections it applies, copied into the brief, never a skill's path.
- **Withhold:** The planner's reasoning and the other reviewers' findings, so each review stays independent.
- **Ask for each finding:** Its place in the plan (`D2-ayse · Y1 · Red`), its level, the rule and supporting evidence, why it matters and the proposed change.
- **Evidence:** Support each finding with a principle and concrete evidence.
- **Format:** Review the selected journey format in `Geliştirme standartları`. Check the summary is scannable and preserves decisions, exceptions and order. An item without a plan file is reviewed by its acceptance sentence and order.

## Merge the findings

---

**Check every finding yourself before it reaches the user; a report is not proof.**

- Merge duplicates and keep the clearest wording.
- Drop a finding whose place is not in the plan or whose rule the evidence does not support; say why it was dropped.
- Order by the cost of missing it: wrong behavior and misplaced rules first, then structure, then names.

## Report

---

**Show the findings with the plan, then stop.**

| Place | Level | Finding | Rule | Proposed change |
|---|---|---|---|---|

- Say how many findings each reviewer gave and how many were dropped.
- The user picks the findings to accept; the **planner** applies them and the plan goes to approval.

## Brief an agent

---

**A brief carries the whole task; the agent never reads a skill or a plan file to learn it.**

- **Standard:** Use the defaults below unless the user or project supplied role-specific instructions. Keep the details in the assigned brief.
- **Carries:** The task, permitted reads and writes, relevant checklist and report form. For development and refactor include the full work item IDs, applicable rules, any verified source locations, branch, base, ownership, role and handoff. Keep the independent reader blind to the plan.
- **Reads:** Only what the work itself reads: the files in its scope. The plan goes only to an agent whose work is the plan.
- **Skills:** An agent that can run the skill starts with its slash command; otherwise the brief carries the sections it applies, never the skill's path.

| Ajan | İstem ne taşır | Ajan neyi okur | Rapor |
|---|---|---|---|
| Geliştirici | Yolculuğun tamamı, test sınırı, dokunulan türler, ek kurallar; plansız işte dilimin kabul cümlesi, bilinenler, kapsam dışı | İstemdeki dosyalar ve onların doğrudan kullandığı türler | Her ölçüt satırı ya da kabul kanıtıyla, commit'ler, kalanlar |
| Paralel Red | Test sınırı, ortak taban, kabul koşulu | Ayrı worktree’de testler ve başlangıç kodu | Beklenen kırılma, taban ve test commit’i |
| Paralel Green | Tasarım, yazılacak kod, Red devri ve denetim döngüsü | Ayrı worktree’de üretim kodu, devirde doğrulanan testler | Birleşik test ve denetim kanıtı, Green commit’i |
| Refactor | İlk satır refactoring skill'i; kapsam, ölçütler, ek kurallar | Kapsamdaki kod ve testleri | Her ölçüt satırı kanıtıyla, commit'ler, kalan uyarılar |
| Araştırma | Soru, alan, aranacaklar | O alanın dosyaları ya da kaynağı | Gözlem ve çıkarım ayrı, dosya ve satırıyla |
| Plan inceleme | Mercek ve kontrol listesi bölümleri | Plan, ilgili kod ve seçili kaynaklar | Yer, düzey, bulgu, kural, öneri |
| Belgesiz okuma | Görev ve test okunurluğu kontrol listesi | Testler ve ulaştıkları kod; `docs/decision.md` ve `docs/plans/` yok | Okuduğu davranış |

**Rust evidence** — Check public contracts, ownership, borrowing, visibility and error handling against the affected types and their tests. Cite the project's selected Rust guidance when available.
