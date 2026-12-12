---
name: orchestrator-core
description: Language-neutral orchestration rules; a language template adds its family table.
---

## Start

---

**Find the current step from the traces, confirm it with the user, then continue from there.**

| Trace | Step | Next |
|---|---|---|
| No plan yet | Research or new change | Run the **planner** using existing decisions and research only what remains open |
| A plan exists without approval | Plan waiting for approval | Run the **plan review** unless this conversation shows its review, then stop for approval |
| A merge is in progress or integration checks are pending | Integration | Resume the integration policy on the recorded branches and base. Keep all involved plans |
| A planned `R<n>` is due and unverified | Refactor pending | Integrate its prerequisites, verify the whole range before resuming |
| The plan is approved, an open item has no branch | Item not started | Develop it |
| The item's branch exists; some of its criteria boxes are open | Item in progress | Resume in the same worktree from the last step commit: after `test` comes green, after `feat` or `fix` comes refactor, or the next journey when the standard refactors later |
| The item has passed all checks due before integration and is not merged | Waiting for verification | Verify, then merge |
| Every item of a `grup sonunda` group is merged; its `S<k>-R.md` remains | Group refactor waiting | Run the group refactor |
| No open item and finish checks still pending | Finish | Run the finish checks |

- **Traces:** The conversation, applicable `AGENTS.md`, any decision file and plan files, `git log` on the target branch, `git worktree list`, `git branch`, each item's worktree and its step commits.
- **Confirm:** Tell the user the step you found, its evidence and the next action; ask before acting. For example: "D1-ayse is merged. Two of three journeys in D1-mert are done. Continue with its third journey?"
- **User first:** The user's words win over the traces, such as "skip D2-ayse" or "the plan changed". Ask when the traces contradict each other.
- **Items:** Items can be at different steps; take each from its own step, group by group.
- **Runner:** Ask which agents develop the items, unless the user has already set a working style; then keep it.
  - Claude Code sub-agents.
  - DSH sessions through dsh-bridge (`dshctl`). Check `dshctl health` first.
  - Paseo agents.
  - Any other style the user names, with its model and effort.
- **Checks:** The agents run the family's two local commands, the **change check** and the **final check**; the family table says what each runs. Ask whether they are available; when they are not, explain them and ask which checks take their place.
- **Decisions:** Use the approved `Geliştirme standartları` and per-item overrides. Ask only for missing decisions needed for the next step.
- **Target:** `main` or an existing branch the user names. Keep the approved `Hedef dal` selection.

## Plan

---

**Run the planner, then stop until the user approves the plan.**

- The **planner** runs the **plan review**. Show the work items, selected sources, agent and worktree assignments, merge order, conflict policy, mandatory refactor points, open questions and review findings.
- Apply the findings the user accepts through the **planner**.
- Apply corrections and show the plan again.
- After approval, commit any plan files on the target branch. For an inline plan, retain the approved summary and hand off equivalent self-contained briefs without requiring a decision file.

## Develop

---

**Assign journeys according to `Geliştirme modeli` and `Ajan kullanımı`. Follow `Çalışma sırası` and `Birleştirme kuralları`.**

- Before each dispatch, recheck the current decisions in conversation, applicable project instructions and any target-branch decision file. Refresh affected plans and briefs through the **planner** if sources, standards, group membership or order changed. Deliver updated briefs directly to existing worktrees. Never run a stale copy.
- Start each ready group from its recorded base in the planned worktrees. Verify prerequisites and shared contracts first. Track each branch tip, agent and covered journey separately. Keep the targets of parallel writes isolated. Do not start dependent work before integration and any due refactor.
- Respect the chosen reuse and context threshold. For parallel Red and Green give each role its own brief. Verify Red on the recorded base before the Green agent combines its draft with Red. A Red-only report never completes a journey.
- Send the assigned inline or saved brief as the first message. For a saved brief in DSH use `dshctl send <id> - < <prompt>.md`. Use the family's **developer** or **refactoring skill** command, or include its relevant sections when the runner cannot invoke it.
- For an item without a plan file, prepare each slice’s brief from its acceptance sentence. For file-based plans commit it before dispatch. Include the source constraints, Green loop and mandatory refactor point.
- Apply group-level extra rules yourself. Keep shared files, checkboxes, concerns and cleanup under one owner. For each brief, record reports with the tested revision and range.

