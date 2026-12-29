---
name: naming-clean
description: Perform a read-only meaningful-names and small-focused-functions audit (Clean Code Ch. 2–3) backed by verified primary-source citations. Distinct from clean-code-formatting, which edits code layout, and from clean-code-cited-review, which runs a broad critique. Use directly or from an orchestrator or reviewer when auditing identifiers, function boundaries, abstraction levels, side effects or parameter design.
---

# Naming & functions Clean Code audit

Audit the requested diff, file(s) or design strictly through the **meaningful names and small focused functions** lens (Clean Code Ch. 2–3) with verified primary-source citations. Keep every finding tied to reader comprehension, searchability or contract surprise.

## Focused audit questions

- **Intention-revealing names:** Do names explain why an entity exists, what it represents and how it is used—without relying on comments, mental mapping or encoded noise?
- **Searchable & meaningfully distinct:** Are important constants and concepts searchable by name, and do nearby identifiers clearly distinguish different meanings instead of using vague suffixes or synonyms?
- **Consistent team vocabulary:** Is one domain term used consistently for one concept across modules, types and functions (no drifting synonyms for the same concept or overloaded terms for different ones)?
- **Single level of abstraction & size:** Does each function do one cohesive thing at a consistent level of abstraction so callers can read it top-down without jumping between policy and low-level mechanics?
- **Hidden side effects & command-query separation:** Do function names hide state mutations, I/O or global effects, or mix returning queried state with mutating it?
- **Parameter lists:** Are parameter lists short and clear, avoiding confusing adjacent arguments of the same type or flag arguments that split a function into two unrelated behaviors?
- **Scope focus:** Stay on names, function boundaries, abstraction levels, side effects and parameter design; defer unrelated concurrency, error-handling or test-suite critiques unless they directly cause a naming/contract lie.

{{include:skill-sources/partials/clean-code/names-and-functions.md}}

{{core}}
