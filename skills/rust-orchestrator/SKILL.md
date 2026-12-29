---
name: rust-orchestrator
description: Coordinate a Rust change from approved plan through verification and merge. Follow the selected worktree and conflict policy and project sources. Use when the user invokes rust-orchestrator.
---

# Orchestrate a Rust change

Delegate feature development. Own integration and edit code only to reconcile merges under the selected policy.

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

## Identify the next unresolved step

Use the current request, applicable project instructions, approved inline or file plan, reports and repository state. Match each full work ID, branch, worktree, tested revision and range. A commit title or a remaining file alone cannot prove a step passed. Follow explicit corrections and clarify material conflicts.

| Evidence for this scope | Next responsibility |
|---|---|
| No approved scope for the requested change | The planner reuses current research, requests review and waits for approval. A reviewed plan still awaiting approval needs only the user's decision. |
| Approved free-form plan needs repository decision, item plan or brief files | `plan-formatter` renders the approved plan into templates without inventing decisions, then stops. |
| Unfinished merge or unverified combined changes | The orchestrator resumes integration under the agreed conflict policy. |
| A journey has no covering refactor | The planner restores coverage before affected work can close. |
| A refactor point is due, including a group or final range | For a shared range the orchestrator integrates outstanding prerequisites. The assigned owner applies the refactoring checklist to the entire range before covered work continues. |
| A scheduled independent reading is due on verified refactored code | The owner arranges the reading before closing the affected work. |
| A planned passing boundary test needs no implementation | The developer verifies the test-only change and follows the planned sequence. |
| A ready journey has no verified Red | The developer (or Red developer for an isolated parallel step) proves the expected failure on the recorded base. |
| A verified Red exists, including a preserved patch after a rejected commit | The developer (or Green developer for an isolated parallel step) completes Green with tests and the change check on the combined revision. |
| Implementation exists without current test and check evidence | The developer (or Green developer for an isolated parallel step) completes verification inside Green. |
| Verified Green or a completed refactor with more work planned | Follow the next ready step, respecting any due refactor and the agreed agent handoff. |
| An item is ready for integration | The orchestrator verifies both sides and merges in order. |
| Only completion work remains | The owner verifies outstanding checks, readings and closure conditions. When all hold, report completion. |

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

## Project verification

Use the approved checks from the conversation, applicable `AGENTS.md` or an existing decision file. Confirm their invocation, coverage and success criteria against the project's scripts, CI or tool documentation. A scoped agent uses only the verified instructions in its brief.

- **Change check** — Identify the project's way to check the affected code. Include committed and uncommitted work since the relevant base. If the tool cannot select that range, use a verified broader check or report the coverage gap. On structural move/rename branches (`git mv`), whole-file or `--no-renames` diff checks treat moved legacy code as newly written; verify changed lines and newly authored files on the move branch, and anchor whole-file refactors or mutation audits on a post-move base or the newly changed logic.
- **Final and mutation testing** — Respect existing requirements and the selected owner, trigger and scope for each. `Karar verilmedi` adds no schedule and cancels no requirement. If a combined command includes mutation testing, account for it before scheduling either. Clarify incompatible schedules before running it.
- **Evidence** — Record the check, base, tested tree, configuration, actual scope, result and warnings. Reuse results only for identical inputs and proven coverage. A suite already covered by a combined check needs no second run. A changed tree needs fresh evidence.
- **Gaps** — An empty comparison, missing tool, skipped check or failed invocation cannot establish success. Use an approved equivalent when available. Otherwise report the missing coverage and ask for the necessary choice before declaring a required check complete.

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

## Resume or plan

- Report the current step, evidence and intended action for each affected item. Resume approved work in its existing worktree. Retain the chosen runner, target branch, context threshold and per-item overrides. Ask only when a missing choice affects the next action.
- For a new or materially changed scope use the planner and review findings. Stop for approval before starting that work. Continue unaffected approved items. Keep the approved inline plan or commit the requested plan files on the target branch.

## Coordinate development

