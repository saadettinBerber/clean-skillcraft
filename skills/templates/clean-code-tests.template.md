---
name: clean-code-tests
description: Write or review behavior tests, choose appropriate test boundaries and evaluate reliability and defect detection.
---

{{core}}

## Test a behavior

For test-only requests, report needed production changes without making them. In a review, inspect evidence and report gaps without editing. Select the test types relevant to this behavior. Use the project's test conventions.

1. Exercise the interface intended for callers. Name the behavior and expected outcome so a failing report identifies the scenario.
2. Keep each test focused on one behavior. Separate setup, action and assertions with clear names and blank lines. Multiple assertions can describe one result.
3. Keep decisive inputs, units and expected values visible. Hide incidental setup in helpers. Derive the expectation independently of the production algorithm. Make failures show the relevant input, expected result and actual result.
4. For a new behavior or fix, demonstrate the intended failure on the original code before combining changes. For an existing boundary, document the behavior that an already passing test protects.
5. Verify the affected modules and report actual outcomes, exclusions and gaps. Follow the assigned step's test scope and timing when working within a plan.

When checking a collection, assert the expected contents. A count alone cannot show which item was removed.

### Choose the boundary

| Test | When to use it | Evidence |
|---|---|---|
| Unit | A coherent rule or component can run in isolation | Use direct inputs and deterministic real dependencies where practical. Use a focused stub or faithful fake when control matters. Verify calls or order only when part of the contract. |
| Integration | Wiring, storage, conversion or configuration matters | Exercise the production path with the real dependency and isolated resources. Check success and meaningful failure, such as saving and reloading a document through its adapter. Report unavailable prerequisites. |
| Learning | A library assumption is uncertain or an upgrade changes behavior | Ask one concrete question against the resolved version with a distinguishing input. Keep the assertion discoverable, repeat it on upgrades and investigate changed expectations. |
| Contract | A fake or alternative must match a real dependency | Apply the same observable success, absence and failure scenarios to each implementation. Verify again when either changes. A fake alone cannot establish compatibility. |

### Boundaries and reliability

- Verify a reachable violation at the enforcing boundary. Check the rejection and any state or side effects that must remain unchanged. Include an allowed case so a blanket rejection cannot pass.
- For a compiler, module or static guarantee, exercise the prohibited use with the project's existing checks when needed. Verify the intended diagnostic and a valid use. A broken import proves nothing about the constraint. Test raw input at conversion rather than constructing an impossible value.
- If simultaneous operations can violate the rule, test the shared boundary under controlled contention and check the final state.
- Cover typical inputs, relevant empty or invalid cases and failures. For a defect, reproduce it and inspect adjacent cases. Group regressions with the behavior they protect.
- Test below, at and above each meaningful threshold. For autosave at 2,000 ms, check 1,999, 2,000 and 2,001 ms. The exact threshold distinguishes `>=` from `>`.
- Control clocks and randomness. Use explicit synchronization. Isolate mutable state and temporary resources and clean up after failures.
- Keep routine tests fast and slower suites independently runnable. Investigate flaky results even when a retry passes. Preserve behavioral assertions during test restructuring.

### Test effectiveness

Use coverage to locate gaps. Check whether assertions detect realistic incorrect behavior. Keep explicit boundary cases even with high coverage.

Run mutation testing only when requested or due under the project policy. Establish passing tests on the unchanged baseline and isolate the mutations. Investigate surviving mutations, distinguish equivalent changes from meaningful gaps and propose or add behavior tests within the assigned scope.
