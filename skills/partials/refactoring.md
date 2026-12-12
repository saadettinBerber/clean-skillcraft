## Refactor at the assigned point

---

**Use this checklist only for a standalone refactoring request or a scheduled point. Start on passing tests.**

- Match each covered work item by its complete ID, including the Git username in `D<n>-<git-username>`. Preserve it in evidence and reports.
- For a planned refactor, read the scheduled scope and base from the `R<n>` step in `Çalışma sırası` and its linked plan, or the assigned brief. Use the selected coding, language and concern rules to evaluate each level. Include the whole range since that base when Green changes were committed earlier.

- Make one change at a time and run the tests after each.
- Walk the levels in order: variable, function, type, logic, logging. Each level checks all changes covered by this refactor point, its tests and their callers.
- At each level, also apply the family's additions for that level.
- Change no behavior. A checklist item that needs new behavior becomes a new journey.
- **Prompt:** A refactor brief, inline or from `docs/plans/sub-agent/` starts with the **refactoring skill**'s command and is the whole plan: open no plan file, `docs/decision.md` or external sources, refactor only its scope in `refactor(<scope>): ...` commits, report each criteria row with its evidence and tick no box.

## Variable

---

**A name tells its purpose; a value tells its meaning.**

- [ ] **Intent:** The name says why it exists and how it is used; no abbreviation, encoding or type prefix.
- [ ] **Truth:** The name does not mislead and two names differ in meaning, not by number or noise word.
- [ ] **Domain:** Business values use the problem's words; technical values use the solution's words.
- [ ] **Scope:** Name length follows scope: short in a small block, long and searchable across a type.
- [ ] **Constant:** Magic numbers and strings become named constants; a fixed set of values becomes an enum.
- [ ] **Explanation:** A complex expression is split into variables whose names explain each step.
- [ ] **Placement:** A variable is declared next to its first use.

## Function

---

**A function is small, does one thing and says what it does.**

- [ ] **Size:** Keep the body focused and respect the project’s size limits.
- [ ] **One thing:** It does one thing, at one level of abstraction; callers sit above their helpers.
- [ ] **Name:** The name says what it does, including any side effect.
- [ ] **Arguments:** At most three; no flag or output argument; related arguments form an object.
- [ ] **Command or query:** It either changes state or answers a question, never both; no hidden side effect.
- [ ] **Errors:** Failure uses the language's error mechanism, not `false` or a code; error handling is its own function.
- [ ] **Conditions:** Conditions are positive, named and encapsulated; boundary arithmetic lives in one place.
- [ ] **Type switches:** A branch on type repeated in several places becomes polymorphism.
- [ ] **Order:** Calls that must run in order show it through their arguments and results.
- [ ] **Dead code:** Unused functions, branches and parameters are deleted.

## Type

---

**A type has one responsibility and hides how it does it.**

- [ ] **Responsibility:** For each type in scope, write its description in about 25 words without “if”, “and”, “or”, “but” and compare it with the research's description. A description that needs them shows a second responsibility.
- [ ] **Reason to change:** Each changed type serves one concern; two concerns mean two reasons to change.
- [ ] **Cohesion:** For each changed type, list which methods use which fields. Fields only a few methods use point to a type waiting to split out.
- [ ] **Order and access:** Constants, fields, public methods, then their private helpers; everything as private as it can be.
- [ ] **State:** Data is immutable unless it must change.
- [ ] **Dependencies:** Collaborators are injected and named by the need, not by a concrete type; change is added by extension.
- [ ] **Reuse:** Composition is preferred to inheritance; a base type knows nothing of its derivatives.
- [ ] **Envy and navigation:** A method uses its own type's data, not another object's; no chains through other objects.
- [ ] **Interface:** The public surface is small; a static or free function is used only where no polymorphism is wanted.

## Logic

---

**Each business rule is decided in one place, and every place that applies it agrees.**

- [ ] **One decision:** The business rule is decided in one place; no copy elsewhere.
- [ ] **Same way:** Similar cases are handled the same way and with the same words.
- [ ] **Boundaries:** Every place that applies the rule treats its boundaries the same way.
- [ ] **Location:** The rule sits where a reader looks for it.
- [ ] **Expected behavior:** Behavior another developer would reasonably expect is there.
- [ ] **Dependencies:** A module that relies on another's rule asks it; it does not assume it.
- [ ] **Precision:** Money, time, rounding, nulls and concurrency are handled on purpose.
- [ ] **Agreement:** Code, tests and the documented concern say the same thing; a difference is fixed in scope or reported.

## Logging

---

**A log says what happened, helps the next reader fix it and leaks nothing.**

- [ ] **Convention:** Logs follow the project's logging guidance: library, levels and format. Nothing is printed straight to standard output or error.
- [ ] **Events:** Failures, input validation failures, authentication and authorization failures and higher-risk actions are logged; a query method logs nothing.
- [ ] **Content:** The message names the operation and the failure, with enough data to reproduce it and the project's fields for when, where, who and what.
- [ ] **Caught errors:** A caught error is handled or passed on, never swallowed silently.
- [ ] **Excluded data:** No passwords, access tokens, session ids, keys, connection strings, bank or card data or sensitive personal data; mask or hash them when they are needed.
- [ ] **Injection:** Messages use constant templates with placeholders, not concatenation; values from users are encoded against CR, LF and delimiters.
- [ ] **Boundary:** The logging library is used through the project's own convention; a new library is learned with learning tests first.
- [ ] **Verification:** A log the plan names is checked by a test.

## Verify the refactor

- Check affected tests and whole changed units, including test code, over the recorded range. For standalone work establish the baseline before editing and include the requested changes.
- Relate each finding to the principle it affects. Fix warnings or record the reason for keeping them. Apply an approved exception only at the narrowest scope.
- A regression requires a fix or a revert and a new verification. Return new behavior to planning for a separate Red step.
- Fix adjacent issues only inside the approved scope while preserving behavior. Report other candidates separately.
- Report changes by checklist level, each changed type’s responsibility, the test and change check evidence, remaining risks and reasons. Record a no-change result when appropriate.