- Dispatch only ready work on the agreed base. Verify dependencies, shared contracts and ownership. Track each branch tip and agent separately. Reuse current plans and evidence. Refresh affected briefs through the planner when scope, decisions, sources or integration order change.
- Give each role its assigned brief using the selected runner. For an item without a plan file, prepare each slice from its acceptance sentence. Commit saved briefs before dispatch.
- Keep shared files and checkboxes under one owner. For parallel drafts confirm the Red failure against unchanged production code before the Green agent combines changes. Verify the result before advancing.

## Verify

---

**Verify the reported work before accepting it.**

- Match Red's failure to the planned reason. Check the `test` commit precedes `feat` or `fix` on the integrated history. For a boundary that already passes or a hook that forbids a failing commit, require the developer's recorded evidence for that exception.
- Confirm tests and the change check passed together inside Green on the submitted code. Match each affected constraint to its enforcement point and reported evidence. Verify the commands, revision, diff, warnings and criteria. Re-run missing, stale or inconsistent checks. Return gaps to the responsible agent. Record only verified rows. Commit them when tracking progress in plan files. For a slice use its acceptance sentence and brief.
- At the planned trigger refresh the **Refactor brief** against the verified revision with the domain intent, actual `base..tip` change range, any non-negotiable constraints, read-only project sources (`kb` banks if selected), read/write scope and verification commands. Avoid prescribing code traces or design assumptions. Give the assignee that brief and the **refactoring skill**.
- Reuse the current agent when allowed for narrow scope (`1–3` files). For `4+` files or multi-concern reviews, run two-stage refactoring: dispatch a read-only multi-lens audit partitioned across the relevant focused single-responsibility review skills (`naming-clean`, `smells-clean`, `errors-clean`, `solid-clean`, `demeter-clean`, `concurrency-clean`, `first-clean`, `constraints-clean`), slicing any configured deterministic sensor or static-check output to each matching lens before sign-off. Filter safe changes into disjoint file groups and dispatch parallel workers to apply them before combined verification, requiring explicit `FIX`/`JUSTIFY`/`0 found` dispositions rather than bare `"PASS"`. Record production and test findings together with the tested range, evidence of preserved defect detection and resulting revision. Arrange any reading due after that point.
- Check each branch from its starting commit before integration. For a cross-branch refactor, integrate verified Green work into the designated integration branch, then verify the refactored result before promotion. Keep all covered items open until then.
- When evidence challenges the plan, trace the disputed path and decide which work it affects. Supply missing context or narrow the assignment when access is limited. Keep behavior-preserving changes in refactor. Route a confirmed behavior gap to a separate Red step and a missing check for existing behavior to a boundary test. Keep affected criteria open until verified.
- A changed acceptance criterion or new requirement goes back to the **planner** for approval. Continue unaffected work.

## Merge

---

**The orchestrator integrates verified changes in the approved order and owns conflict resolution.**

1. Check the target tip, full item IDs and both branch bases against the order table. Keep both records when only the numbers match. If the same full ID refers to distinct work, pause that merge and reconcile the IDs and dependent paths before resuming. Protect unrelated edits. Integrate one branch at a time in the designated clean worktree. Keep the pre-merge tip, incoming commit and common ancestor. Use a pending merge or isolated integration branch so an unverified result cannot advance the target. For a cross-item refactor integrate into the planned worktree, complete the point, then resume any unfinished journeys from that verified revision.
2. For conflicts under `dur ve bildir`, report the paths and affected items and pause that merge. Under `orkestratör çözer`, inspect each conflicted path at the common ancestor and both tips, including renames and deletions. Compare the plans, acceptance tests and intended changes of both items with the applicable software concerns from the selected guidance and code. Check affected dependents and the selected coding and language rules.
3. Resolve only the integration edits needed to preserve both approved behaviors and their boundaries. Never select a whole side blindly, drop a test, weaken an assertion or invent business precedence. If the evidence is missing, contradictory or requires a new product decision, preserve the worktrees and report the exact unresolved choice, alternatives and impact. Pause the affected merge pending the user's decision.
4. Stage only the resolved paths. Require no unresolved index entries or conflict markers. Inspect the combined diff even after a clean merge. Trace new callers from either branch through the other branch's constraints. Look for bypassed validation, weakened visibility, lost storage constraints or removed checks.
5. On the resolved tree verify both sides’ acceptance tests, affected dependents, planned integration tests and project checks over all units changed since the pre-merge tip. Exercise affected cross-branch guarantees here. If a new path bypasses a rule, hold promotion and return the gap to its owner. Reconcile failures and repeat affected verification. Never mark failed or skipped checks as passed.
6. Report the conflicting paths, affected items, source sections or node IDs, resolution, test/check evidence and resulting commit. Promote only verified results in order. If the target moves, reconcile and reverify against its new tip. Keep earlier plans available until their last dependent integration is verified.

