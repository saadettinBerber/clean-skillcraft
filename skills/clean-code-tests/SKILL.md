---
name: clean-code-tests
description: Write or review behavior tests using FIRST, choose test boundaries and evaluate portability, reliability and defect detection.
---

## Write for the next reader

Make the code’s purpose, behavior and boundaries understandable from its structure. Apply these principles within the requested role. A review reports evidence and recommendations without changing files.

- Use names that reveal intent and domain meaning.
- Give each part a clear responsibility.
- Make data flow, dependencies and side effects easy to follow.
- Keep interfaces focused and contracts consistent. Separate business rules from infrastructure.
- Add structure only when it clarifies a real need.

## Enforce constraints through software

For each important constraint, ask what prevents a caller who has never read the rule from breaking it, or what reliably exposes the violation. A comment, convention or written instruction alone cannot enforce a rule.

- Prefer a design that makes invalid states, calls or dependencies impossible through module boundaries, types or restricted construction.
- When validity depends on runtime data or shared state, enforce it at the boundary that owns the decision. Use an atomic operation or a storage constraint when concurrent writers can bypass a local check.
- Choose evidence that exercises the risk, such as a compiler diagnostic, an architecture check or a test of rejected input. Reuse effective guarantees. Add a new type or check only to close an identified gap.

## Apply SOLID to a concrete change

Use the relevant questions within the assigned scope. Tie a finding to a caller, a broken promise or a change that would affect unrelated code.

| Principle | What to check |
|---|---|
| Single responsibility (SRP) | Which decisions cause this component to change? Separate concerns that evolve independently, such as pricing and invoice layout. |
| Open/closed (OCP) | For a known variation, can a new case be added without repeatedly editing stable rules across callers? Localize the variation where it occurs. |
| Liskov substitution (LSP) | Can every implementation accept the contract’s valid inputs and preserve its promised results, failure behavior and side effects? Check any caller forced to special-case a substitute. |
| Interface segregation (ISP) | Which operations does each caller use? Narrow the contract when callers depend on unused operations or implementers must supply meaningless methods. |
| Dependency inversion (DIP) | Does business policy depend on a specific tool? Express what the policy needs in its own terms and let infrastructure supply it. |

## Keep the design simple

- **Avoid duplicated knowledge (DRY)** — Give each decision one owner. Share logic when the same rule must change everywhere. Similar code for independent rules can evolve separately.
- **Keep it simple (KISS)** — Choose the simplest design that preserves the required behavior. Check whether removing a layer makes the path easier to follow without weakening a guarantee.
- **Build for current needs (YAGNI)** — Identify the current requirement for each option, abstraction or extension point. Defer those justified only by imagined future use.
- **Separation of concerns and cohesion** — Keep operations that protect the same rule together. Isolate work that changes for a different reason.
- **Encapsulation and information hiding** — Protect state through the operations that own it. Check whether changing a private representation would force callers to change.
- **Law of Demeter** — Ask a direct collaborator for the decision it owns. Watch for callers that navigate its internal object graph to reconstruct that decision.

## Check dependency boundaries

- **Module direction** — Trace imports and public signatures against the intended dependency direction. Look for cycles, access to internals and unnecessary coupling that spreads a local change across modules.
- **Third-party dependencies** — Identify the vendor types, defaults and errors that callers rely on. Translate them at the integration boundary when they would leak into business rules. Add an adapter only for a concrete need.

For example, if a storage library changes its missing-key error, the storage integration should absorb that change. Callers should still distinguish a missing record from an unavailable store.

## Enforce architectural constraints automatically

Turn durable architectural and design rules into enforced constraints instead of relying on memory. Prefer compile-time structure first, automated boundary tests or static checks second, and record any remaining manual rule as an explicit enforcement gap.

- **Structure over convention (Clean Code, Ch. 17, G27, p. 301)** — Prefer compile-time structures that force compliance over naming or prose conventions that rely on discipline. Enforce boundaries with types, module or crate visibility (for example package-private, `pub(crate)` or internal modules) and narrow abstract contracts rather than comments or style reminders.
- **Guard the boundary with a test (Clean Code, Ch. 8, p. 120)** — A boundary rule that lives only in documentation erodes over time. Express durable dependency and layering rules as automated architecture tests or static checks so the test suite protects the boundary on every run, not memory.
- **Add constraints early** — Introduce the architecture test or boundary gate when the dependency or module boundary is first created, while the reference count is still one. Adding enforcement retroactively after callers scatter costs far more and invites carve-outs.
- **Explicit gaps over silent prose** — When a durable architectural rule has no automated check yet (missing tool, legacy debt or an unverified edge), record it explicitly as a known enforcement gap with its reason and follow-up instead of treating prose alone as sufficient protection.

### Ecosystem examples

Adapt the pattern to the target workspace's build and test runner so violations fail automatically:

- **Java** — Use ArchUnit (`@AnalyzeClasses` / `@ArchTest`) to confine a third-party SDK to its adapter package, and pair it with `law-of-demeter`, Checkstyle (for example `ImportControl` or `IllegalImport`) or Error Prone to catch call-chain leaks, forbidden imports and bug patterns:

  ```java
  @AnalyzeClasses(packages = "com.example.app")
  class ArchitectureBoundaryTest {
      @ArchTest
      static final ArchRule vendor_sdk_stays_in_adapter = noClasses()
          .that().resideOutsideOfPackage("..adapter.vendor..")
          .should().dependOnClassesThat().resideInAPackage("com.vendor.sdk..");
  }
  ```

- **Rust** — Verify workspace crate dependency direction with `cargo tree -p <core-crate> --edges normal` (excluding dev-dependencies from production direction checks) and lock rules down with integration boundary tests such as `tests/architecture_boundaries.rs` (crate/module direction and forbidden imports) and `tests/domain_language.rs` (keeping infrastructure or vendor terms out of domain APIs). Pair them with `law-of-demeter` and the repository's verification runner during verification.

- **Python / JS-TS** — Confine external libraries and UI/IO layers with `import-linter` contracts in Python or ESLint `no-restricted-imports` rules in JS/TS:

  ```toml
  [tool.importlinter]
  root_package = "app"

  [[tool.importlinter.contracts]]
  name = "Vendor SDK stays in adapters"
  type = "forbidden"
  source_modules = ["app.domain", "app.use_cases"]
  forbidden_modules = ["vendor_sdk"]
  ```

  ```json
  {
    "rules": {
      "no-restricted-imports": [
        "error",
        {
          "patterns": [
            {
              "group": ["vendor-sdk", "vendor-sdk/*", "../ui/*", "../io/*"],
              "message": "Keep external SDKs and UI/IO layers outside domain modules."
            }
          ]
        }
      ]
    }
  }
  ```

## Trace the risks of a change

Within the assigned role, follow the affected operation from acquisition through its last visible effect. Select only credible risks. For each, identify what must stay true, who protects it and what evidence would reveal a regression.

| Risk | Question |
|---|---|
| Partial failure | If step two fails after step one commits, which effects remain? What makes rollback, compensation or a retry safe, even if recovery itself fails? |
| Concurrent access | Can two callers pass the same check, lose an update or observe incomplete state? Where does the operation become atomic? |
| Data integrity | Do imports, updates and recovery preserve the same relationships and values? What prevents a partial write from replacing valid data? |
| Resource growth | What grows with input size, elapsed time or repeated work? What bounds the queue, retained memory, open handles or disk usage under load? |
| Ownership and disposal | Who owns each acquired resource, when does ownership transfer and who releases it exactly once on success, failure or cancellation? Can another caller still be using it? |

## Make code read like an article

---

Start with the main behavior and unfold the details below. For a formatting-only request, preserve interfaces, behavior and test expectations.

- Give the file a name that works like a headline. The reader should recognize the subject before opening the file.

- Let the opening code explain the main behavior without requiring the reader to study implementation details first.

- Place supporting functions near and preferably below their callers, moving from the main idea to finer details.

- Preserve behavior and respect the language's definition and initialization order when arranging code.

- Use names and structure to explain the implementation. Do not add explanatory implementation comments. Preserve required public API documentation, legal notices and tool directives.

For example, put the invoice summary operation first. Keep the item-counting and display helpers nearby in the order the reader encounters them.

## FIRST for behavior tests

| Principle | How to apply it |
|---|---|
| Fast | Use the fastest boundary that can expose the defect. Keep slower integration suites independently runnable. Keep real wiring where it is the behavior under test. |
| Independent | Give each test its own mutable state and resources. Clean up even on failure. Check that it works alone and alongside other tests in any order. |
| Repeatable | The same inputs must give the same result across supported environments unless the contract specifies a difference. Control time, randomness and external data. Synchronize on observable events. Investigate intermittent failures even when a retry passes. |
| Self-Validating | Assert the observable result against an independently derived expectation. A failure should identify the scenario, relevant input, expected value and actual outcome without manual inspection of logs. |
| Timely | For new behavior or a fix, prove the intended failure on the unchanged base before combining the implementation. For existing passing tests, identify the behavior they protect and preserve that evidence through refactoring. |

### Check environment assumptions

---

**Identify what could change the result on another machine.**

- **Control incidental inputs**

  - When a test needs files, give it a temporary directory. Build paths with the platform's path API. Check for assumptions about the working directory, file system case sensitivity, directory order and line endings.

  - Supply the home directory, environment variables, locale, time zone and encoding the scenario needs. Isolate changes from parallel tests. Never depend on a developer's personal settings, credentials or undeclared tools.

  - Declare required tools and services for integration tests. Keep these suites independently runnable with isolated resources.

- **Test intentional differences**

  - Keep shared behavior covered on every supported operating system. Isolate platform-specific cases and give each an explicit expected result. Never change the expectation to match the host's observed output.

  - For example, test home discovery in a child process with a temporary home. Set the variable the platform contract specifies. Check the resulting path against the temporary directory.

  - Vary a relevant setting or run the affected platform case where available. Report what ran, what was skipped and why. A local pass establishes only the conditions exercised.

