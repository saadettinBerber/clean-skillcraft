---
name: orchestrator-core
description: Language-neutral orchestration rules; a language template adds its family table.
---

## Start

---

**Find the current step from the traces, confirm it with the user, then continue from there.**

| Trace | Step | Next |
|---|---|---|
| No `docs/decision.md`; this conversation holds decisions about the change | Research done | Run the **planner** with those decisions; research only what they leave open |
| No `docs/decision.md` and no decisions | New change | Run the **planner** |
| `docs/decision.md` is not committed on the target branch | Plan waiting for approval | Run the **plan review** unless this conversation shows its review, then stop for approval |
| The plan is committed; an open item has no branch | Item not started | Develop it |
| The item's branch exists; some of its criteria boxes are open | Item in progress | Resume in the same worktree from the last step commit: after `test` comes green, after `feat` or `fix` comes refactor, or the next journey when the standard refactors later |
| The item's work is committed, its criteria boxes are ticked and it is not merged | Waiting for verification | Verify, then merge |
| Every item of a `grup sonunda` group is merged; its `S<k>-R.md` remains | Group refactor waiting | Run the group refactor |
| No open item; `docs/plans/research.md` remains | Finish | Run the finish checks |

- **Traces:** `docs/decision.md` and the plan files in `docs/plans/`, `git log` on the target branch, `git worktree list`, `git branch`, each item's worktree and its step commits.
- **Confirm:** Tell the user the step you found, its evidence and the next action; ask before acting. For example: "D1 is merged and D2's worktree has two of three journeys done; shall I continue D2 from its third journey?"
- **User first:** The user's words win over the traces, such as "skip D2" or "the plan changed". Ask when the traces contradict each other.
- **Items:** Items can be at different steps; take each from its own step, group by group.
- **Runner:** Ask which agents develop the items, unless the user has already set a working style; then keep it.
  - Claude Code sub-agents.
  - DSH sessions through dsh-bridge (`dshctl`). Check `dshctl health` first.
  - Paseo agents.
  - Any other style the user names, with its model and effort.
- **Checks:** The agents run the family's two local commands, the **change check** and the **final check**; the family table says what each runs. Ask whether they are available; when they are not, explain them and ask which checks take their place.
- **Decisions:** The user makes the choices in `decision.md`'s `Kararlar` table and each item's standard. When one is empty, ask and write the answer; never choose for the user.
- **Target:** `main` or an existing branch the user names. It goes into `decision.md` as `Hedef`; when `decision.md` already names it, keep it.

## Plan

---

**Run the planner, then stop until the user approves the plan.**

- The **planner** runs the **plan review**. Show the work items, the order table, the open questions and the review findings.
- Apply the findings the user accepts through the **planner**.
- Apply corrections and show the plan again.
- After approval, commit the plan files on the target branch, so every worktree starts with them.

## Develop

---

**Give the journeys to agents as `Ajan dağılımı` says, group by group, in the order the table sets.**

- Create each item's branch and worktree from the order table, starting from the target branch.
- Start every item of a parallel group at once. Start the next group when every item of this one is merged.
- With `iş başına`, one agent per item gets the item's prompts from `docs/plans/sub-agent/` one at a time, each after the previous journey is verified. With `yolculuk başına`, each journey gets a new agent in the item's worktree, started after the previous journey's commits and verification.
- Give each agent its journey's prompt and nothing else. The prompt is self-contained: it starts the **developer**, or for a refactor the **refactoring skill**, as a slash command and holds the worktree, branch, files, the whole journey, the test boundary and the touched types.
  - A DSH session receives the file with `dshctl send <id> - < <prompt>.md`. Another runner gets its text as the first message; a runner that cannot run slash commands gets that skill's sections in the prompt, never its path.
  - Never tell the agent to read the plan files, `decision.md` or the concerns bank; the prompt forbids it.
  - The agent commits each red, green and refactor step in the worktree as the **developer** says, ticks no box, and reports each criteria row with its evidence, the journey's tests and commits and the **change check** result with `--since <red commit>~1`.
  - Ticking the boxes, the plan's deletion, `decision.md` and the concerns bank stay with you.
- **Refactor:** Each item's standard says where. With `iş sonunda`, after the item's last journey is verified, its agent, or a new one with `yolculuk başına`, gets `D<n>-R.md`. With `grup sonunda`, after every item of the group is merged, a new agent gets `S<k>-R.md` in a new worktree from the target branch; verify and merge it like an item, then run the group's reading when its `Belgesiz okuma` is `grup sonunda`.
- **Without a plan file:** For an item whose format has `Plan` `yok`, write each slice's prompt `D<n>-<k>.md` from the planner's slice template just before sending it, commit it, and verify the slice against the acceptance sentence.
- **Extra rules:** Apply each standard's `Ek kural` that no prompt carries, such as a review by a different model before merge.
- The prompts are copies of the plan. Re-read `decision.md` before each journey; when the plan or a standard changed, run the **planner** to rewrite the prompts it touches first.

## Verify

---

**Check every result yourself before merging; a report is not proof.**

- After each journey's report: check every criteria row against its evidence, re-running the tests and the check yourself where you can. Tick the box of each row that holds in the item's plan file in its worktree, and commit the ticks.
- After the item's last journey and its refactor, in the worktree: the item's tests pass, the **change check** with `--class --since <branch base>` is clean and the **final check** is clean; when the target is not the default branch, the final check takes the target as its base. With `grup sonunda`, these two checks wait for the group refactor.
- In `git log`: each journey's `test` commit comes before its `feat` or `fix` commit, and `refactor` only after them. A journey without a `test` commit first was not test-first; send it back.
- With `iş sonunda`, run the reading without the plan on the item after its refactor; with `her yolculukta`, check that each journey's reading ran.
- Send any gap back to the same agent with what failed.
- When the item needs a new plan rather than a fix (changed acceptance criteria, a new item), update it with the **planner** and stop for approval again.

## Merge

---

**Merge each verified item into the target branch yourself.**

- Merge the item's branch; a conflict means the file ownership was wrong. Stop and report it.
- On the target branch, apply the item's concern-node change and run `kb <bank> render`. Delete its rows from `decision.md`, its plan file and its prompts once the refactor and the reading that cover it are done, then commit.
- Remove the merged worktree and delete its branch with `git branch -d`.
- Push nothing unless the user asks.

## Finish

---

**The change is done when the last item is merged and the target branch passes every check.**

- Run the full test suite and the **final check** on the target branch.
- With `bütün iş bitince`, run the reading without the plan on every item, fix its gaps on the target branch, then delete the rows and plan files.
- When no item is left, delete `docs/plans/research.md` and commit.
- Report each item: its branch, tests, check results, merge commit and anything left with its reason.
