---
name: next-step-core
description: Recommend the next skill from available project evidence without executing it.
---

## Recommend a single next action

Use the family table for actual skill names. For an approved item, recommend the developer for direct work and the orchestrator for delegated work or integration. Keep the selected agent reuse policy. If a required decision is pending, name that decision instead of starting another review.

For a standalone request, match the user's purpose first.

| Purpose | Skill |
|---|---|
| Explain existing code | `codebase-research` |
| Evaluate a design | Research skill |
| Prepare a plan or review an existing plan | Planner or plan review, respectively |
| Simplify working code while preserving behavior | Refactoring skill |
| Assess whether tests tell the story independently | `clean-code-test-readability` |
| Write tests, implement or refactor outside a language family | `clean-code-tests`, `clean-code-coding` or `clean-code-refactoring` |

Read the relevant skill before describing unfamiliar behavior or suggesting a skipped step. Answer in the user's language with the current step, supporting evidence and one next action. Give an alternative only when the choice matters. Stop without running the suggested action.
