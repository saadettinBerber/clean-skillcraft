## Rust additions

---

**Apply each addition with the checklist item it names.**

| Level · item | Rust | Source |
|---|---|---|
| Variable · Constant | A fixed set of values becomes an `enum`; a value with a unit or a meaning becomes a newtype | [Item 1](https://effective-rust.com/use-types.html), [Item 6](https://effective-rust.com/newtype.html) |
| Function · One thing | An iterator transform replaces a loop when it reads better | [Item 9](https://effective-rust.com/iterators.html) |
| Function · Errors | Failure returns a `Result` with the crate's error type and `?` passes it on; no `unwrap`, `expect` or `panic!` outside tests | [Item 3](https://effective-rust.com/transform.html), [Item 4](https://effective-rust.com/errors.html), [Item 18](https://effective-rust.com/panic.html) |
| Function · Type switches | A `match` on the same enum repeated across modules becomes a method on the enum or a trait | [Item 2](https://effective-rust.com/use-types-2.html) |
| Type · Order and access | Items stay private; `pub(crate)` comes before `pub` | [Item 22](https://effective-rust.com/visibility.html) |
| Type · State | `mut` only where the value changes; read through `&`, change through `&mut`, take ownership only to keep or consume | [Item 15](https://effective-rust.com/borrows.html) |
| Type · Dependencies | Collaborators come in as generics or trait objects named by the need | [Item 12](https://effective-rust.com/generics.html) |
| Type · Reuse | Shared behavior comes from traits with default methods | [Item 13](https://effective-rust.com/default-impl.html) |
| Type · Interface | Public items are documented; imports name what they use | [Item 27](https://effective-rust.com/documentation.html), [Item 23](https://effective-rust.com/wildcard.html) |
| Logging · Convention | No `println!`, `eprintln!` or `dbg!` outside tests and `main`; use the project's `log` or `tracing` | [s.160](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-160.js) |
| Logging · Content | The error type says what failed and keeps its source | [Item 4](https://effective-rust.com/errors.html) |
| Logging · Caught errors | An `Err` is handled or passed on with `?`; never dropped with `let _ =` | [Clippy: `let_underscore_must_use`](https://rust-lang.github.io/rust-clippy/master/#let_underscore_must_use) |
| Logging · Injection | Use the macro's format arguments or structured fields; encode user values | [OWASP: Log injection](https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html#log-injection) |

## rust-check findings

---

**Each `rust-check` finding points to a checklist level and its rule.**

- **Clippy:** Listen to it; a lint is a finding to fix, not noise to silence. [Item 29](https://effective-rust.com/clippy.html)
- **Suppression:** An `#[allow(clippy::...)]` sits on the smallest item, with its reason in `decision.md`.
- **Exit code:** 0 means clean or warnings only, 1 means errors and anything else means the check could not run.
- **Extent:** A function or struct finding covers the whole item, so a change to one line of its body still reports its length.
- **Tests:** Test functions have the same length limits as production code; unwrap, expect, panic, print and dbg are allowed in tests and under `tests/`.

| Finding | Severity | Level | Rule |
|---|---|---|---|
| `too_many_lines`: 5 to 20 lines, over 20 lines | Warning, error | Function | [s.34](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-34.js) |
| `too_many_arguments`: more than 3 | Error | Function | [F1, s.288](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-288.js), [s.43](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-43.js) |
| `fn_params_excessive_bools`: any `bool` parameter; `struct_excessive_bools` | Warning | Function, type | [F3, s.288](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-288.js) |
| `unwrap_used`, `expect_used`, `panic` | Error | Function | [s.46](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-46.js), [Item 18](https://effective-rust.com/panic.html) |
| `dbg_macro` | Error | Logging | [s.160](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-160.js) |
| `print_stdout`, `print_stderr` | Warning | Logging | [s.160](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-160.js) |
| `let_underscore_must_use` | Error | Logging | Caught errors |
| `wildcard_imports` | Warning | Type | [Item 23](https://effective-rust.com/wildcard.html) |
| rustfmt difference on a changed line | Error | Formatting | The formatting rules above |
