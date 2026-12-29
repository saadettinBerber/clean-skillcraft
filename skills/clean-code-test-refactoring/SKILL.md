---
name: clean-code-test-refactoring
description: Review or refactor existing tests, fixtures, doubles and assertions using FIRST. Use to remove test smells while preserving defect detection and keeping production code fixed.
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
| Single responsibility (SRP) | Which decisions cause this component to change? Separate concerns that evolve independently, such as pricing and invoice layout. Check field-clustering cohesion: methods serving disjoint subsets of fields signal a split (Clean Code, Ch. 10, p. 140). Separate construction from use — isolate `Main`, factory and DI wiring from domain rules (Clean Code, Ch. 11, pp. 154–157). |
| Open/closed (OCP) | For a known variation, can a new case be added without repeatedly editing stable rules across callers? Localize the variation where it occurs. Weigh the tradeoff: prefer polymorphism when adding new variants (`G23`, Clean Code, Ch. 17, p. 299) vs closed exhaustive dispatch over variants (without a silent catch-all) when adding new operations over a fixed set (`G27`, p. 301). |
| Liskov substitution (LSP) | Can every implementation accept the contract’s valid inputs and preserve its promised results, failure behavior and side effects? Check any caller forced to special-case a substitute. Base classes must not know or depend on their derivatives (`G7`, Clean Code, Ch. 17, p. 291), and avoid `static` for behavior that may need polymorphism (`G18`, p. 296). |
| Interface segregation (ISP) | Which operations does each caller use? Expose a minimal surface and avoid too much information (`G8`, Clean Code, Ch. 17, pp. 291–292). Narrow the contract when callers depend on unused operations or implementers must supply meaningless methods. |
| Dependency inversion (DIP) | Does business policy depend on a specific tool? Express what the policy needs in its own terms and let infrastructure supply it. |

## Keep the design simple

Apply Kent Beck's four Simple Design rules in priority order (Clean Code, Ch. 12, pp. 171–176):

1. **Runs all the tests** (p. 172) — Produce a verified system that behaves as intended; design toward small, decoupled, testable units.
2. **Contains no duplication** (p. 173) — Give each rule one owner (DRY). Share logic when the same decision must change everywhere; similar code for independent rules may evolve separately.
3. **Expresses the intent of the programmer** (pp. 175–176) — Use clear names, small focused units, standard vocabulary, and readable tests so the next reader sees *why* without guessing.
4. **Minimizes the number of classes and methods** (p. 176) — Keep the design small (KISS), but never sacrifice tests, duplication removal, or clarity just to lower counts.

- **Build for current needs (YAGNI)** — Identify the current requirement for each option, abstraction or extension point. Defer those justified only by imagined future use. Durable invariants, closed types and boundary or parity constraints at reference count 1 are current correctness needs, not speculative abstractions.
- **Separation of concerns and cohesion** — Keep operations that protect the same rule together. Isolate work that changes for a different reason.
- **Encapsulation and information hiding** — Protect state through the operations that own it. Check whether changing a private representation would force callers to change.
- **Law of Demeter (Clean Code, Ch. 6, pp. 97–101)** — Distinguish behavior-bearing objects from pure data structures or DTOs (such as records). On behavior-bearing objects, ask a direct collaborator for the decision it owns instead of navigating its internal object graph. Before moving logic onto an owner to remove a chain, run an SRP and cohesion check: move it only when it shares that owner's single reason to change and keeps the interface narrow; otherwise extract a cohesive collaborator or keep cross-concern logic behind an explicit read-only projection boundary instead of dumping unrelated methods onto one owner. Leave pure DTO navigation untouched.

## Check dependency boundaries

- **Module direction** — Trace imports and public signatures against the intended dependency direction. Look for cycles, access to internals and unnecessary coupling that spreads a local change across modules.
- **Third-party dependencies (Clean Code, Ch. 8, pp. 114–115, 120)** — Identify the vendor types, defaults and errors that callers rely on. Proactively wrap leaky third-party APIs at the integration boundary so vendor types and exceptions do not spread into business rules.
- **Learning tests (Clean Code, Ch. 8, pp. 116–118)** — When a third-party API's behavior is uncertain or before adopting an upgrade, write focused learning tests against the resolved dependency rather than guessing from docs or trial-and-error in production code. Re-run them on upgrades to catch breaking changes immediately.
- **Make logical dependencies physical (`G22`, Clean Code, Ch. 17, p. 298)** — If one module depends on an assumption about another module's state, format or constants, express that dependency explicitly through the contract or type system rather than hard-coding hidden assumptions.
- **Avoid artificial coupling (`G13`, Clean Code, Ch. 17)** — Keep general-purpose helpers, constants or enums in a neutral owner rather than inside a specific class that forces unrelated callers to depend on it.

