---
name: errors-clean
description: Perform a read-only error handling, exception boundary and null/absence safety audit (Clean Code Ch. 7) backed by verified primary-source citations. Distinct from clean-code-coding, which implements fixes, and from clean-code-cited-review, which runs a broad critique. Use directly or from an orchestrator or reviewer when auditing failure boundaries, extracted try/catch handling, Special Case modeling or null/absence safety.
---

# Error handling & null safety Clean Code audit

Audit the requested diff, module or design strictly through the **error handling and null/absence safety** lens (Clean Code Ch. 7) with verified primary-source citations. Focus on how failures and missing values cross boundaries, preserve context and avoid corrupting caller logic.

## Focused audit questions

- **Error boundaries & separation:** Are happy paths separated from recovery logic—with non-trivial `try/catch` blocks extracted into dedicated functions—and are errors handled where a meaningful decision is possible instead of swallowed or prematurely caught?
- **Domain vs infrastructure failures:** Are domain rejections clearly distinguished from dependency/infrastructure failures via error types or stable codes rather than display-text parsing?
- **Actionable, safe context:** Does each failure preserve its cause, failed operation and safe diagnostic context without leaking sensitive details?
- **Partial writes & cleanup:** Are multi-step writes atomic or reconcilable, and is resource acquisition paired with scoped cleanup on every exit path (including cancellation and cleanup failures)?
- **Null & absence semantics:** Are missing required values rejected at entry, do callers avoid passing `null` across function or constructor boundaries, are valid absences modeled explicitly (including Special Case objects where callers would otherwise repeat absence checks, and distinguishing omitted vs explicit `null` when meaningful), and are empty collections distinguishable from failed/unavailable lookups?
- **Scope focus:** Skip unrelated naming, SOLID or style findings unless they obscure failure paths or hide missing-value states.

{{include:skill-sources/partials/clean-code/error-handling.md}}

{{include:skill-sources/partials/clean-code/null-safety.md}}

{{core}}
