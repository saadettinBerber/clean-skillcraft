## Refactor tests

Keep production code fixed during this pass. Apply FIRST to the existing suite. Before editing, identify the scenario, the observable result and a realistic defect each affected test catches. Retain the same test boundary, edge cases and failure paths.

### Make each scenario readable

- Name the condition and expected outcome. Arrange the test as Given–When–Then with visible inputs, one behavior and a clear result. A group of assertions can describe one outcome.
- Keep tests to the Dual Standard (Clean Code, Ch. 9, pp. 127, 129–130): treat test code as equal to production code in cleanliness and readability; you may relax memory or CPU efficiency in tests, never clarity or maintainability.
- Keep values that decide the result in the test. Extract repetitive mechanics into a named helper, test data builder or evolving domain-specific test DSL with safe defaults (Clean Code, Ch. 9, pp. 126–129). Keep small repetitions when sharing would hide why the scenarios differ.
- Use a stub for a controlled answer, a fake for stateful behavior and a mock for an interaction required by the contract. Preserve real integration boundaries. Remove expectations about incidental call order or private implementation details.

### Diagnose test smells

| Signal | Repair |
|---|---|
| Assertion Roulette | Make the failed case and expected outcome identifiable. Give parameterized cases meaningful names and split unrelated outcomes. |
| Mystery Guest or General Fixture | Bring hidden inputs into view. Give each scenario only the setup it uses and pair resource acquisition with teardown that runs on failure. |
| Eager Test or Lazy Test | Split unrelated behaviors exercised together. Combine scattered checks of the same scenario when the setup, action and reason to fail coincide. |
| Conditional Test Logic | Replace branching expectations with explicit cases and independently chosen expected values. Ensure every case executes its assertions. |
| Sensitive Equality | Compare the contractual values. Check exact text, ordering or representation when callers rely on it. |
| Obscure Test or Fragile Test | Expose the decisive data, simplify nested helpers and exercise stable public behavior. Preserve checks for required side effects and their absence. |
| Flaky Test | Reproduce the timing, order or state dependency and isolate its cause using FIRST. Verify the fix under the triggering conditions. A retry alone provides no evidence of repair. |

### Look for defects the suite could miss

- Trace a plausible fault to the assertion that would fail. If autosave must happen exactly once, would two saves still satisfy a check for a saved document?
- Use coverage tools to spot untested `if`/`catch` branches (`T2`, Clean Code, Ch. 17, p. 313). Read failure patterns across well-ordered cases (`T7`, p. 314) and coverage patterns (`T8`, p. 314) to diagnose root causes.
- Do not skip trivial tests (`T3`, Clean Code, Ch. 17, p. 313). When a bug is found, test exhaustively near it because bugs tend to cluster (`T6`, p. 314).
- Allow `@Disabled` or `#[ignore]` strictly with an explicit ambiguity or tracking reason (`T4`, Clean Code, Ch. 17, pp. 313–314) — never to silence a failing test.
- Compare each relevant fake with the real dependency. A fake scheduler that keeps only the latest timer can hide a missing cancellation when the real scheduler queues both timers.
- Report the input, faulty behavior and reason the test would still pass. Keep new coverage separate from preserving existing checks.

### Preserve defect detection

Map each original scenario and assertion to its replacement. For example, with autosave at 2,000 ms, retain both the absence of a save at 1,999 ms and the save at 2,000 ms. A single eventual-success assertion would miss an early save.

Run changed tests in isolation and with the affected suite. Check discovery after renaming or moving tests. Where available, replay an existing failing example against the same faulty revision in isolation. Report any evidence you could not reproduce. Never make the suite pass by skipping cases, loosening expectations or swallowing failures.