## Finish

- Verify that the full suite passes on the target revision. Include checks due at this point and retain pre-merge evidence for the recorded integration base. When Final or mutation testing is configured to run separately so the target branch stays immediately testable, branch a dedicated worktree from the verified target tip, run the checks there and integrate any resulting test or code fixes through a separate verified merge. Route gaps to the responsible developer, including meaningful surviving mutations.
- Complete any final independent reading. If fixes change the tested code, repeat affected verification and reading before closure.
- Apply the closure rules below and commit authorized record changes. Update remaining prerequisites. Remove only clean task-created worktrees after their last use. Delete only merged task branches with `git branch -d`. Push only as authorized.
- Report each item, branch, refactor evidence, reading, test and check results, conflict decisions, merge commit and pending work.

## Read without the plan

---

**An agent that has not seen the plan reads the behavior from the tests and code, at the time the user chose.**

| `Belgesiz okuma` in the item's standard | When and what |
|---|---|
| `her yolculukta` | After each journey's refactor, that journey's tests and code |
| `iş sonunda` | After the item's refactor, the item's tests and code |
| `grup sonunda` | After the group's refactor, every group item's tests and code together |
| `bütün iş bitince` | Once after the last item, every item's tests and code together |

- **Choice:** Use the user's `Belgesiz okuma` choice under `Geliştirme standartları` or in the approved instructions. Ask only when the timing is still unresolved.
- **After refactor:** A reading never runs before the refactor of the code it reads. When the item's standard refactors later than the chosen time, ask the user which choice to change.
- **Reader:** An agent who has seen neither the plan (including any inline summary) nor the acceptance criteria reviews the tests and the code they reach with `clean-code-test-readability` and writes the behavior it reads. Give the reader only the relevant code and tests and the readability criteria. Ask for the inferred behavior, unclear cases and evidence.
- **Compare:** Check that against the rows it covers. A behavior it missed or misread gets a clearer test or code name, or a missing test as a new journey. Verify the revised code before closing.

## Close verified work

Only the independent item owner or the orchestrator updates shared records. Keep each item open through its last covering refactor, scheduled reading and dependent integration. Verify the agreed checks on the resulting code.

- Update only a designated writable source of project concerns; for read-only sources report proposed changes. On every add, update or remove before closing work, run all four consistency and freshness checks (code and test alignment; link, dependency and index integrity; conflict and duplication; and configured validator or rebuild without hand-editing generated views).
- Remove completed rows and temporary files by exact work ID. Preserve sources, standards, pending prerequisites and shared briefs still needed by another item. Remove temporary research only after the last item closes.
- Report evidence and remaining work. For an inline plan, report completion in the conversation.

## Sub-agent brief contract

---

**A brief supplies the task, its rationale and its limits. The skill supplies the method.**

