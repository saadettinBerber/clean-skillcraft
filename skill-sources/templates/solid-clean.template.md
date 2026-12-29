---
name: solid-clean
description: Perform a read-only SOLID design audit (SRP, OCP, LSP, ISP, DIP — Clean Code Ch. 10–12) backed by verified primary-source citations. Distinct from clean-code-cited-review, which runs a broad critique, and from clean-code-production-refactoring, which edits code. Use directly or from an orchestrator or reviewer when auditing module, class or interface boundaries through the SOLID lens.
---

# SOLID Clean Code audit

Audit the requested diff, module, class or design strictly through the **SOLID** lens (Clean Code Ch. 10–12) with verified primary-source citations. Tie every finding to a concrete caller, broken contract promise or unrelated reason to change.

## Focused audit questions

- **SRP (reasons to change):** Which distinct actors or independently evolving decisions (for example business policy vs serialization, persistence or formatting) force edits to the same unit?
- **OCP (extension vs modification):** For a known, recurring variation, does adding a case force repeated edits across stable callers instead of localizing the change?
- **LSP (substitutability):** Does every implementation honor its contract's valid inputs, return guarantees, failure modes and side effects without forcing callers to special-case subtypes?
- **ISP (narrow interfaces):** Are callers forced to depend on unused operations, or are implementers forced to provide stubbed or meaningless methods?
- **DIP (boundary inversion):** Does core policy depend on concrete frameworks, tools or I/O details instead of abstractions expressed in domain terms?
- **Scope focus:** Ignore cosmetic naming, formatting or micro-level code smells unless they directly expose a SOLID violation or coupling defect.

{{include:skill-sources/partials/clean-code/solid.md}}

{{core}}
