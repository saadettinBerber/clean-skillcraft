---
name: next-step-core
description: Recommend the next skill from available project evidence without executing it.
---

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
