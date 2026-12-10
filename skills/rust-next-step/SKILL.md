---
name: rust-next-step
description: Say where a Rust change stands and which skill comes next - a router over the Rust and clean code skills. Recommends and stops. Use when the user invokes rust-next-step.
disable-model-invocation: true
---

# Rust next step

You don't remember every skill, so ask. This skill places the situation on a flow, names the next skill to invoke and stops. It runs nothing.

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
| Second book | Effective Rust: [effective-rust.com](https://effective-rust.com/), one page per item, in English |
| Types | Structs, enums and traits, with their `impl` blocks |
| Test | A `#[test]` function whose snake_case English name states the behavior; unit tests sit in the module's `#[cfg(test)] mod tests`, tests through the public API under `tests/` |
| Source reference | `src/file.rs:42` |
| Build | Cargo |

- **Change check (`rust-check`):** A local command that checks only the Rust code changed since `HEAD`, or since a given commit with `--since`, so old debt stays out of the way. It runs rustfmt and Clippy with Clean Code thresholds (function length, argument count, flag arguments, panics, printing, ignored results, wildcard imports). `--class` widens it to the whole changed files.
- **Final check (`rust-final`):** Runs once when the work ends, over everything changed since the branch's merge base, committed or not. It runs the whole test suite, then cargo-mutants, which finds code the tests do not really check. Surviving mutants are warnings, so it exits 1 only when it fails; a change to tests alone mutates nothing. It needs Cargo and cargo-mutants and leaves `Cargo.toml` untouched. When the branch did not start from the default branch, run `rust-final <base>`.
- **Missing command:** When a command is not installed, explain what it does and ask the user which checks take its place.
- **Second book:** Cite Effective Rust as `Effective Rust, Item N` with its page link. It is licensed CC BY-NC-ND 4.0: link and cite it; do not translate or copy its text.
- **Law of Demeter:** The `law-of-demeter` CLI reads only Java; check envy and navigation by hand.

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
