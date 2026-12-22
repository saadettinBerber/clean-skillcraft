## Java additions

---

**Apply each addition with the checklist item it names.**

| Level · item | Java | Principle |
|---|---|---|
| Variable · Values | Use an `enum` for closed choices. When a record represents a constrained value, validate it in the canonical constructor so all construction paths share the rule. | Domain values |
| Function · Errors | Failure is an exception; the `try` body is its own method | Error handling |
| Type · Order and access | Members are `private` unless a caller needs more | Encapsulation |
| Type · State | Fields are `final` where possible; the object is immutable unless it must change | Immutability |
| Type · Dependencies | Collaborators come in through the constructor | Dependency inversion |
| Type · Reuse | A class wraps another instead of extending it | Composition |
| Logging · Convention | No `System.out` or `System.err` | Logging boundary |
| Logging · Content | The exception identifies the failed operation and includes only safe context | Error context |
| Logging · Caught errors | A caught exception is handled or passed on | Error handling |
| Logging · Injection | Use the logger's placeholders; encode user values | Log injection |