For example, if a storage library changes its missing-key error, the storage integration should absorb that change. Callers should still distinguish a missing record from an unavailable store.

## Enforce architectural constraints automatically

**Team memory is not an enforcement mechanism — durable team rules must live in the codebase.** Whenever adding a new event, variant, module, or registry entry would otherwise require teammates to remember a second place to update, encode that rule at the earliest, cheapest automated gate instead of relying on prose or discipline.

- **Structure over convention (Clean Code, Ch. 17, G27, p. 301)** — Make forgetting a co-change or violating a boundary fail to compile. Prefer closed types with exhaustive dispatch (no silent catch-all fallback that hides missing variants), narrow module/package visibility, and narrow abstract contracts over open hierarchies, runtime class-to-handler lookup maps, or prose conventions.
- **Guard the boundary with a test (Clean Code, Ch. 8, p. 120)** — A rule that lives only in documentation erodes over time. Express both durable module/layer dependency boundaries and co-change/parity invariants ("whenever A changes, B must stay in sync" — registries, schemas, catalogs, event mappings) as automated architecture or contract tests so every test run catches drift, paired with deterministic static gates.
- **Static-gate exit-code contract** — Treat static-gate results conservatively: `0` is a clean pass only when no unresolved errors or skipped checks remain; non-zero exits for violations (for example `1`), usage or environment errors (for example `2`), and incomplete analysis (for example `3`) are all non-passing.
- **Add constraints early** — Decide and introduce the closed type, boundary test, or parity check during design and planning when the first event, contract, or boundary is created (while reference count is still one), before callers scatter.
- **Explicit gaps over silent prose** — Record any durable rule without an automated gate yet as an explicit enforcement gap (reason + closing condition) instead of treating prose alone as sufficient protection.
- **Workspace-tailored enforcement** — Keep concrete language versions, compiler constructs, and tool syntax in language layers or project guides rather than in this language-neutral rule.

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

- Follow the **Stepdown rule / Vertical Ordering** (Clean Code Ch. 3, p. 37; Ch. 5, pp. 84–85): place each supporting helper immediately below its caller so the file reads in top-down narrative order from the main idea to finer details. Apply **Vertical Separation** (`G10`, Ch. 17, p. 292) by keeping declarations and variables close to where they are used.

- Preserve behavior, respect the language's definition and initialization order when arranging code, and defer mechanical layout (indentation, line width, alignment, brace style) to the repository's formatter and team conventions (`G24`, *Follow Standard Conventions*, Clean Code Ch. 17, pp. 299–300; Team Rules, Ch. 5, pp. 90–92).

- Use names and structure to explain the implementation rather than explanatory comments, and enforce comment hygiene (`C1–C5`, Clean Code Ch. 4, pp. 55–74; Ch. 17, pp. 286–287):
  - Keep comments free of inappropriate metadata (`C1`) and delete obsolete or drifted comments and doc comments after refactors (`C2`).
  - Remove redundant noise comments that only restate the code (`C3`) and keep necessary comments concise, accurate, and clearly linked to the code they describe (`C4`).
  - Delete commented-out code (`C5`) rather than leaving dead blocks behind version control.
  - Preserve required public API documentation, legal notices, and justified tool directives.

For example, put the invoice summary operation first. Keep the item-counting and display helpers nearby in the order the reader encounters them.

## Refactor on green

Use the relevant checklist for a review, a standalone refactor or a scheduled refactor. During planned development wait for the agreed trigger. For a review, report findings and evidence without editing.

These five steps guide one refactor. They require no extra roles or commits.

