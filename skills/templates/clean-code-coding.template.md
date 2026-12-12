---
name: clean-code-coding
description: Implement requested production behavior with clear names, focused functions, explicit effects and idiomatic failure handling.
---

{{core}}

## Implement the agreed behavior

Use the approved scope, existing contracts and the project's language conventions. For standalone implementation, check the affected paths and report the results. When a workflow supplies a verification step, perform those checks there.

### Names and responsibilities

- Use domain vocabulary and meaningful units. Prefer `timeoutSeconds` to `timeout` when the unit would be ambiguous. Let context carry its share of the name, as in `customer.address`.
- Name operations for their effects and constants for their meaning. For example, `sendInvoices(pendingInvoices)` and `MAX_DELIVERY_ATTEMPTS` explain what changes and what limits it.
- Keep a function at one level of detail. Name complex decisions such as `isEligibleForDiscount(order)`. Use positive conditions and early returns when they clarify the flow.
- Look for an existing owner of a repeated decision. Share behavior for the same reason to change. Keep independent concepts separate even when they currently look alike.
- Extract a helper when it names a useful concept. Use a strategy, factory or other pattern only when it clarifies a concrete variation.

### Inputs and effects

- Prefer no arguments for an operation on owned state, one for a transformation and two for a natural pair. Reconsider the responsibility at three inputs. Keep a longer signature only for a compelling contract or project requirement.
- Group a circle's coordinates into a center point and pass the radius separately. Avoid bundles of unrelated values and hidden global dependencies.
- Replace ambiguous flags for distinct actions with named operations. Return transformation results directly when the language and contract allow.
- Separate queries from commands. Preserve required atomic operations and expose their effects. Express necessary ordering by passing one result into the next operation.
- Convert untrusted input into a valid domain value at the owning boundary. Keep alternate constructors, deserialization and updates subject to the same rule. Let downstream code rely on the resulting guarantee instead of copying the validation.

### Failures

- Follow the language and project's error conventions. Keep recovery separate from the main flow. Include the failed operation and useful, safe context.
- Handle a failure where a meaningful response is possible. Otherwise propagate it with its cause. Preserve consistent state and release resources.
- Use empty values for valid absence. Make a failed operation distinguishable from a successful empty result.
