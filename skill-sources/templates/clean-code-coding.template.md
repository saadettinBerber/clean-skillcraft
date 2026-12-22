---
name: clean-code-coding
description: Implement production behavior with focused functions and explicit contracts for state, missing values, failures and concurrent access.
---

{{core}}

## Implement the agreed behavior

Use the approved scope, existing contracts and the project's language conventions. For standalone implementation, check the affected paths and report the results. When a workflow supplies a verification step, perform those checks there.

### Names and responsibilities

- Use domain vocabulary and meaningful units. Prefer `timeoutSeconds` to `timeout` when the unit would be ambiguous. Let context carry its share of the name, as in `customer.address`.
- Name operations for their effects and constants for their meaning. For example, `sendInvoices(pendingInvoices)` and `MAX_DELIVERY_ATTEMPTS` explain what changes and what limits it.
- Keep a function at one level of detail. When branches multiply or nest, separate independent decisions, name complex conditions such as `isEligibleForDiscount(order)` and use early returns where they clarify the flow. Prefer positive conditions.
- Before adding another branch for the same alternatives, find the owner of that decision. Share behavior that changes for the same reason. Keep independent concepts separate even when they currently look alike.
- Extract a helper when it names a useful concept. Use a strategy, factory or other pattern only when it clarifies a concrete variation.

### Inputs and effects

- Prefer no arguments for an operation on owned state, one for a transformation and two for a natural pair. Reconsider the responsibility at three inputs. Keep a longer signature only for a compelling contract or project requirement.
- Group a circle's coordinates into a center point and pass the radius separately. Avoid bundles of unrelated values and hidden global dependencies.
- Replace ambiguous flags for distinct actions with named operations. Return transformation results directly when the language and contract allow.
- Separate queries from commands. Preserve required atomic operations and expose their effects. Express necessary ordering by passing one result into the next operation.

{{include:skill-sources/partials/clean-code/objects-and-data.md}}

{{include:skill-sources/partials/clean-code/null-safety.md}}

{{include:skill-sources/partials/clean-code/error-handling.md}}

{{include:skill-sources/partials/clean-code/concurrency.md}}