1. **Discover** — Confirm the scope, expected behavior and affected tests. Trace values from producers through conversions to consumers. Locate the rule's owner and its observable effects. Establish a passing baseline before edits. Report missing evidence or failures and resolve the baseline separately.
2. **Challenge** — Even when tests pass, question the design and its assumptions. Is this operation needed? Does a consumer reconstruct a decision the producer already made? Could another caller bypass the rule? Which plausible defect would leave the tests green?
3. **Evaluate** — Apply the checklist across the recorded range. Compare a simpler design with the current one. Identify the concrete benefit, the guarantees at risk and the evidence that protects them. Report behavior or contract changes separately for Red. Flag missing coverage of existing behavior for a planned boundary test.
4. **Refactor** — Edit only when the evidence supports a concrete improvement within scope. Make one cohesive, behavior-preserving change at a time. **Anti-Lift-and-Shift:** when splitting or extracting code, preserve observable behavior and contracts — never copy legacy flagged control flow, selector parameters, or mixed `try`/`catch` blocks verbatim into the new helper; simplify them as part of the extraction. Run the affected tests after each change. Fix or undo any regression from that change before continuing.
5. **Verify** — Compare observable results and defect detection with the baseline. Cite the code paths, test cases and results behind each finding. Explain exclusions and remaining risks. Even when no edit is warranted, show which assumption you checked and why the current design holds.

### Mandatory mechanical sweep

Before signing off on any refactor or review, enumerate every instance in scope (using deterministic sensor/linter output when available) and record its disposition in a table — never skim prose bullets into a blanket pass:

| Category | Check | Disposition |
|---|---|---|
| Selector / flag parameters | Every `boolean`, `enum`, or `int` parameter branching into distinct behaviors (`F3`/`G15`) | `FIX (<change>)` · `JUSTIFY (<stored value / contract>)` · `0 found (<scope/tool verified>)` |
| Mutable control-flow flags | Every local boolean flag written across `try`/`catch` and read in `finally` or afterwards | `FIX (<change>)` · `JUSTIFY (<rationale>)` · `0 found (<scope/tool verified>)` |
| Non-`void` mutators | Every non-`void` method mutating state or performing I/O (CQS, Ch. 3) | `FIX (<change>)` · `JUSTIFY (<atomic CAS/queue/race rationale>)` · `0 found (<scope/tool verified>)` |
| Negative conditions | Every `!` condition, especially `if (!x) ... else ...` and repeated lone `if (!flag)` (`G29`) | `FIX (<change>)` · `JUSTIFY (<guard clause / rationale>)` · `0 found (<scope/tool verified>)` |
| Near-cap classes | Every class sitting near ~85–100% of a size/complexity ceiling (threshold compression, Ch. 10) | `FIX (<extracted collaborator>)` · `JUSTIFY (<single cohesive actor>)` · `0 found (<scope/tool verified>)` |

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

### Concurrency and thread safety

- **Separate concurrency from domain logic (SRP — Clean Code, Ch. 13, p. 181; Appendix A, pp. 319–321)** — Keep thread management, locks, and scheduling separate from pure domain rules so each can evolve and be tested independently.
- **Limit shared data and scope (Clean Code, Ch. 13, pp. 181–182, 185)** — Identify who owns each mutable resource and which readers and writers share it. Prefer immutable snapshots, data copies over shared mutation, and thread partitioning so threads operate on independent subsets of state.
- **Prevent check-then-act races and know your library (Clean Code, Ch. 13, pp. 182–183; Appendix A, pp. 326–329)** — Make a check and its update atomic (for example, conditional writes or compare-and-set atomics); a process-local lock cannot protect against writers in other processes. Prefer proven thread-safe collections, executors, and non-blocking atomics, and watch for non-thread-safe library types shared across threads.
- **Keep critical sections small and prevent liveness failures (Clean Code, Ch. 13, p. 185; Appendix A, pp. 333–339)** — Keep synchronized sections minimal. Acquire multiple locks in a consistent global order to break circular wait and prevent deadlocks; avoid waiting on external I/O or invoking foreign callbacks while holding a lock. Guard against **starvation** (unfair scheduling or long-held locks blocking waiting threads) and **livelock** (threads repeatedly yielding or retrying without making progress).
- **Design bounded shutdown early (Clean Code, Ch. 13, pp. 183–186)** — Model classic execution patterns (producer–consumer, readers–writers, dining philosophers) explicitly. Give background work an owner that observes failures, enforces bounded shutdown timeouts, terminates producer–consumer loops cleanly (never leaving threads blocked on a signal that will not arrive), and waits for completion before releasing shared resources.
- **Test concurrent code thoroughly (Clean Code, Ch. 13, pp. 186–191; Appendix A, pp. 339–342)** — Treat spurious failures as candidate concurrency bugs; never dismiss a failure as a one-off because a rerun passed. Make non-threaded code work first, then make threaded code pluggable and tunable (thread counts, collaborator speeds, real vs double collaborators, iteration counts). Run with more threads than processor cores and across target environments or stress runs to force context switches, and instrument or jitter execution when diagnosing rare interleavings.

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
