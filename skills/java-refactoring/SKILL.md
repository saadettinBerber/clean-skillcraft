---
name: java-refactoring
description: Refactor Java production code and tests on green with a variable, function, class, business-logic and logging checklist from Clean Code TR and Effective Java TR, then java-check. Return to green when a test breaks; open a new red journey when new behavior is needed. Use when refactoring Java code or when a java-developer journey reaches refactor.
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
| Second book | Effective Java TR: [effective-java-tr](https://github.com/saadettinBerber/effective-java-tr), page files `data/pages/page-N.js`, translated through Item 34 (p.167) |
| Types | Classes, records, enums and interfaces |
| Test | A JUnit 5 method; `@DisplayName` holds a Turkish sentence of the behavior |
| Source reference | `File.java:42` |
| Build | Maven |

- **Change check (`java-check`):** A local command that checks only the Java code changed since `HEAD`, or since a given commit with `--since`, so old debt stays out of the way. It runs Checkstyle rules (method length, parameter count, negative conditions, command-query separation, class size, test rules) and the Law of Demeter check. `--class` widens it to whole changed classes.
- **Final check (`java-final`):** Runs once when the work ends, over every class the branch changed. Error Prone finds compile-time bug patterns; PIT mutation testing finds code the tests do not really check. It needs Maven and leaves `pom.xml` untouched. When the branch did not start from the default branch, run `java-final <base>`.
- **Missing command:** When a command is not installed, explain what it does and ask the user which checks take its place.
- **Untranslated items:** Cite later Effective Java items from the English original as `Effective Java, Item N` and say they are untranslated.

## Refactor on green

---

**Start only when every test passes; keep them passing after each change.**

- Make one change at a time and run the tests after each.
- Walk the levels in order: variable, function, type, logic, logging. Each level checks the code the journey touched, its tests and their callers.
- At each level, also apply the family's additions for that level.
- Change no behavior. A checklist item that needs new behavior becomes a new journey.
- **Prompt:** A refactor prompt from `docs/plans/sub-agent/` starts with the **refactoring skill**'s command and is the whole plan: open no plan file, `docs/decision.md` or the concerns bank, refactor only its scope in `refactor(<scope>): ...` commits, report each criteria row with its evidence and tick no box.

## Variable

---

**A name tells its purpose; a value tells its meaning.**

- [ ] **Intent:** The name says why it exists and how it is used; no abbreviation, encoding or type prefix. [s.18](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-18.js), [N1, s.309](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-309.js), [N6, s.312](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-312.js)
- [ ] **Truth:** The name does not mislead and two names differ in meaning, not by number or noise word. [s.19](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-19.js), [s.20](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-20.js)
- [ ] **Domain:** Business values use the problem's words; technical values use the solution's words. [s.27](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-27.js), [N2, s.311](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-311.js)
- [ ] **Scope:** Name length follows scope: short in a small block, long and searchable across a type. [s.22](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-22.js), [N5, s.312](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-312.js)
- [ ] **Constant:** Magic numbers and strings become named constants; a fixed set of values becomes an enum. [G25, s.300](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-300.js)
- [ ] **Explanation:** A complex expression is split into variables whose names explain each step. [G19, s.296](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-296.js)
- [ ] **Placement:** A variable is declared next to its first use. [G10, s.292](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-292.js)

## Function

---

**A function is small, does one thing and says what it does.**

- [ ] **Size:** The body fits in a few lines; the **change check** reports the limits. [s.34](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-34.js)
- [ ] **One thing:** It does one thing, at one level of abstraction; callers sit above their helpers. [s.35](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-35.js), [s.36](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-36.js), [s.37](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-37.js), [G30, s.302](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-302.js), [G34, s.304](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-304.js)
- [ ] **Name:** The name says what it does, including any side effect. [s.39](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-39.js), [G20, s.297](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-297.js), [N7, s.313](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-313.js)
- [ ] **Arguments:** At most three; no flag or output argument; related arguments form an object. [s.40](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-40.js), [s.43](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-43.js), [F1–F3, s.288](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-288.js), [G15, s.294](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-294.js)
- [ ] **Command or query:** It either changes state or answers a question, never both; no hidden side effect. [s.44](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-44.js), [s.45](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-45.js)
- [ ] **Errors:** Failure uses the language's error mechanism, not `false` or a code; error handling is its own function. [s.46](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-46.js), [s.47](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-47.js)
- [ ] **Conditions:** Conditions are positive, named and encapsulated; boundary arithmetic lives in one place. [G28, s.301](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-301.js), [G29, s.302](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-302.js), [G33, s.304](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-304.js)
- [ ] **Type switches:** A branch on type repeated in several places becomes polymorphism. [s.37](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-37.js), [G23, s.299](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-299.js)
- [ ] **Order:** Calls that must run in order show it through their arguments and results. [G31, s.302](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-302.js)
- [ ] **Dead code:** Unused functions, branches and parameters are deleted. [F4, s.288](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-288.js), [G9, s.292](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-292.js)

## Type

---

**A type has one responsibility and hides how it does it.**

- [ ] **Responsibility:** For each type the journey changed, write its description in about 25 words without “if”, “and”, “or”, “but” and compare it with the research's description. A description that needs them shows a second responsibility. [s.136](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-136.js), [Tek sorumluluk, s.138](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-138.js)
- [ ] **Reason to change:** Each changed type serves one concern node; two nodes mean two reasons to change. [Tek sorumluluk, s.138](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-138.js)
- [ ] **Cohesion:** For each changed type, list which methods use which fields. Fields only a few methods use point to a type waiting to split out. [s.140](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-140.js), [s.141](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-141.js)
- [ ] **Order and access:** Constants, fields, public methods, then their private helpers; everything as private as it can be. [s.136](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-136.js)
- [ ] **State:** Data is immutable unless it must change.
- [ ] **Dependencies:** Collaborators are injected and named by the need, not by a concrete type; change is added by extension. [s.147](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-147.js), [s.149](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-149.js)
- [ ] **Reuse:** Composition is preferred to inheritance; a base type knows nothing of its derivatives. [G7, s.291](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-291.js)
- [ ] **Envy and navigation:** A method uses its own type's data, not another object's; no chains through other objects. [G14, s.293](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-293.js), [G36, s.306](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-306.js)
- [ ] **Interface:** The public surface is small; a static or free function is used only where no polymorphism is wanted. [G8, s.291](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-291.js), [G18, s.296](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-296.js)

## Logic

---

**Each business rule is decided in one place, and every place that applies it agrees.**

- [ ] **One decision:** The business rule is decided in one place; no copy elsewhere. [s.48](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-48.js), [G5, s.289](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-289.js)
- [ ] **Same way:** Similar cases are handled the same way and with the same words. [s.26](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-26.js), [G11, s.292](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-292.js)
- [ ] **Boundaries:** Every place that applies the rule treats its boundaries the same way. [G3, s.289](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-289.js), [G33, s.304](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-304.js)
- [ ] **Location:** The rule sits where a reader looks for it. [G17, s.295](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-295.js)
- [ ] **Expected behavior:** Behavior another developer would reasonably expect is there. [G2, s.288](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-288.js)
- [ ] **Dependencies:** A module that relies on another's rule asks it; it does not assume it. [G22, s.298](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-298.js)
- [ ] **Precision:** Money, time, rounding, nulls and concurrency are handled on purpose. [G26, s.301](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-301.js)
- [ ] **Agreement:** Code, tests and the concern node say the same thing; a difference is fixed in scope or reported.

## Logging

---

**A log says what happened, helps the next reader fix it and leaks nothing.**

- [ ] **Convention:** Logs follow the project's logging node: library, levels and format. Nothing is printed straight to standard output or error. [s.160](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-160.js)
- [ ] **Events:** Failures, input validation failures, authentication and authorization failures and higher-risk actions are logged; a query method logs nothing. [OWASP: Which events to log](https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html#which-events-to-log), [s.45](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-45.js)
- [ ] **Content:** The message names the operation and the failure, with enough data to reproduce it and the project's fields for when, where, who and what. [s.107](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-107.js), [OWASP: Event attributes](https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html#event-attributes)
- [ ] **Caught errors:** A caught error is handled or passed on, never swallowed silently.
- [ ] **Excluded data:** No passwords, access tokens, session ids, keys, connection strings, bank or card data or sensitive personal data; mask or hash them when they are needed. [OWASP: Data to exclude](https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html#data-to-exclude)
- [ ] **Injection:** Messages use constant templates with placeholders, not concatenation; values from users are encoded against CR, LF and delimiters. [OWASP: Log injection](https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html#log-injection)
- [ ] **Boundary:** The logging library is used through the project's own convention; a new library is learned with learning tests first. [s.116](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-116.js), [s.118](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-118.js)
- [ ] **Verification:** A log the plan names is checked by a test. [OWASP: Verification](https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html#verification)

## Run the change check

---

**Run the change check after the checklist; run it with `--class` when the type is done.**

- **What it is:** The family table names it and says what it runs. When it is not installed, ask the user which checks take its place.
- **Default:** Checks the functions changed since `HEAD`. Run it at the end of every refactor.
- **`--class`:** Checks whole changed types, including test types. Run it when the work item ends or when the task is to refactor a type.
- **`--since <commit>`:** Adds the changes committed after that commit. When red and green are already committed, refactor checks from the commit before red; the item's end checks from the branch base.
- **Warnings:** Fix each one, or write why it stays. The family's findings table maps each finding to its level and rule.

## Return

---

**Refactor ends with green tests and a clean change check.**

- **Test broke:** Fix or revert the last change; go back to green.
- **New behavior needed:** Stop refactoring; open a new journey that starts with red.
- **Notable issue outside the journey:** Fix it when it stays in the item's files and keeps behavior. Otherwise report it as a candidate work item.
- **Report:** What changed at each level, each changed type's description, the change check result and what was left, with the reason.

## Java additions

---

**Apply each addition with the checklist item it names.**

| Level · item | Java | Source |
|---|---|---|
| Variable · Constant | A fixed set of values becomes an `enum`, not `int` or `String` constants | [J3, s.308](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-308.js), [Item 34, s.162](https://github.com/saadettinBerber/effective-java-tr/blob/main/data/pages/page-162.js) |
| Function · Errors | Failure is an exception; the `try` body is its own method | [s.46](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-46.js), [s.47](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-47.js) |
| Type · Order and access | Members are `private` unless a caller needs more | [Item 15, s.77](https://github.com/saadettinBerber/effective-java-tr/blob/main/data/pages/page-77.js) |
| Type · State | Fields are `final` where possible; the object is immutable unless it must change | [Item 17, s.83](https://github.com/saadettinBerber/effective-java-tr/blob/main/data/pages/page-83.js) |
| Type · Dependencies | Collaborators come in through the constructor | [Item 5, s.21](https://github.com/saadettinBerber/effective-java-tr/blob/main/data/pages/page-21.js) |
| Type · Reuse | A class wraps another instead of extending it | [Item 18, s.91](https://github.com/saadettinBerber/effective-java-tr/blob/main/data/pages/page-91.js) |
| Logging · Convention | No `System.out` or `System.err` | [s.160](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-160.js) |
| Logging · Content | The exception message holds the values that caused the failure | Effective Java, Item 75 (untranslated) |
| Logging · Caught errors | A caught exception is handled or passed on | Effective Java, Item 77 (untranslated) |
| Logging · Injection | Use the logger's placeholders; encode user values | [OWASP: Log Injection in Java](https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html#log-injection-in-java) |

## java-check findings

---

**Each `java-check` finding points to a checklist level and its rule.**

- **Suppression:** A suppression goes in `java-check-suppressions.xml` with its reason in `decision.md`.
- **Exit code:** 0 means clean or warnings only, 1 means errors and anything else means the check could not run.

| Finding | Level | Rule |
|---|---|---|
| Method over 4 lines (warning) or 20 lines (error) | Function | [s.34](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-34.js) |
| More than 3 parameters, Lombok constructor fields or record components | Function, type | [F1, s.288](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-288.js), [s.43](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-43.js) |
| `negativeCondition`, `negativeName` | Function | [G29, s.302](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-302.js), [N4, s.312](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-312.js) |
| `errorAsFalse` | Function | [s.46](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-46.js) |
| `queryDoesWork` | Function | [s.45](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-45.js) |
| `alwaysSameAnswer` | Function | [s.45](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-45.js) |
| Class over 100 statements (NCSS) | Type | [s.136](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-136.js), [s.138](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-138.js) |
| Law of Demeter | Type | [G36, s.306](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-306.js); the `law-of-demeter` skill |
| Test rules: no assert, `@DisplayName`, clock, sleep, loops | Test | [s.131](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-131.js), [s.132](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-132.js), [T1–T4, s.313](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-313.js), [T5–T9, s.314](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-314.js) |
