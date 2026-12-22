---
name: rust-next-step
description: Say where a Rust change stands and which skill comes next - a router over the Rust and clean code skills. Recommends and stops. Use when the user invokes rust-next-step.
disable-model-invocation: true
---

# Rust next step

Inspect existing evidence only. Do not edit files, launch agents, run checks, invoke other skills or change Git state.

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

## Recommend a single next action

Use the family table for actual skill names. For an approved free-form plan awaiting repository templates, recommend the **Plan formatter** (`plan-formatter`) before execution or delegation. For an approved item, recommend the sequential developer for direct work, the **Red developer** or **Green developer** (`*-developer-red` / `*-developer-green`) for isolated parallel Red or Green steps, and the **Orchestrator** for delegated work or integration. Keep the selected agent reuse policy. If a required decision is pending, name that decision instead of starting another review.

For a standalone request, match the user's purpose first.

| Purpose | Skill |
|---|---|
| Explain existing code | `codebase-research` |
| Evaluate a design | Research skill |
| Prepare a plan or review an existing plan | Planner or plan review, respectively |
| Format an approved plan into repository decision, plan and brief templates | `plan-formatter` |
| Write or audit a root or nested `AGENTS.md` guide | `agents-md` (or `agents-md-dev-launcher` for `dev-launcher` projects) |
| Draft, update or audit a standalone sub-agent brief | `sub-agent-brief` (general tasks) or `sub-agent-brief-development` (TDD/Refactor/Blind-read briefs) |
| Write only a failing Red test or only a Green implementation for an isolated parallel step | Red developer or Green developer, respectively |
| Refactor only production code with behavior and tests fixed | `clean-code-production-refactoring` |
| Refactor existing tests, fixtures or assertions with production code fixed | `clean-code-test-refactoring` |
| Refactor both production code and tests | Refactoring skill for this family, otherwise `clean-code-refactoring` |
| Assess whether tests tell the story independently | `clean-code-test-readability` |
| Write behavior tests or implement production behavior outside a language family | `clean-code-tests` or `clean-code-coding`, respectively |

Read the relevant skill before describing unfamiliar behavior or suggesting a skipped step. Answer in the user's language with the current step, supporting evidence and one next action. Give an alternative only when the choice matters. Stop without running the suggested action.