- **Language:** Write sub-agent prompts, follow-ups and handoffs in English. Keep user communication and project documents in the project's language.
- **First-character `/` discipline:** When invoking a skill, byte 0 of the dispatched brief must be `/` (`/<skill> <id> — <English title>`). Put no greeting, preamble, Markdown heading or outer code fence before `/`.
- **Self-contained, zero indirection:** Carry every fact, rule and stopping point the assignee needs directly inside the brief. Never mention or reference external plan, decision or research paths inside a scoped developer, refactor or blind-reader brief.
- **Inline rationale (multi-source):** Give every non-trivial decision, rule or constraint a concise inline reason: `<decision, rule, or constraint> — Why: <1–2 sentence reason> (basis: <domain rule | software concern | architecture/language invariant | coding principle | security/performance/concurrency constraint | project decision + verified ref/ID>)`.
- **Verify before citing:** Verify every file path, rule ID, command and read-only source alias before quoting or listing it inline. Never invent paths, IDs or knowledge-bank aliases.
- **Read/write separation:** State the read scope and write scope explicitly (`none` for read-only reviews and audits). Reading a dependency grants no edit rights.
- **Delivery boundary:** State `local only` (default) or explicit `push authorized` with the target branch. A brief cannot grant permission to push on its own.
- **Placeholder-free dispatch gate:** Never dispatch a brief that still contains unresolved placeholders (`<...>`, `{{...}}`, `TBD`, `TODO`). While drafting, stop and obtain missing facts (or flag explicit open gaps to the requester) before marking the brief dispatch-ready.
- **Skills fallback:** An agent that can run the skill starts with its slash command; otherwise supply the sections it applies inline, never the skill's file path.

## Prepare an assigned brief

Use one self-contained brief per assignment. Fill the fields below from verified task facts and copy only the assigned steps, criteria and rules. Remove irrelevant rows and keep every affected brief consistent with the assignment. For development work, Clean Code, SOLID, FIRST and project software concerns are primary (not exclusive) bases for inline rationale alongside domain, architecture, language, security, performance and concurrency constraints.

| Assignment | First line and contents |
|---|---|
| Journey | `/<developer> D<n>-<git-username> · Y<m> — <behavior>`. Copy the test boundary, affected types, assigned steps and criteria. |
| Slice | `/<developer> D<n>-<git-username> · slice <k> — <behavior>`. Use the approved acceptance sentence, known facts, earlier changes and exclusions. Prepare it just before dispatch. |
| Parallel Red and Green | Start Red with `/<red-developer>` and Green with `/<green-developer>`, using separate `-red.md` and `-green.md` suffixes before dispatch. Retain the full journey or slice ID. Red stops after failure evidence. Green receives the verified test commit or, if a hook blocked it, the patch and failure evidence on the same base. |
| Refactor | Use the shared **Refactor brief** below in place of the development template. Include the covered IDs, domain intent, change range, any non-negotiable constraints and selected read-only sources. Omit Red, Green and preconceived design assumptions. |

Use actual skill names and verified project commands. The orchestrator commits saved briefs before dispatch. Leave any missing authorization unset.

````markdown
/<assigned-skill> <work-and-step-id> — <English behavior title>

**Task** <assigned role, scope and stopping point>

Do not open unlisted plans, decision files or external sources. If required evidence lies outside the read boundary, report which link could not be verified to the owner.

- **Workspace** <worktree, branch, verified base commit>
- **Delivery** <local only (default) | push authorized to <branch>>
- **Read scope** <relevant project code, callers, dependencies and tests; explicit limits>
- **Write scope** <assigned files or symbols only; none for read-only review>
- **Acceptance criteria** <observable outcome, known facts and out-of-scope work>
- **Test boundary** <interface, relevant tests, changed types and their responsibilities>
- **Decisions & rationale** <key decisions/rules with inline Why + basis (domain rule, concern, architecture/language invariant, coding principle, security/perf/concurrency, project decision)>
- **Sources** <optional: explicitly listed verified read-only sources or banks; omit if unused>
- **Constraints** <violation to prevent, Why it matters, enforcement point and expected evidence>
- **Verification** <commands, scope, success criteria and warning policy>
- **Red** <distinguishing case, expected failure or approved boundary-test exception>
- **Green** <Red handoff, approved design and preserved guarantee>. Fix failures and repeat tests and check on the same revision until both pass, then commit.
- **Refactor** <assigned trigger, scope and checklist, otherwise ID of the pending point>
- **Handoff** <verified criteria, expected output and next owner>

