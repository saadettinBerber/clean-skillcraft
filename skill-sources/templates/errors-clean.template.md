---
name: errors-clean
description: Perform a read-only error handling, exception boundary and null/absence safety audit (Clean Code Ch. 7) backed by verified primary-source citations. Distinct from clean-code-coding, which implements fixes, and from clean-code-cited-review, which runs a broad critique. Use when the user invokes errors-clean.
disable-model-invocation: true
---

# Error handling & null safety Clean Code audit

Audit the requested diff, module or design strictly through the **error handling and null/absence safety** lens (Clean Code Ch. 7) with verified primary-source citations. Focus on how failures and missing values cross boundaries, preserve context and avoid corrupting caller logic.

## Focused audit questions

- **Error boundaries & separation:** Are happy paths separated from recovery logic, and are errors handled where a meaningful decision is possible instead of swallowed or prematurely caught?
- **Domain vs infrastructure failures:** Are domain rejections clearly distinguished from dependency/infrastructure failures via error types or stable codes rather than display-text parsing?
- **Actionable, safe context:** Does each failure preserve its cause, failed operation and safe diagnostic context without leaking sensitive details?
- **Partial writes & cleanup:** Are multi-step writes atomic or reconcilable, and is resource acquisition paired with scoped cleanup on every exit path (including cancellation and cleanup failures)?
- **Null & absence semantics:** Are missing required values rejected at entry, valid absences modeled explicitly (distinguishing omitted vs explicit `null` when meaningful), and empty collections distinguishable from failed/unavailable lookups?
- **Scope focus:** Skip unrelated naming, SOLID or style findings unless they obscure failure paths or hide missing-value states.

{{include:skill-sources/partials/clean-code/error-handling.md}}

{{include:skill-sources/partials/clean-code/null-safety.md}}

{{core}}