## Test a behavior

For test-only requests, report needed production changes without making them. In a review, inspect evidence and report gaps without editing. Select the test types relevant to this behavior. Use the project's test conventions.

1. Exercise the interface intended for callers. Name the behavior and expected outcome so a failing report identifies the scenario.
2. Keep each test focused on one behavior. Separate setup, action and assertions with clear names and blank lines. Multiple assertions can describe one result.
3. Keep decisive inputs, units and expected values visible. Hide incidental setup in helpers.
4. Verify the affected modules and report actual outcomes, exclusions and gaps. Follow the assigned step's test scope and timing when working within a plan.

When checking a collection, assert the expected contents. A count alone cannot show which item was removed.

### Choose the boundary

| Test | When to use it | Evidence |
|---|---|---|
| Unit | A coherent rule or component can run in isolation | Use direct inputs and deterministic real dependencies where practical. Use a focused stub or faithful fake when control matters. Verify calls or order only when part of the contract. |
| Integration | Wiring, storage, conversion or configuration matters | Exercise the production path with the real dependency and isolated resources. Check success and meaningful failure, such as saving and reloading a document through its adapter. Report unavailable prerequisites. |
| Learning | A library assumption is uncertain or an upgrade changes behavior | Ask one concrete question against the resolved version with a distinguishing input. Keep the assertion discoverable, repeat it on upgrades and investigate changed expectations. |
| Contract | Callers must be able to substitute one implementation for another | Run the same valid inputs, success, absence and failure cases against each implementation. Compare promised results and side effects. Recheck when either changes. A fake alone cannot establish compatibility. |

### Choose evidence for a design risk

**Start with a defect a caller could observe or a dependency the architecture forbids.** Select the checks that expose that risk. Reuse existing guarantees.

Keep fixtures faithful to the production path. If the real store can leave a partial write, a fake that always rolls it back hides missing recovery in the caller.

- **Substitution (LSP)** — For example, if every store promises that a missing key returns absence, run that case against the real adapter and its fake. An implementation that throws for the same valid key breaks the contract.

- **Dependency direction (DIP)** — Use the project's module or architecture checks to verify that business policy can depend on its contract and that a direct dependency on a forbidden adapter fails for the intended reason. Include public signatures when a vendor type could cross the boundary.

- **Third-party behavior** — Isolate an uncertain library default in a learning test. Then exercise the adapter against the real dependency to verify the result promised to callers, including how it translates a failure.

- **Missing data and failures** — Distinguish omitted fields, explicit `null`, empty values and valid input when the contract treats them differently. Trigger a domain rejection and an infrastructure failure separately. Check the error visible to the caller, cleanup and any state that must remain unchanged.

- **Concurrency** — Coordinate competing operations at the shared boundary with a barrier or observable event. Bound the wait and check each outcome and the final state. For a single remaining seat, verify one reservation succeeds, the other is refused and only one booking exists, regardless of which caller wins.

- **Partial failure and integrity** — Inject failure after a real effect. Check the saved state after rollback or compensation and retry where supported. For a failed file replacement, reopen the file and compare its contents with the original nonempty data. Checking only that the file exists would miss truncation. Check that recovery leaves no abandoned temporary file.

- **Resource lifetime** — Repeat the operation with a controlled limit. Observe peak use and what remains after completion, cancellation and failure. For a borrowed stream, verify the caller can still use it. For an owned stream, verify disposal exactly once.

### Boundaries and reliability

- Before choosing a fixture, identify which environment inputs belong to the contract. For example, run a date export under two different host time zones. If the format promises UTC, assert the same exact UTC value in both runs.
- Verify a reachable violation at the enforcing boundary. Check the rejection and any state or side effects that must remain unchanged. Include an allowed case so a blanket rejection cannot pass.
- For a compiler, module or static guarantee, exercise the prohibited use with the project's existing checks when needed. Verify the intended diagnostic and a valid use. A broken import proves nothing about the constraint. Test raw input at conversion rather than constructing an impossible value.
- Cover typical inputs, relevant empty or invalid cases and failures. For a defect, reproduce it and inspect adjacent cases. Trace each new entry point, fallback or retry to the rules it can bypass. Add a regression case where existing tests would miss a violation. Group regressions with the behavior they protect.
- Test below, at and above each meaningful threshold. For autosave at 2,000 ms, check 1,999, 2,000 and 2,001 ms. The exact threshold distinguishes `>=` from `>`.

### Test effectiveness

Use coverage to locate gaps. Check whether assertions detect realistic incorrect behavior. Keep explicit boundary cases even with high coverage.

Run mutation testing only when requested or due under the project policy. Establish a passing baseline and isolate the mutations. Within the required scope, target a credible defect in changed behavior, such as skipping rollback or changing an inclusive boundary. Record the change, the test expected to catch it and whether the mutant was killed, survived or went untested. Explain equivalent behavior with evidence. For a real gap, propose or add a distinguishing test within scope and verify it against the mutant and original. Report timeouts and tool errors separately.
