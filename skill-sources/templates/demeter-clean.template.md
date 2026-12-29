---
name: demeter-clean
description: Perform a read-only Law of Demeter, Tell Don't Ask and object-vs-data-structure audit (Clean Code Ch. 6) backed by verified primary-source citations. Distinct from running the law-of-demeter CLI static checker directly, and from clean-code-cited-review, which runs a broad critique. Use directly or from an orchestrator or reviewer when auditing encapsulation, delegation chains, hybrid classes or static-checker findings.
---

# Law of Demeter & objects Clean Code audit

Audit the requested diff, module or design strictly through the **Law of Demeter, Tell Don't Ask and object vs data-structure symmetry** lens (Clean Code Ch. 6) with verified primary-source citations. Classify true encapsulation defects separately from legitimate data structures, DTOs or fluent builders.

## Focused audit questions

- **Train wrecks & hidden chains:** Where do callers reach through strangers via chained calls, temporary variables, loop variables, streams, lambdas or method references to operate on internals?
- **Tell, Don't Ask & feature envy:** Where does a caller read multiple fields or statuses to make a decision that belongs inside the owning object or module?
- **Hybrid classes:** Which types mix domain behavior with state-exposing getters or setters that let callers bypass invariants?
- **SRP & cohesion check:** Would moving envied or chained behavior onto the existing owner mix unrelated responsibilities, disjoint state, or cross-concern formatting/reporting—preferring a cohesive collaborator/value object or narrow read boundary when it would?
- **Object vs data-structure anti-symmetry:** Are DTOs/records kept as pure data across boundaries while domain objects hide representation and expose behavior?
- **Static-checker findings (if supplied):** Are any checker exits, incomplete analyses or false-alarm candidates classified accurately without suggesting temporary-variable workarounds or blind forwarding getters?
- **Scope focus:** Stay on encapsulation, delegation and data/behavior boundaries; note unrelated naming, test or error-handling issues only briefly as out-of-scope follow-ups.

{{include:skill-sources/partials/clean-code/law-of-demeter.md}}

{{include:skill-sources/partials/clean-code/objects-and-data.md}}

{{core}}
