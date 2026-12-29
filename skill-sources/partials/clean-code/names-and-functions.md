### Names and responsibilities

- Use intention-revealing, pronounceable, searchable names rooted in domain vocabulary and meaningful units (Clean Code Ch. 2, pp. 18–23; Ch. 17 `N1–N7`). Prefer `timeoutSeconds` to `timeout` when the unit would be ambiguous. Avoid cute jokes, mental mapping, and gratuitous context — let the owning type carry its share, as in `customer.address` (Ch. 2, pp. 25–30).
- Name types with noun phrases and flag vague grab-bag names (`Manager`, `Processor`, `Data`, `Info`, `Helper`, `Utils`). Name operations with verb phrases, and predicates with `is`, `has`, or `can` (Ch. 2, p. 25). Name constants for their meaning, as in `MAX_DELIVERY_ATTEMPTS`.
- Match the name to the abstraction level (`N2`, p. 311) and disclose every side effect in the name (`G20`/`N7`, pp. 44, 297, 312–313). For example, `sendInvoices(pendingInvoices)` explains what changes.
- Keep each function focused on one responsibility at a single level of abstraction (`G34`, pp. 36–37, 304–306). Extract a helper when it names a useful concept; find the owner before adding another branch for the same alternatives; share behavior that changes for the same reason while keeping independent concepts separate.
- Express required temporal ordering physically in types, return values, or arguments so callers cannot invoke steps out of order (`G31`, pp. 302–303).
- Do not thread mutable local control-flow flags (for example, `boolean persisted = false` or `boolean paused = false`) across `try`/`catch`/`finally` blocks. Restructure into outcome-bearing helpers, early returns, or explicit branches.
- Prefer positive, encapsulated conditionals (`G28`/`G29`, pp. 301–302). Name complex predicates such as `isEligibleForDiscount(order)` and inspect every `!` condition — especially `if (!flag) ... else ...` and repeated lone `if (!flag)` checks.
- Delete dead functions, branches, and unused parameters (`F4`, p. 288).

### Inputs and effects

- Keep parameter lists short (`F1`, pp. 40, 43, 288): prefer zero arguments for operations on owned state, one for a transformation, and two for a natural pair. Reconsider the design at three inputs; group related values (such as a circle's center point separate from its radius) and avoid unrelated bundles or hidden globals.
- Ban flag and selector arguments (`F3`/`G15`, pp. 41, 288, 294–295): do not pass `boolean`, `enum`, or `int` parameters that branch into distinct behaviors inside the function. Split into separate named operations or polymorphic dispatch — never excuse a selector flag as "clear enough" or "unambiguous". Exclude pure stored values and setters (such as `setEnabled(boolean)` or value objects) that store the value rather than selecting a branch.
- Ban output arguments (`F2`, pp. 41, 45, 288). Return transformation results directly instead of mutating an input parameter; if an operation must mutate state, mutate its owning object.
- Enforce strict Command–Query Separation (Ch. 3, pp. 45–46): a function either mutates state / performs I/O or answers a query, never both. Flag every non-`void` mutating or I/O method regardless of its name. Narrowly allow explicit atomic CAS, queue, or terminal-state transitions (such as `compareAndSet` or `poll`) where returning the outcome prevents a TOCTOU race and is part of the contract.
