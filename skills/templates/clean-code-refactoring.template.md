---
name: clean-code-refactoring
description: Review or simplify production code and tests using a behavior-preserving checklist. Verify the affected behavior after each change.
---

{{core}}

## Refactor production code and tests

Use this checklist for a requested review, standalone refactor or a scheduled refactor point. A review ends with findings. During planned development, wait for the agreed trigger before applying the checklist.

1. Establish the scope, expected behavior and passing test baseline. Report a missing baseline or failing tests before attempting behavior-preserving edits.
2. Review variables, functions, types, logic and logging across the affected code, tests and callers. Explain each finding with evidence. Mark irrelevant criteria explicitly.
3. Make one cohesive change at a time. Run affected tests after each change. Fix or revert a regression before continuing. Report new behavior or work outside the scope separately.
4. Summarize the resulting responsibilities, improvements, verification and remaining risks. Record a no-change assessment when appropriate.

{{include:skills/partials/refactor-checklist.md}}
