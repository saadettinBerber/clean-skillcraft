## Rust additions

---

**Apply each addition with the checklist item it names.**

| Level · item | Rust | Principle |
|---|---|---|
| Variable · Constant | A fixed set of values becomes an `enum`; a value with a unit or a meaning becomes a newtype | Domain values |
| Function · One thing | An iterator transform replaces a loop when it reads better | Function scope |
| Function · Errors | Failure returns a `Result` with the crate's error type and `?` passes it on; no `unwrap`, `expect` or `panic!` outside tests | Error handling |
| Function · Type switches | A `match` on the same enum repeated across modules becomes a method on the enum or a trait | Modeling behavior |
| Type · Order and access | Items stay private; `pub(crate)` comes before `pub` | Encapsulation |
| Type · State | `mut` only where the value changes; read through `&`, change through `&mut`, take ownership only to keep or consume | Immutability |
| Type · Dependencies | Collaborators come in as generics or trait objects named by the need | Dependency inversion |
| Type · Reuse | Shared behavior comes from traits with default methods | Composition |
| Type · Interface | Public items are documented; imports name what they use | Public API |
| Logging · Convention | No `println!`, `eprintln!` or `dbg!` outside tests and `main`; use the project's `log` or `tracing` | Logging boundary |
| Logging · Content | The error type says what failed and keeps its source | Error context |
| Logging · Caught errors | An `Err` is handled or passed on with `?`; never dropped with `let _ =` | Error handling |
| Logging · Injection | Use the macro's format arguments or structured fields; encode user values | Log injection |

## rust-check findings

---

**Each `rust-check` finding points to a checklist level and its rule.**

- **Clippy:** Listen to it; a lint is a finding to fix, not noise to silence.
- **Suppression:** An `#[allow(clippy::...)]` sits on the smallest item, with the reason in the project’s decision notes or the report when no notes exist.
- **Exit code:** Inspect the warning log even on exit 0. Exit 1 signals errors or warnings under `--strict`. Other nonzero exits mean the check could not run.
- **Extent:** A function or struct finding covers the whole item, so a change to one line of its body still reports its length.
- **Tests:** Test functions have the same length limits as production code; unwrap, expect, panic, print and dbg are allowed in tests and under `tests/`.

| Finding | Severity | Level | Rule |
|---|---|---|---|
| `too_many_lines`: 5 to 20 lines, over 20 lines | Warning, error | Function | Function size |
| `too_many_arguments`: more than 3 | Error | Function | Arguments |
| `fn_params_excessive_bools`: any `bool` parameter; `struct_excessive_bools` | Warning | Function, type | Flag arguments |
| `unwrap_used`, `expect_used`, `panic` | Error | Function | Error handling |
| `dbg_macro` | Error | Logging | Debug output |
| `print_stdout`, `print_stderr` | Warning | Logging | Logging boundary |
| `let_underscore_must_use` | Error | Logging | Caught errors |
| `wildcard_imports` | Warning | Type | Explicit imports |
| rustfmt difference on a changed line | Error | Formatting | The formatting rules above |
