---
name: rust-next-step
description: Say where a Rust change stands and which skill comes next - a router over the Rust and clean code skills. Recommends and stops. Use when the user invokes rust-next-step.
disable-model-invocation: true
---

# Rust next step

You don't remember every skill, so ask. This skill places the situation on a flow, names the next skill to invoke and stops. It runs nothing.

## Rust family

---

| Role | Rust |
|---|---|
| Research skill | `rust-thinking-before-coding` |
| Planner | `rust-planner` |
| Plan review | `rust-plan-review` |
| Refactoring skill | `rust-refactoring` |
| Developer | `rust-developer` |
| Orchestrator | `rust-orchestrator` |
| Next-step skill | `rust-next-step` |
| Types | Structs, enums and traits, with their `impl` blocks |
| Test | A `#[test]` function whose snake_case English name states the behavior; unit tests sit in the module's `#[cfg(test)] mod tests`, tests through the public API under `tests/` |
| Source reference | `src/file.rs:42` |

Before saying what a skill does or recommending a step be skipped, read that skill's `SKILL.md`; the summaries here are for orientation only.

## Where are we?

---

**Read the traces, then name the step with its evidence.**

| Trace | Step | Next |
|---|---|---|
| Only an idea or a question | Before research | The **research skill**, or the **planner** to plan at once |
| Design available without a plan | Research done | The **planner** |
| Plan awaiting user approval, in a file or the conversation | Plan waiting for approval | The **plan review** when it has not run; after approval, the **developer** or the **orchestrator** |
| Merge conflict or unverified combined tree | Integration pending | The **orchestrator** follows the selected conflict policy and verifies both behaviors against the approved plan and available project guidance |
| An explicit `R<n>` is due | Refactor pending | The **refactoring skill** on the recorded range, coordinated by the **orchestrator** across branches |
| The plan is approved, an open item has no branch | Item not started | The **developer** for that item, or the **orchestrator** for all |
| The item's last step commit is `test` | Red done | The **developer** continues with green |
| The item's last step commit is `feat` or `fix` with passing tests and check evidence | Green done | The **developer** continues with refactor, or with the next journey when the item's standard refactors later |
| The item's checkboxes hold; its branch is not merged | Waiting for verification | The **orchestrator**, or verify and merge by hand |
| No open item and finish checks still pending | Finish | The owner verifies outstanding project checks and any scheduled independent reading before cleanup |

- **Traces:** Applicable `AGENTS.md`, any decision file and plan artifacts, the step commits in `git log`, `git worktree list`, `git branch` and this conversation.
- **User first:** When the user's words and the traces disagree, follow the user and say what you saw.
- **Item:** Report the complete `D<n>-<git-username>` from the plan. Match the full ID across branches, worktrees and briefs. If a number identifies several items, name the candidates and clarify which one to resume.
- **Names:** Use the family’s skill names and mention only checks selected by the project.

## The main flow: idea → merged

---

**Most work runs research, plan, build and finish in this order.**

1. **Research skill:** research and a design proposal. Run it alone to settle the design before planning.
2. **Planner:** the same research, then an inline or file-based summary of selected sources, standards, work order, integration and mandatory refactors. It runs the **plan review**, where several agents review the plan through separate lenses, then stops for approval.
3. **Who drives the build?**
   - **The user, item by item:** the **developer** per item. Green includes the test/check loop before commit. Each changed step gets a commit. Refactor applies the **refactoring skill**'s checklist at the agreed steps; the owner verifies the whole branch and checks due under the approved standard.
   - **The agent, end to end:** the **orchestrator**. It finds the step, asks which agents develop, builds each item in its own worktree, verifies it and merges it into the target branch.
4. Close items after integration, mandatory refactor and the scheduled independent reading. Delete completed plans. Keep lasting rationale in the designated concerns source when available. Preserve sources and standards.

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
- **`kb`:** Queries the selected knowledge bank.
- **`clean-code-tests`, `clean-code-coding`, `clean-code-refactoring`:** The same clean code rules for a language without its own family.

## Phase boundaries

---

**Decide only between phases; mid-phase, continue.**

| Boundary | Move | Why |
|---|---|---|
| Research → plan | Continue | The plan needs the research as its primary source |
| Plan approved → development | Clear, or start a new session | Hand off the approved plan or brief |
| One item → the next | Follow `Ajan kullanımı` and the context handoff rule | Worktree parallelism and parallel Red/Green are separate choices |
| Another tool or a colleague takes over | Hand off | Only when the work must travel |

## Answer

---

**Reply in the user's language in three short parts, then stop.**

- **Step:** Where the work stands and the evidence.
- **Next:** The skill to invoke and why.
- **Alternative:** One other route, only when there is a real one.
