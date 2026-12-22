---
name: clean-code-refactoring
description: Coordinate production and test refactoring in one behavior-preserving review or scheduled refactor. Use when the scope covers both code and tests.
---

{{core}}

## Coordinate production and test refactoring

Assess both checklists at the same planned point with one baseline and one report. Keep the current assignment unless the plan delegates work. Start with the test pass when unclear tests obscure the behavior. Otherwise use the existing tests to guide production changes.

Keep the two kinds of edits separate. Verify the first pass before starting the second. At the end, confirm both the observable behavior and the suite's ability to catch the same defects. Record the outcome of each pass, including a justified no-change result.
