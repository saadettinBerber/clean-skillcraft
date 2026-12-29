---
name: first-clean
description: Perform a read-only FIRST test audit (Fast, Independent, Repeatable, Self-Validating, Timely — Clean Code Ch. 9) backed by verified primary-source citations. Distinct from clean-code-tests and clean-code-test-refactoring, which write or edit tests, and from clean-code-cited-review, which runs a broad critique. Use directly or from an orchestrator or reviewer when auditing test reliability, isolation, speed, assertion clarity or timeliness.
---

# FIRST Clean Code audit

Audit the requested test suite, diff or test design strictly through the **FIRST** lens (Clean Code Ch. 9) with verified primary-source citations. Stay on test reliability, isolation, speed, assertion clarity and timeliness; defer unrelated production-code findings unless they directly prevent FIRST compliance.

## Focused audit questions

- **Fast:** Does each test run at the fastest boundary capable of exposing its defect, without unnecessary I/O, sleeps or heavy wiring when a narrower seam works?
- **Independent:** Can every test run alone or in parallel in any order without shared mutable state, fixed ports/paths or leftover artifacts on failure?
- **Repeatable:** Are time, randomness, working directory, line endings, locale, time zone, environment variables and external inputs isolated so results match across supported environments?
- **Self-Validating:** Does each test assert an independently derived outcome with a failure message naming scenario, input, expected and actual values rather than requiring manual log inspection?
- **Timely:** For new or changed behavior, is there clear evidence of a pre-change failing test (or documented boundary gap), and do existing tests clearly protect observable behavior?
- **Scope focus:** Skip pure naming, formatting or production architecture critiques that do not affect FIRST properties; mention them briefly as out-of-scope follow-ups if material.

{{include:skill-sources/partials/clean-code/first.md}}

{{core}}
