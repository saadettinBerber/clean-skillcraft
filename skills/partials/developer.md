## Start from the plan

---

**Read the plan before writing code: the journey prompt you are given and nothing else, or without one `docs/decision.md`, `docs/plans/research.md` and the item's `docs/plans/D<n>.md`.**

- **Prompt:** A journey or slice prompt from `docs/plans/sub-agent/` starts with this skill's command and holds the whole journey or slice, the item's test boundary, the touched types and the standard's extra rules. It is the whole plan: open no file in `docs/plans/`, `docs/decision.md` or the concerns bank, and in the code read only the files it lists and the types they use directly. Do that journey or slice only, then report.
- **Standard:** Without a prompt, read the item's `Standart` cell and its rows in `Standartlar`: the journey format, where refactor and the check run, and the extra rules.
- **Item:** The one the prompt or the user names; else the first open item whose prerequisites are on the target branch.
- **Place:** Work in the item's branch or worktree and only in the files the order table gives it.
- **No plan:** When the item's format has `Plan` `yok`, work from its acceptance sentence in slices, each red → green, with refactor and the check where the standard says. Otherwise ask whether to run the **planner** first.
- **Wrong plan:** Say what changed: a new journey, a changed test or a new open question. Without a prompt, update the plan file and its prompts first; with a prompt, stop and report it, because the planner owns the plan.

## Commit each step

---

**Each step ends with its own commit, so the history shows red, green and refactor.**

| Step | Commit |
|---|---|
| Red | `test(<scope>): <behavior>`, with the failing test |
| Green | `feat(<scope>): ...` or `fix(<scope>): ...` |
| Refactor | `refactor(<scope>): ...`; no change, no commit |

- A test that passes at once gets only its `test` commit; no green commit follows.
- Write descriptions by the project's commit rules. Without a prompt, include the ticked criteria boxes in the step's commit.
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

**Make the test pass with the smallest change.**

- Follow the plan's green step, its second-book items and its log line. Add nothing a later journey needs.
- Run the item's tests and the tests of the dependents the research named.
- When the standard's `Denetim` is `green'de`, run the **change check** with `--since <red commit>~1` before the green commit; fix or justify each warning.

## Refactor

---

**Refactor where the standard says, applying the whole refactoring checklist below, starting with the items the plan lists.**

- **Place:** With `her yolculukta`, at each journey's end. With `iş sonunda` or `grup sonunda`, a journey ends at green and the refactor follows the plan's `Refactor` section; a refactor prompt goes to the **refactoring skill**.

- Check each row of the journey's criteria table against its evidence. Without a prompt, tick its box in the plan file when it holds; with a prompt, tick nothing and report the row with its evidence, and the main agent ticks the box after verifying it.
- A broken test returns to green. New behavior opens a new journey that starts with red.
- Check everything the refactor covers with the **change check** and `--since <first red commit>~1`, so the committed green code is checked too; a group refactor uses `--class --since <group base>`.
- With `her yolculukta`, run the reading without the plan on this journey; when you work from a prompt, the main agent runs it.
- Move on only with green tests, and with a clean check when this journey refactored.

## Finish the item

---

**The item is done when every line of its plan's finish list holds.**

- Run the **change check** with `--class --since <branch base>`, the commit the branch started from, then the **final check** once for the branch.
  - The family table says what the final check runs and what it needs; when it cannot run, say so.
  - A surviving mutant points to a missing or weak test: add the test as a new journey, or say why the mutant does not matter.
  - With `grup sonunda`, both checks run in the group refactor.
- Check every type the item changed: its 25-word description still holds and it serves one concern node.
- With `iş sonunda`, run the reading without the plan on the item; with `grup sonunda` or `bütün iş bitince`, after the group's refactor or the last item.
- Update the concern node and run `kb <bank> render`.
- Delete the item's rows from `docs/decision.md`, its plan file and its prompts after the refactor and the reading that cover it. When no item is left, delete `docs/plans/research.md` too.
- Report each journey's tests, commits and criteria evidence, the check results and what was left.
- With a journey prompt, stop after the journey's report; this finish list belongs to the main agent.
- Under the **orchestrator**, run only the readings after each journey; leave the other readings, `decision.md`, deleting the plan file and the concerns bank to it, and report the concern-node change.
