---
name: clean-code-production-refactoring
description: Review or refactor production code while keeping tests fixed. Diagnose code smells and complexity. Preserve behavior when improving names, functions, types, business rules, dependencies and logging.
---

{{core}}

{{include:skills/partials/refactor-common.md}}

## Refactor production code

Keep tests and their expectations fixed during this pass. Trace affected callers and check that each constraint still holds at its owning boundary. If a change requires a different contract or stronger tests, report that work separately. Summarize how responsibilities changed.

{{include:skills/partials/refactor-checklist.md}}

{{include:skills/partials/code-smells.md}}

{{include:skills/partials/complexity.md}}
