## Start from the plan

---

**Read the assigned brief or the approved plan before writing code.**

- **Prompt:** A journey or slice brief, inline or from `docs/plans/sub-agent/` starts with this skill's command and holds the assigned portion of the journey or slice, the item's test boundary, the touched types and the standard's extra rules. It is the whole plan: open no file in `docs/plans/`, `docs/decision.md` or external sources, and in the code read only the files it lists and the types they use directly. Do only the assigned role and scope, then report. A Red-only agent returns its isolated test, base, failure and commit without implementing Green. A Green-only agent follows the parallel handoff before committing.
- **Standard:** Without a brief, use the approved summary, applicable project instructions, research and item plan where present. Resolve the selected standard and work order as above. An inline plan is sufficient when it carries the necessary scope and acceptance criteria.
- **Item:** Use the full ID from the brief or user. If none is given, take the first ready item assigned to this user or agent. Ask when ownership is unclear.
- **Place:** Work in the item's branch or worktree and only in the files assigned by its plan or brief.
- **No plan:** For `Az` or a custom format without a separate item plan, work from its acceptance sentence in slices, each red → green, with the same Green loop and mandatory refactor coverage. If the approved scope or acceptance criterion is missing, ask whether to run the **planner** first.
- **Wrong plan:** Say what changed: a new journey, a changed test or a new open question. Without a prompt, update the plan file and its prompts first; with a prompt, stop and report it, because the planner owns the plan.

## Commit each step

---

**Each step ends with its own commit, so the history shows red, green and refactor.**

| Step | Commit |
|---|---|
| Red | `test(<scope>): <behavior>`, with the failing test |
| Green | `feat(<scope>): ...` or `fix(<scope>): ...` |
| Refactor | `refactor(<scope>): ...`; no change, no commit |

- For a planned passing boundary test run the same tests and change check before the test-only commit. No Green commit follows.
- Write descriptions by the project's commit rules. When maintaining a file-based plan directly, include verified criteria in the step’s commit.
- When a hook rejects the failing test, say so and commit red together with green as `feat` or `fix`.
- Invoking this skill allows these commits. Push nothing unless the user asks.

## Red

---

**Write the planned test and watch it fail for the planned reason.**

- Use the planned test, its name in the family's form, its setup and its expected result.
- Run it. A different failure means the test or the plan is wrong; fix that before green.
- A test that passes at once stays only when the plan says it locks a boundary. Otherwise the behavior already exists: say so and check the plan.

## Green

---

**Implement the approved behavior and design using Clean Code and the selected rules. Tests and the change check run inside Green.**

- Apply the plan's language guidance and logging requirements. For parallel drafts first combine with the verified Red tests as described in the execution standards.
- Run the item's tests, the tests of affected dependents and the **change check** with `--since <journey base>`. Fix failures and repeat the tests and check together before committing. Inspect warnings even on exit 0. Include their disposition and the verified range in the report. Preserve the base and Red output when a hook requires one combined commit.

## Refactor

---

**At the scheduled point, apply the full checklist below to the entire covered range.**

- Follow the next step in the plan. When refactor is deferred, record Green evidence and the pending point. If the point spans worktrees, report readiness for integration to the orchestrator and leave the item open. A scoped prompt ends at its assigned handoff.
- At the trigger, verify the point's test scope and `--class --since <base>`. Fix or revert a regression before continuing. A new behavior needs a new Red journey.
- Verify each criterion against its evidence. With a prompt report evidence without ticking boxes. Otherwise record completed points, including a no-change assessment. When working independently, run the reading when due after the covering refactor. Under orchestration report readiness to the main agent.

## Finish the item

---

**With a scoped prompt stop at the assigned report. Under orchestration the main agent owns the finish list and arranges all readings, integrations, shared plan and concern updates.**

**The item is done when every line of its plan's finish list holds.**

- Run the **change check** with `--class --since <branch base>`, the commit the branch started from, then the **final check** once for the branch.
  - The family table says what the final check runs and what it needs; when it cannot run, say so.
  - A surviving mutant points to a missing or weak test: add the test as a new journey, or say why the mutant does not matter.
  - For a group or cross-branch refactor, verify the integrated scope at the covering point. Reuse valid results for the same tree, base and command.
- Check every type the item changed: its 25-word description still holds and it serves one software concern.
- Confirm that the scheduled reading covered the final refactored code. Keep the item open if the reading is due later.
- Follow the maintenance rule for any designated project concerns source.
- After all covering refactors, readings and integrations are verified, remove completed rows and temporary files where present. Preserve standing choices and remaining prerequisites. Remove the temporary research file when no item remains. For inline plans report completion in the conversation.
- Report each journey's tests, commits and criteria evidence, the check results and what was left.
