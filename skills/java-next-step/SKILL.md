---
name: java-next-step
description: Say where a Java change stands and which skill comes next - a router over the Java and clean code skills. Recommends and stops. Use when the user invokes java-next-step.
disable-model-invocation: true
---

# Java next step

You don't remember every skill, so ask. This skill places the situation on a flow, names the next skill to invoke and stops. It runs nothing.

## Java family

---

**Role names in this skill stand for these Java skills, commands and conventions.**

| Role | Java |
|---|---|
| Research skill | `java-thinking-before-coding` |
| Planner | `java-planner` |
| Plan review | `java-plan-review` |
| Refactoring skill | `java-refactoring` |
| Developer | `java-developer` |
| Orchestrator | `java-orchestrator` |
| Next-step skill | `java-next-step` |
| Change check | `java-check` |
| Final check | `java-final` |
| Second book | Effective Java TR: [effective-java-tr](https://github.com/saadettinBerber/effective-java-tr), page files `data/pages/page-N.js`, translated through Item 34 (p.167) |
| Types | Classes, records, enums and interfaces |
| Test | A JUnit 5 method; `@DisplayName` holds a Turkish sentence of the behavior |
| Source reference | `File.java:42` |
| Build | Maven |

- **Change check (`java-check`):** A local command that checks only the Java code changed since `HEAD`, or since a given commit with `--since`, so old debt stays out of the way. It runs Checkstyle rules (method length, parameter count, negative conditions, command-query separation, class size, test rules) and the Law of Demeter check. `--class` widens it to whole changed classes.
- **Final check (`java-final`):** Runs once when the work ends, over every class the branch changed. Error Prone finds compile-time bug patterns; PIT mutation testing finds code the tests do not really check. It needs Maven and leaves `pom.xml` untouched. When the branch did not start from the default branch, run `java-final <base>`.
- **Missing command:** When a command is not installed, explain what it does and ask the user which checks take its place.
- **Untranslated items:** Cite later Effective Java items from the English original as `Effective Java, Item N` and say they are untranslated.

Before saying what a skill does or recommending a step be skipped, read that skill's `SKILL.md`; the summaries here are for orientation only.

## Where are we?

---

**Read the traces, then name the step with its evidence.**

| Trace | Step | Next |
|---|---|---|
| Only an idea or a question | Before research | The **research skill**, or the **planner** to plan at once |
| No `docs/decision.md`; this conversation holds a design | Research done | The **planner** |
| `docs/decision.md` is not committed on the target branch | Plan waiting for approval | The **plan review** when it has not run; after approval, the **developer** or the **orchestrator** |
| The plan is committed; an open item has no branch | Item not started | The **developer** for that item, or the **orchestrator** for all |
| The item's last step commit is `test` | Red done | The **developer** continues with green |
| The item's last step commit is `feat` or `fix` | Green done | The **developer** continues with refactor, or with the next journey when the item's standard refactors later |
| The item's checkboxes hold; its branch is not merged | Waiting for verification | The **orchestrator**, or verify and merge by hand |
| No open item; `docs/plans/research.md` remains | Finish | The **change check** with `--class --since <branch base>`, the **final check**, with a standard's `Belgesiz okuma` at `bütün iş bitince` an agent that has not seen the plans reads the tests, then delete the plan and research files |

- **Traces:** `docs/decision.md`, `docs/plans/`, the step commits in `git log`, `git worktree list`, `git branch` and this conversation.
- **User first:** When the user's words and the traces disagree, follow the user and say what you saw.
- **Names:** Answer with the family's real skill and command names.

## The main flow: idea → merged

---

**Most work runs research, plan, build and finish in this order.**

1. **Research skill:** research and a design proposal. Run it alone to settle the design before planning.
2. **Planner:** the same research, then `docs/decision.md` and one plan per item in `docs/plans/`. It runs the **plan review**, where several agents review the plan through separate lenses, then stops for approval.
3. **Who drives the build?**
   - **The user, item by item:** the **developer** per item. Red, green and refactor each get a commit; refactor applies the **refactoring skill**'s checklist where the item's standard in `decision.md` says; the item ends with the **change check** (`--class --since <branch base>`) and the **final check**.
   - **The agent, end to end:** the **orchestrator**. It finds the step, asks which agents develop, builds each item in its own worktree, verifies it and merges it into the target branch.
4. Once an agent that has not seen the plans reads the behavior from the tests, at the time `decision.md` sets, the plan files are deleted; the lasting rationale lives in the concerns bank (`kb`).

## On-ramps

---

**These situations start elsewhere, then join the main flow.**

- **The code works but reads badly:** the **refactoring skill**, on green tests. When it needs new behavior, join the main flow at the **planner**.
- **A question about how the code works:** `codebase-research`. Its findings feed the **research skill**.
- **Only a design question:** the **research skill**.

## Standalone

---

**Off the main flow; use them on their own.**

- **Plan review:** Reviews any plan of the family before approval with several agents; changes nothing.
- **`clean-code-test-readability`:** Reviews whether the tests explain the behavior; changes nothing.
- **`law-of-demeter`:** Checks for Law of Demeter violations in the languages its CLI supports.
- **`kb`:** Queries or updates the project's concerns bank.
- **`clean-code-tests`, `clean-code-coding`, `clean-code-refactoring`:** The same clean code rules for a language without its own family.

## Phase boundaries

---

**Decide only between phases; mid-phase, continue.**

| Boundary | Move | Why |
|---|---|---|
| Research → plan | Continue | The plan needs the research as its primary source |
| Plan approved → development | Clear, or start a new session | The plan files now carry the context |
| One item → the next | A fresh context per item: a new session, a sub-agent or a worktree | Each item reads its own plan, or its agent gets only its journey prompts |
| Another tool or a colleague takes over | Hand off | Only when the work must travel |

## Preconditions

---

**The flow assumes these are in place.**

- **Checks:** The flow uses the family's two local commands, the **change check** and the **final check**; the family table says what each does. Ask the user whether they are available; when they are not, explain what they do and ask which checks take their place.
- The project has a concerns bank: `ls ~/.local/share/knowledge-bank/`. Without one, the **research skill** says so.
- The **final check** needs the family's build tool.

## Answer

---

**Reply in the user's language in three short parts, then stop.**

- **Step:** Where the work stands and the evidence.
- **Next:** The skill to invoke and why.
- **Alternative:** One other route, only when there is a real one.
