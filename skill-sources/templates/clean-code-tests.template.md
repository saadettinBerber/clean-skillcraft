---
name: clean-code-tests
description: Write or review behavior tests using FIRST, choose test boundaries and evaluate portability, reliability and defect detection.
---

{{core}}

{{include:skill-sources/partials/clean-code/first.md}}

## Test a behavior

For test-only requests, report needed production changes without making them. In a review, inspect evidence and report gaps without editing. Select the test types relevant to this behavior. Use the project's test conventions.

1. Exercise the interface intended for callers. Name the behavior and expected outcome so a failing report identifies the scenario.
2. Keep each test focused on one behavior. Separate setup, action and assertions with clear names and blank lines. Multiple assertions can describe one result.
3. Keep decisive inputs, units and expected values visible. Hide incidental setup in helpers and evolve repetitive mechanics into a domain-specific test DSL (Clean Code, Ch. 9, pp. 126–129).
4. Follow the Dual Standard (Clean Code, Ch. 9, pp. 127, 129–130): keep test code as clean and readable as production code. You may relax memory or CPU efficiency in tests, never clarity or maintainability.
5. Verify the affected modules and report actual outcomes, exclusions and gaps. Follow the assigned step's test scope and timing when working within a plan.

When checking a collection, assert the expected contents. A count alone cannot show which item was removed.

### Choose the boundary

| Test | When to use it | Evidence |
|---|---|---|
| Unit | A coherent rule or component can run in isolation | Use direct inputs and deterministic real dependencies where practical. Use a focused stub or faithful fake when control matters. Verify calls or order only when part of the contract. |
| Integration | Wiring, storage, conversion or configuration matters | Exercise the production path with the real dependency and isolated resources. Check success and meaningful failure, such as saving and reloading a document through its adapter. Report unavailable prerequisites. |
| Learning | A library assumption is uncertain or an upgrade changes behavior | Ask one concrete question against the resolved version with a distinguishing input. Keep the assertion discoverable, repeat it on upgrades and investigate changed expectations. |
| Contract | Callers must be able to substitute one implementation for another | Run the same valid inputs, success, absence and failure cases against each implementation. Compare promised results and side effects. Recheck when either changes. A fake alone cannot establish compatibility. |

{{include:skill-sources/partials/clean-code/design-tests.md}}

{{include:skill-sources/partials/clean-code/concurrency.md}}

### Boundaries and reliability

- Before choosing a fixture, identify which environment inputs belong to the contract. For example, run a date export under two different host time zones. If the format promises UTC, assert the same exact UTC value in both runs.
- Verify a reachable violation at the enforcing boundary. Check the rejection and any state or side effects that must remain unchanged. Include an allowed case so a blanket rejection cannot pass.
- For a compiler, module or static guarantee, exercise the prohibited use with the project's existing checks when needed. Verify the intended diagnostic and a valid use. A broken import proves nothing about the constraint. Test raw input at conversion rather than constructing an impossible value.
- Cover typical inputs, relevant empty or invalid cases and failures. Do not skip trivial tests (`T3`, Clean Code, Ch. 17, p. 313). For a defect, reproduce it and test exhaustively near it — bugs tend to cluster (`T6`, p. 314). Trace each new entry point, fallback or retry to the rules it can bypass. Add a regression case where existing tests would miss a violation. Group regressions with the behavior they protect.
- Allow `@Disabled` or `#[ignore]` strictly with an explicit ambiguity or tracking reason (`T4`, Clean Code, Ch. 17, pp. 313–314) — an ignored test is a question about an ambiguity, never a way to silence a failing check.
- Test below, at and above each meaningful threshold. For autosave at 2,000 ms, check 1,999, 2,000 and 2,001 ms. The exact threshold distinguishes `>=` from `>`.

### Test effectiveness

Use coverage tools to locate untested branches such as `if` and `catch` blocks (`T2`, Clean Code, Ch. 17, p. 313). Use failure patterns across well-ordered cases (`T7`, p. 314) and coverage patterns (`T8`, p. 314) to diagnose root causes. Check whether assertions detect realistic incorrect behavior. Keep explicit boundary cases even with high coverage.

Run mutation testing only when requested or due under the project policy. Establish a passing baseline and isolate the mutations. Within the required scope, target a credible defect in changed behavior, such as skipping rollback or changing an inclusive boundary. Record the change, the test expected to catch it and whether the mutant was killed, survived or went untested. Explain equivalent behavior with evidence. For a real gap, propose or add a distinguishing test within scope and verify it against the mutant and original. Report timeouts and tool errors separately.
