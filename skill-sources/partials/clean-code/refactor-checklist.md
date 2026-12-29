### Variable

---

**A name tells its purpose; a value tells its meaning.**

- [ ] **Intent:** The name says why it exists and how it is used; no abbreviation, encoding or type prefix.
- [ ] **Truth:** The name does not mislead and two names differ in meaning, not by number or noise word.
- [ ] **Domain:** Business values use the problem's words; technical values use the solution's words.
- [ ] **Values:** Preserve the type or validation that keeps invalid values out. Check which guarantees survive conversion to an unrestricted value. If 500 ms becomes zero whole seconds, does the consumer read zero as “never expire”?
- [ ] **Scope:** Name length follows scope: short in a small block, long and searchable across a type.
- [ ] **Constant:** Magic numbers and strings become named constants; a fixed set of values becomes an enum.
- [ ] **Explanation:** A complex expression is split into variables whose names explain each step.
- [ ] **Placement:** A variable is declared next to its first use.

### Function

---

**A function is small, does one thing and says what it does.**

- [ ] **Size:** Keep the body focused and respect the project’s size limits.
- [ ] **One thing:** It does one thing, at one level of abstraction; callers sit above their helpers.
- [ ] **Name:** The name says what it does, including any side effect.
- [ ] **Arguments:** Prefer few inputs (`F1`). Ban `boolean`, `enum`, and `int` selector/flag arguments (`F3`/`G15`) except pure stored values/setters, and avoid output parameters (`F2`). Preserve required contracts and group only related inputs.
- [ ] **Command or query:** Flag every non-`void` mutating or I/O method (CQS). Split commands from queries; narrowly justify explicit atomic CAS, queue, or race-preventing transitions.
- [ ] **Errors:** Use the language’s failure mechanism. Start error-handling functions with `try` and end with `catch`/`finally` with no mixed setup/trailing logic or mutable `try`/`catch`/`finally` flags; extract happy-path helpers (Ch. 3, pp. 46–47). Preserve the cause, cleanup and caller-visible distinction between failure, absence and a valid negative answer.
- [ ] **Conditions:** Conditions are positive, named and encapsulated (`G28`/`G29`). Audit every `!` condition, especially with `else` or repeated lone `if (!flag)`; keep boundary arithmetic in one place.
- [ ] **Type switches:** Consolidate repeated decisions about the same alternatives in their natural owner.
- [ ] **Order:** Calls that require prior steps accept evidence of those steps or reject invalid order. Can an alternate path such as a payment retry skip authorization?
- [ ] **Dead code:** Unused functions, branches, parameters (`F4`), and commented-out code (`C5`) are deleted.

### Type

---

**A type has one responsibility and hides how it does it.**

- [ ] **Responsibility:** For each type in scope, summarize its responsibility in about 25 words. Compare with the supplied description when available and explain any change. For any class near ~85–100% of a configured cap, check for boolean-flag compression or disjoint field clusters before clearing it.
- [ ] **Reason to change:** Each changed type serves one concern; two concerns mean two reasons to change.
- [ ] **Cohesion:** For each changed type, list which methods use which fields. Fields only a few methods use point to a type waiting to split out.
- [ ] **Order and access:** Follow the language’s declaration rules and keep visibility narrow.
- [ ] **State:** Construction, restoration and updates preserve valid states. Can a setter or a returned collection bypass validation? For example, can a caller add an invalid line to an order without calling its validation method? Keep data immutable unless it must change.
- [ ] **Dependencies:** Collaborators are visible and named for the need. Introduce an abstraction where real variation requires one.
- [ ] **Reuse:** Composition is preferred to inheritance; a base type knows nothing of its derivatives.
- [ ] **Envy and navigation:** A method uses its own type's data, not another object's; no chains through other objects. When resolving envy or chains, check **Reason to change** and **Cohesion**: keep the owner cohesive or extract a cohesive collaborator rather than dumping unrelated concerns onto one type.
- [ ] **Interface:** Keep the public surface focused. Prefer a simple function when no polymorphism is needed.

### Logic

---

**Each business rule is decided in one place, and every place that applies it agrees.**

- [ ] **One decision:** All paths reach the rule's owner, including concurrent writes when relevant. Verify that moving or combining code preserved enforcement and its regression checks.
- [ ] **Same way:** Similar cases are handled the same way and with the same words.
- [ ] **Boundaries:** Compare inputs just below, at and above the limit across entry points. Share a predicate only when import and edit enforce the same rule. Report any disagreement that would require changing accepted inputs.
- [ ] **Location:** The rule sits where a reader looks for it.
- [ ] **Expected behavior:** Preserve existing observable behavior. Report a suspected omission separately.
- [ ] **Dependencies:** A module that relies on another's rule asks its owner. Check that moving code preserved dependency direction and kept vendor details behind the intended boundary.
- [ ] **Precision:** Preserve money, time and rounding rules and the meaning of missing and null values. For concurrent paths, check that extraction preserved the atomic operation and lock order.
- [ ] **Lifecycle** — For relevant risks, compare the old and new transaction boundaries, recovery paths, resource limits and disposal order. Check early returns and ownership transfers against the same evidence.
- [ ] **Agreement:** Code, tests, comments/API documentation (`C2` post-refactor accuracy), and the documented concern say the same thing; no compiler or lint safety is overridden or suppressed without justification (`G4`). A difference is fixed in scope or reported.

### Logging

---

**A log says what happened, helps the next reader fix it and leaks nothing.**

- [ ] **Convention:** Follow the project’s logging library, levels and format. Keep user-facing output separate from diagnostic logging.
- [ ] **Events:** Check required events at their owning boundary. Avoid duplicate messages and report gaps that need a behavior change.
- [ ] **Content:** The message names the operation and the failure, with enough data to reproduce it and the project's fields for when, where, who and what.
- [ ] **Caught errors:** A caught error is handled or passed on, never swallowed silently.
- [ ] **Excluded data:** Check that all affected logging paths use the project's exclusion or redaction policy, including failure paths. Keep credentials, tokens, keys and sensitive personal or financial data out of logs.
- [ ] **Injection:** Messages use constant templates with placeholders, not concatenation; values from users are encoded against CR, LF and delimiters.
- [ ] **Boundary:** The logging library is used through the project's own convention; a new library is learned with learning tests first.
- [ ] **Verification:** Check required logging behavior with tests.