## Verify

---

**Verify evidence for each assigned scope and execute refactors when due.**

- Match Red's failure to the planned reason. Check the `test` commit precedes `feat` or `fix` on the integrated history. For a boundary that already passes or a hook that forbids a failing commit, require the developer's recorded evidence for that exception.
- Confirm tests and the change check passed together inside Green on the submitted code. Verify the commands, revision, diff, warnings and criteria. Re-run missing, stale or inconsistent checks. Return gaps to the responsible agent. Record only verified rows. Commit them when tracking progress in plan files. For a slice use the acceptance sentence.
- At each planned trigger assign the **refactoring skill** to a developer with its scoped brief, using `R<n>.md` for a saved explicit range. Pause covered work, verify the full checklist and tests, record the integration commit or branch tip and check evidence. Schedule the independent reading as specified. Do not wait until item end for an intermediate point.
- Before merging, require the item's tests and all checks due on that branch. At item end verify the whole branch with `--class --since <branch base>` and the **final check** against the planned target. When a refactor spans branches, merge the verified Green work into the planned integration branch first. Run the finish checks on the combined scope after its refactor. Keep those items open until then.
- A changed acceptance criterion or new requirement goes back to the **planner** for approval. Continue unaffected work.

## Merge

---

**The orchestrator integrates verified changes in the approved order and owns conflict resolution.**

1. Check the target tip, full item IDs and both branch bases against the order table. Keep both records when only the numbers match. If the same full ID refers to distinct work, pause that merge and reconcile the IDs and dependent paths before resuming. Protect unrelated edits. Integrate one branch at a time in the designated clean worktree. Keep the pre-merge tip, incoming commit and common ancestor. Use a pending merge or isolated integration branch so an unverified result cannot advance the target. For a cross-item refactor integrate into the planned worktree, complete the point, then resume any unfinished journeys from that verified revision.
2. For conflicts under `dur ve bildir`, report the paths and affected items and pause that merge. Under `orkestratör çözer`, inspect each conflicted path at the common ancestor and both tips, including renames and deletions. Compare the plans, acceptance tests and intended changes of both items with the applicable software concerns from the selected guidance and code. Check affected dependents and the selected coding and language rules.
3. Resolve only the integration edits needed to preserve both approved behaviors and their boundaries. Never select a whole side blindly, drop a test, weaken an assertion or invent business precedence. If the evidence is missing, contradictory or requires a new product decision, preserve the worktrees and report the exact unresolved choice, alternatives and impact. Pause the affected merge pending the user's decision.
4. Stage only the resolved paths. Check the whole combined diff, including cleanly merged files, for lost behavior or conflicting rules. Require no unresolved index entries or conflict markers. Verify both sides’ acceptance tests, affected dependents, planned integration tests and the change check with `--class --since <pre-merge tip>` on the combined tree. Reuse evidence only for the identical tree, base and command. After conflict resolution, run these checks on the resolved tree. Reconcile failures and repeat verification before completing the merge. Never mark failed or skipped checks as passed.
5. Report the conflicting paths, affected items, source sections or node IDs, resolution, test/check evidence and resulting commit. Promote only verified results in order. If the target moves, reconcile and reverify against its new tip. Keep earlier plans available until their last dependent integration is verified.
6. Apply any authorized project concern updates. After merge, all covering refactors, required readings and integration checks, remove completed rows and prompts, preserving sources, standards and pending ranges. Update remaining prerequisites. Remove only clean worktrees created for the task and delete only merged branches with `git branch -d`. Push nothing unless requested.

## Finish

---

**The change is done when the last item is merged and the target branch passes every check.**

- Run the full test suite and the **final check** on the target branch. If the final check finds no changed files relative to its base, report that scope and retain the pre-merge evidence. Do not count an empty comparison as validating the merged changes.
- With `bütün iş bitince`, run the reading without the plan on every item, fix its gaps on the target branch, then delete the rows and plan files.
- When no item is left, remove the temporary research file if present and commit any cleanup.
- Report each item, its branch, refactor evidence, conflict decisions, tests, check results, merge commit and anything left with its reason.
