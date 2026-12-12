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
