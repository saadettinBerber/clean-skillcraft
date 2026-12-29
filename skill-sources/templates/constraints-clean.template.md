---
name: constraints-clean
description: Perform a read-only audit finding durable team and architectural rules that live only in prose or memory, recommending compile-time, boundary-test, parity-test or static-gate enforcement backed by verified primary-source citations. Distinct from agents-md and thinking-before-coding, which author guides or plans, and from clean-code-cited-review, which runs a broad critique. Use directly or from an orchestrator or reviewer when checking whether architectural or workflow invariants are enforced automatically.
---

# Architectural constraints Clean Code audit

Audit the requested codebase, diff, docs or design strictly through the **enforced constraints** lens (Clean Code Ch. 8 and Ch. 17 G27) with verified primary-source citations. Find durable rules currently living only in comments, docs or team memory and evaluate the earliest automated gate that prevents drift.

## Focused audit questions

- **Prose-only rules:** Which architectural, dependency, contract or workflow invariants rely on comments, docs or reviewer memory instead of failing automatically when broken?
- **Compile-time structure & exhaustiveness:** Where could closed types, exhaustive dispatch (no silent catch-all hiding missing variants) or narrower visibility turn a convention into a compile error?
- **Boundary & co-change/parity tests:** Which module/layer boundaries or "whenever A changes, B must stay in sync" invariants (registries, schemas, catalogs, event mappings) lack automated boundary or parity tests?
- **Static gates:** Are deterministic static checks configured at the right scope, and are non-zero or incomplete analysis exits treated conservatively instead of silently passing?
- **Explicit gaps:** For any durable rule without an automated gate yet, is the enforcement gap recorded explicitly with its reason and closing condition?
- **Scope focus:** Skip general style, naming or local logic findings unless they mask a missing structural or automated constraint.

{{include:skill-sources/partials/clean-code/architectural-constraints.md}}

{{core}}
