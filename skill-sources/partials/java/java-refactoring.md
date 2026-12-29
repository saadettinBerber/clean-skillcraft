## Java additions

---

**Apply each addition with the checklist item it names.**

| Level · item | Java | Principle |
|---|---|---|
| Variable · Values | Prefer an `enum` (with fields and behavior when meaningful) over magic constants or `public static final int` flags for closed choices (`J3`, Clean Code, Ch. 17, p. 308). When a record represents a constrained value, validate it in the canonical constructor so all construction paths share the rule. | Domain values |
| File · Imports | Modern Java explicitly inverts Clean Code `J1` (Ch. 17): ban wildcard imports (`import foo.*`) and prefer explicit imports. | Clarity / tool hygiene |
| Type · Constants | Do not inherit constants via constant interfaces (`J2`, Clean Code, Ch. 17); use `static` imports or `enum`s instead. | Encapsulation |
| Type · Concurrency | Prefer `java.util.concurrent` collections, `Executor` services, and atomics (such as `AtomicInteger`) over hand-rolled pools or coarse locks (Clean Code, Ch. 13, pp. 182–183; Appendix A, pp. 326–329). Never share non-thread-safe JDK types such as `SimpleDateFormat` across threads. | Concurrency safety |
| Function · Errors | Failure is an exception; the `try` body is its own method | Error handling |
| Type · Order and access | Members are `private` unless a caller needs more | Encapsulation |
| Type · State | Fields are `final` where possible; the object is immutable unless it must change | Immutability |
| Type · Dependencies | Collaborators come in through the constructor | Dependency inversion |
| Type · Reuse | A class wraps another instead of extending it | Composition |
| Logging · Convention | No `System.out` or `System.err` | Logging boundary |
| Logging · Content | The exception identifies the failed operation and includes only safe context | Error context |
| Logging · Caught errors | A caught exception is handled or passed on | Error handling |
| Logging · Injection | Use the logger's placeholders; encode user values | Log injection |
