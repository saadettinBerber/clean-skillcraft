---
name: java-refactoring
description: Refactor Java production code and tests on green using the full checklist and selected project sources. Verify with java-check. Use for Java refactoring or when a planned refactor is due.
---

# Write for the next reader

Make the code's purpose, behavior, and boundaries understandable without comments.

- Use names that reveal intent and domain meaning.
- Give each part a clear responsibility.
- Make data flow, dependencies, and side effects easy to follow.
- Keep interfaces focused and contracts consistent; separate business rules from infrastructure.
- Add structure only when it clarifies a real need.

## Make code read like an article

---

**Start with the headline and main idea; unfold the details below. Never write code comments.**

- Give the file a name that works like a newspaper headline: the reader should recognize its subject before opening it.

- Let the opening code explain the main behavior without requiring the reader to study implementation details first.

- Place supporting functions near and preferably below their callers, moving from the main idea to finer details.

- Preserve behavior and respect the language's definition and initialization order when arranging code.

**Example situation:** `invoice_summary.py` produces a short invoice summary. Each invoice has a number and a list of items with quantities. The summary shows the invoice number and total quantity.

```python
def summarize_invoice(invoice):
    item_count = count_items(invoice["items"])
    return format_summary(invoice["number"], item_count)


def count_items(items):
    return sum(item["quantity"] for item in items)


def format_summary(invoice_number, item_count):
    return f"Invoice {invoice_number}: {item_count} items"
```

The file name gives the subject. `summarize_invoice` gives the main idea. The functions below explain how the quantity is counted and the summary is written.

## Refactor production code and tests

---

**Review production code and tests for improvements.**

Simplify them using clean code principles, preserve behavior, and keep tests passing.

## Java family

---

**Role names in this skill stand for these Java skills, commands and conventions.**

| Role | Java |
|---|---|
| Research skill | `java-thinking-before-coding` |
| Planner | `java-planner` |
| Plan review | `java-plan-review` |
| Refactoring skill | `java-refactoring` |
| Developer | `java-developer` |
| Orchestrator | `java-orchestrator` |
| Next-step skill | `java-next-step` |
| Change check | `java-check` |
| Final check | `java-final` |
| Types | Classes, records, enums and interfaces |
| Test | A JUnit 5 method; `@DisplayName` holds a Turkish sentence of the behavior |
| Source reference | `File.java:42` |
| Build | Maven |

- **Change check (`java-check`):** A local command that checks only the Java code changed since `HEAD`, or since a given commit with `--since`, so old debt stays out of the way. It runs Checkstyle rules (method length, parameter count, negative conditions, command-query separation, class size, test rules) and the Law of Demeter check. `--class` widens it to whole changed classes.
- **Final check (`java-final`):** Runs once when the work ends, over every class the branch changed. Error Prone finds compile-time bug patterns; PIT mutation testing finds code the tests do not really check. It needs Maven and leaves `pom.xml` untouched. When the branch did not start from the default branch, run `java-final <base>`.
- **Missing command:** When a command is not installed, explain what it does and ask the user which checks take its place.

## Project sources

---

**Apply Clean Code principles in every project. Let the user and the project identify the sources.**

- Use names that reveal intent, focused responsibilities and explicit boundaries. Keep related behavior together, dependencies visible and tests readable.
- Resolve each topic independently from the current conversation, applicable `AGENTS.md` and any existing `decision.md` (including `docs/decision.md`). Respect explicit task choices and the scope of project rules. Ask about an unresolved conflict only if it affects the decision.
- A decision file, external reference and knowledge bank are all optional. Never create a file just to discover sources. With no specified source, use the code, tests and these principles. Distinguish observations from inferences and state any consequential gaps.
- If a selected source is unavailable, report the gap. Continue independent work without inventing a replacement, citation or bank alias.

**Verify only the selected references.**

