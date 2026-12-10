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
