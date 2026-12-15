## Rust additions

---

**Apply each addition with the checklist item it names.**

| Level · item | Rust | Principle |
|---|---|---|
| Variable · Values | Use an `enum` for closed choices. Reuse a suitable type such as `NonZeroU32` for a positive count. Use a newtype with controlled construction when the domain needs a stronger guarantee. | Domain values |
| Function · One thing | An iterator transform replaces a loop when it reads better | Function scope |
| Function · Errors | Failure returns a `Result` with the crate's error type and `?` passes it on; no `unwrap`, `expect` or `panic!` outside tests | Error handling |
| Function · Type switches | A `match` on the same enum repeated across modules becomes a method on the enum or a trait | Modeling behavior |
| Type · Order and access | Items stay private; `pub(crate)` comes before `pub` | Encapsulation |
| Type · State | `mut` only where the value changes; read through `&`, change through `&mut`, take ownership only to keep or consume | Immutability |
| Type · Dependencies | Collaborators come in as generics or trait objects named by the need | Dependency inversion |
| Type · Reuse | Share behavior through functions or traits with default methods when appropriate | Composition |
| Type · Interface | Public items are documented; imports name what they use | Public API |
| Logging · Convention | Keep diagnostic printing out of library code. Use the project’s logging convention | Logging boundary |
| Logging · Content | The error type says what failed and keeps its source | Error context |
| Logging · Caught errors | An `Err` is handled or passed on with `?`; never dropped with `let _ =` | Error handling |
| Logging · Injection | Use the macro's format arguments or structured fields; encode user values | Log injection |
| Crate boundary · Test support | Helpers exposed under a `test-support` feature for sibling `[dev-dependencies]` compile as a `lib` target; return `Result` with no `unwrap`/`expect` and honor production lint thresholds | Error handling |
| Workspace · Core isolation | Separate UI-free domain and runtime modules into a library crate (`*-core`) with zero UI dependencies when heavy UI crates slow tests or mutation runs; in a root-package workspace list all crates in `default-members` so workspace-wide test and mutation runs cover the library | Dependency inversion |
