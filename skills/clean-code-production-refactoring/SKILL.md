---
name: clean-code-production-refactoring
description: Review or refactor production code while keeping tests fixed. Use for behavior-preserving changes to names, functions, types, business rules, dependencies and logging.
---

## Write for the next reader

Make the code’s purpose, behavior and boundaries understandable from its structure. Apply these principles within the requested role. A review reports evidence and recommendations without changing files.

- Use names that reveal intent and domain meaning.
- Give each part a clear responsibility.
- Make data flow, dependencies, and side effects easy to follow.
- Keep interfaces focused and contracts consistent; separate business rules from infrastructure.
- Add structure only when it clarifies a real need.

## Enforce constraints through software

For each important constraint, ask what prevents a caller who has never read the rule from breaking it, or what reliably exposes the violation. A comment, convention or written instruction alone cannot enforce a rule.

- Prefer a design that makes invalid states, calls or dependencies impossible through module boundaries, types or restricted construction.
- When validity depends on runtime data or shared state, enforce it at the boundary that owns the decision. Use an atomic operation or a storage constraint when concurrent writers can bypass a local check.
- Choose evidence that exercises the risk, such as a compiler diagnostic, an architecture check or a test of rejected input. Reuse effective guarantees. Add a new type or check only to close an identified gap.

## Make code read like an article

---

Start with the main behavior and unfold the details below. For a formatting-only request, preserve interfaces, behavior and test expectations.

- Give the file a name that works like a headline. The reader should recognize the subject before opening the file.

- Let the opening code explain the main behavior without requiring the reader to study implementation details first.

- Place supporting functions near and preferably below their callers, moving from the main idea to finer details.

- Preserve behavior and respect the language's definition and initialization order when arranging code.

- Use names and structure to explain the implementation. Do not add explanatory implementation comments. Preserve required public API documentation, legal notices and tool directives.

For example, put the invoice summary operation first. Keep the item-counting and display helpers nearby in the order the reader encounters them.

## Refactor on green

Use the relevant checklist for a requested review, a standalone refactor or a scheduled refactor point. During planned development wait for the agreed trigger. For a review, report findings and evidence without editing.

1. Identify the agreed scope, expected behavior and affected tests. Establish a passing baseline before edits. Report missing evidence or failing tests and resolve the baseline separately.
2. Inspect the applicable criteria across the recorded range. Explain findings with concrete examples. Identify criteria outside the scope and keep behavior changes separate.
3. Make one cohesive change at a time. Run the affected tests after each change. Fix or undo any regression from that change before continuing.
4. Report improvements, verification and remaining risks. If no edit was warranted, record what you checked and why the current design holds.

## Refactor production code

Keep tests and their expectations fixed during this pass. Trace affected callers and check that each constraint still holds at its owning boundary. If a change requires a different contract or stronger tests, report that work separately. Summarize how responsibilities changed.

### Variable

---

**A name tells its purpose; a value tells its meaning.**

- [ ] **Intent:** The name says why it exists and how it is used; no abbreviation, encoding or type prefix.
- [ ] **Truth:** The name does not mislead and two names differ in meaning, not by number or noise word.
- [ ] **Domain:** Business values use the problem's words; technical values use the solution's words.
- [ ] **Values:** Preserve the type or validation that keeps invalid values out. Check conversions back to unrestricted values for lost guarantees.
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
- [ ] **Arguments:** Prefer few inputs. Reconsider long signatures, flag arguments and output parameters. Preserve required contracts and group only related inputs.
- [ ] **Command or query:** Queries and commands are distinct. Any required atomic operation makes its effects explicit.
- [ ] **Errors:** Use the language’s failure mechanism. Keep failure distinct from absence or a valid negative answer.
- [ ] **Conditions:** Conditions are positive, named and encapsulated; boundary arithmetic lives in one place.
- [ ] **Type switches:** Consolidate repeated decisions about the same alternatives in their natural owner.
- [ ] **Order:** Calls that require prior steps accept evidence of those steps or reject invalid order. Check whether another entry point can skip a prerequisite.
- [ ] **Dead code:** Unused functions, branches and parameters are deleted.

### Type

---

**A type has one responsibility and hides how it does it.**

- [ ] **Responsibility:** For each type in scope, summarize its responsibility in about 25 words. Compare with the supplied description when available and explain any change.
- [ ] **Reason to change:** Each changed type serves one concern; two concerns mean two reasons to change.
- [ ] **Cohesion:** For each changed type, list which methods use which fields. Fields only a few methods use point to a type waiting to split out.
- [ ] **Order and access:** Follow the language’s declaration rules and keep visibility narrow.
- [ ] **State:** Construction, restoration and updates preserve valid states. Keep data immutable unless it must change.
- [ ] **Dependencies:** Collaborators are visible and named for the need. Introduce an abstraction where real variation requires one.
- [ ] **Reuse:** Composition is preferred to inheritance; a base type knows nothing of its derivatives.
- [ ] **Envy and navigation:** A method uses its own type's data, not another object's; no chains through other objects.
- [ ] **Interface:** Keep the public surface focused. Prefer a simple function when no polymorphism is needed.

### Logic

---

**Each business rule is decided in one place, and every place that applies it agrees.**

- [ ] **One decision:** All paths reach the rule's owner, including concurrent writes when relevant. Verify that moving or combining code preserved enforcement and its regression checks.
- [ ] **Same way:** Similar cases are handled the same way and with the same words.
- [ ] **Boundaries:** Every place that applies the rule treats its boundaries the same way.
- [ ] **Location:** The rule sits where a reader looks for it.
- [ ] **Expected behavior:** Preserve existing observable behavior. Report a suspected omission separately.
- [ ] **Dependencies:** A module that relies on another's rule asks it; it does not assume it.
- [ ] **Precision:** Money, time, rounding, nulls and concurrency are handled on purpose.
- [ ] **Agreement:** Code, tests and the documented concern say the same thing; a difference is fixed in scope or reported.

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