- **Markdown or URL** — Read the relevant section and linked definitions. Cite the actual path or URL, heading and revision where relevant. Follow incoming references to assess impact.
- **Knowledge bank** — Only for a selected `kb` source, use `kb "<bank>" search "<topic>"` and `kb "<bank>" show <id>`. Read the node's Markdown under `${XDG_DATA_HOME:-$HOME/.local/share}/knowledge-bank/<bank>/` for the rule. Cite the bank and node ID.
  - For project concerns use `dependents <id>`. Check `stale` when the bank tracks code. Verify affected paths and tests against the working revision.
- **Handoff** — The main agent passes relevant rules, boundaries and verified locations in each scoped brief. A developer or refactor agent with such a brief uses it alone. The orchestrator rechecks relevant evidence at integration.
- **Closure** — Update only a designated writable project concerns source. Verify Markdown links or edit the bank node and run `kb "<bank>" render` if configured. For read-only sources, report proposed updates. Leave reference material unchanged.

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

- [ ] **Size:** The body fits in a few lines; the **change check** reports the limits.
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

## Run the change check

---

**Run the change check after the checklist; run it with `--class` when the type is done.**

- **What it is:** The family table names it and says what it runs. When it is not installed, ask the user which checks take its place.
- **Range:** For an explicit refactor point use `--class --since <recorded base>` over the whole range, including committed Green changes. Check the tests of all covered items. Without a plan, the default check covers local changes since `HEAD`.
- **`--class`:** Checks whole changed types, including test types. Run it when the work item ends or when the task is to refactor a type.
- **`--since <commit>`:** Adds the changes committed after that commit. When red and green are already committed, refactor checks from the commit before red; the item's end checks from the branch base.
- **Warnings:** Read the warning log when present. Fix each warning or record why it stays. The family's findings table maps each finding to its level and rule.

## Return

---

**Refactor ends with green tests and a clean change check.**

- **Test broke:** Fix or revert the last change; go back to green.
- **New behavior needed:** Stop refactoring; open a new journey that starts with red.
- **Notable issue outside the journey:** Fix it only inside the approved refactor scope while preserving behavior. Report anything else as a candidate item.
- **Report:** Explain the principle and evidence for each finding. Cite selected project sources when available. Report what changed at each level, each changed type's description, the change check result and what was left, with the reason.

## Java additions

---

**Apply each addition with the checklist item it names.**

| Level · item | Java | Principle |
|---|---|---|
| Variable · Constant | A fixed set of values becomes an `enum`, not `int` or `String` constants | Domain values |
| Function · Errors | Failure is an exception; the `try` body is its own method | Error handling |
| Type · Order and access | Members are `private` unless a caller needs more | Encapsulation |
| Type · State | Fields are `final` where possible; the object is immutable unless it must change | Immutability |
| Type · Dependencies | Collaborators come in through the constructor | Dependency inversion |
| Type · Reuse | A class wraps another instead of extending it | Composition |
| Logging · Convention | No `System.out` or `System.err` | Logging boundary |
| Logging · Content | The exception message holds the values that caused the failure | Error context |
| Logging · Caught errors | A caught exception is handled or passed on | Error handling |
| Logging · Injection | Use the logger's placeholders; encode user values | Log injection |

## java-check findings

---

**Each `java-check` finding points to a checklist level and its rule.**

- **Suppression:** A suppression goes in `java-check-suppressions.xml` with the reason in the project’s decision notes or the report when no notes exist.
- **Exit code:** Inspect the warning log even on exit 0. Exit 1 signals errors or warnings under `--strict`. Other nonzero exits mean the check could not run.

| Finding | Level | Rule |
|---|---|---|
| Method over 4 lines (warning) or 20 lines (error) | Function | Function size |
| More than 3 parameters, Lombok constructor fields or record components | Function, type | Arguments |
| `negativeCondition`, `negativeName` | Function | Positive conditions and honest names |
| `errorAsFalse` | Function | Error handling |
| `queryDoesWork` | Function | Command-query separation |
| `alwaysSameAnswer` | Function | Boolean semantics |
| Class over 100 statements (NCSS) | Type | Single responsibility |
| Law of Demeter | Type | Object navigation |
| Test rules: no assert, `@DisplayName`, clock, sleep, loops | Test | Reliable behavior tests |
