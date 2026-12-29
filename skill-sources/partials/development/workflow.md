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