Report the result, evidence, verified revision, commits and open items for each criterion. Do not edit shared plans.
````

## Brief development and verification agents

---

- **Standard:** Use the role defaults below unless the user or project supplied role-specific instructions. Keep task details inside the assigned brief.
- **Carries:** Full work IDs, branch, verified base, ownership, handoff, verified project checks and success criteria for development and refactor roles.
- **Constraints and sources:** Prefer inline rationale first. Give Red the observable outcome, a distinguishing case and its inline rationale; give Green the approved owner, the guarantee to preserve and its inline rationale. Any scoped developer or refactor agent may consult explicitly listed, verified read-only project sources or `kb` banks while keeping plans and decision files closed. Keep the independent reader blind to the plan and intent.
- **Read scope:** Allow developers and refactorers to follow the affected behavior through relevant project code and tests, including callers and dependencies, within explicit limits. Blind readers receive only tests and the code they reach.
- **FIRST inline note:** For test writing or test refactoring, include the assigned skill’s FIRST section once when supplying its method inline instead of via a slash command.

| Role | Brief carries | Agent reads | Report |
|---|---|---|---|
| Developer | Full journey, test boundary, touched types, inline rationale and constraints; for an unplanned slice, its acceptance sentence, known facts and exclusions | Affected code and tests within the permitted read scope | Each criterion with evidence, commits and open items |
| Parallel Red | `/<red-developer>`; test boundary, shared base, acceptance condition, distinguishing case and inline rationale | Tests and base code in its separate worktree | Expected failure, base revision and test commit or verified patch |
| Parallel Green | `/<green-developer>`; approved owner, preserved guarantee, Red handoff, inline rationale and check loop | Production code and verified Red tests in its separate worktree | Combined test and check evidence on the same revision, and Green commit |
| Refactor | Domain intent, change range, non-negotiable constraints with rationale, optional read-only sources and verification | Relevant project code, tests and listed read-only sources | Evidence per criterion, changes made, separate findings and residual risks |
| Blind read | Neutral scope label, read-only mode, test/code read scope and optional inline readability checklist | Tests and reachable production code only | Inferred behavior, unclear cases and evidence |

### Refactor brief

Use this short, unbiased outline for a scoped refactor, including an inline assignment. State the domain intent, the change range and any non-negotiable constraints without prescribing the code trace or design assumptions—let the refactoring skill discover the code paths, evaluate smells and report findings independently. Do **not** add `Trace` or `Assumptions to check` sections. Include read-only project sources (such as `kb` banks) when selected. Omit optional fields that do not apply. For an implementation pass after an audit, add only the accepted findings assigned to that worker.

````markdown
/<refactoring skill> <point> — <covered work IDs>

- **Intent** — <what this change is meant to accomplish in the domain>
- **Changes** — <base..tip range and touched units, audit or edit mode, branch and worktree, delivery: local only | push authorized to <branch>>
- **Constraints** — <optional: non-negotiable acceptance criteria or invariants to preserve — Why: concise rationale>
- **Sources** — <optional: verified read-only project sources or `kb` banks, e.g. coding principles, language rules, software concerns>
- **Scope** — <read scope (related code and tests); write scope (assigned files/symbols, or none for audit)>
- **Verification** — <verified test and check commands, scope and warning policy>
````

### Blind-read brief

Keep the reader completely unbiased. Do **not** include `Intent`, `Acceptance criteria`, `Decisions & rationale`, `Constraints`, `Sources`, commit messages, plan paths or decision-file paths. Use a neutral scope label that does not reveal the expected behavior, and supply only the allowed fields below:

````markdown
/clean-code-test-readability <id> — <neutral English scope label>

- **Mode** — read-only; write scope: none
- **Read scope** — <test files and reachable production code only>
- **Checklist** — <optional: inline readability checklist, only if the runner cannot invoke the skill>
- **Report** — <inferred behavior, unclear cases and supporting evidence>
````
