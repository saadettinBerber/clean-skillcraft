---
name: orchestrator-core
description: Language-neutral orchestration rules; a language template adds its family table.
---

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
