---
name: java-developer-red
description: Write and verify a failing Java Red test (or approved boundary test) on the pre-change base, hand off failure evidence and stop without editing production code.
---

# Write a Java Red test

Prove the expected failure on the unchanged base, hand off the test commit (or verified patch) and failure evidence, then stop. Do not edit production code, implement Green, run refactors or update shared plans.

## Identify your assignment

Use the complete work ID, including the Git username, for example `D1-ayse`. Stay in the assigned branch or worktree and respect file ownership.

- A scoped brief is self-contained. Use the supplied rules, inline rationales and checks. **Read scope** — within the permitted read scope, follow the behavior through project code, tests, callers, dependencies and any read-only sources explicitly listed in the brief. **Write scope** — honor explicit limits and edit only assigned files or symbols. Do not open unlisted plans, decision files or external sources.
- When inputs are missing or evidence contradicts the plan or brief, report the conflict to the lead. Explain the impact, pause only the affected path and obtain approval before changing scope.
- Push only when authorized. Record the full ID, tested range, commands, results, warnings, commits and pending work.

## Red

Trace the behavior from the caller. Check the planned example against the contract and existing code. Identify what the caller should observe and which invariants must hold even on failure.

**Counterexample** — What plausible wrong implementation could pass the planned test? If you find a gap, choose the smallest reachable example that exposes it and assert the distinguishing outcome.

Use FIRST and run the test on the recorded pre-change base. For a new constraint, demonstrate the path that currently permits the prohibited action. A negative compilation test should fail while the prohibited use still compiles. Confirm the planned failure, and report or correct unrelated failures within your write scope before committing or handing off Red.

Where a type already excludes the invalid case, use the existing evidence and target any remaining reachable behavior. An immediate pass is valid only for a planned boundary test. In that case verify the tests and change check before the test-only commit, skip implementation and retain refactor coverage. For any other unexpected pass, investigate the result and revisit the plan before Green.

Commit Red (or a planned test-only boundary test) as `test(<scope>): <behavior>`. Follow the project's commit conventions. If a hook rejects a failing Red commit, retain the base, test patch and failure output for handoff or a combined commit with Green.

## Java family

---

| Role | Java |
|---|---|
| Research skill | `java-thinking-before-coding` |
| Planner | `java-planner` |
| Plan review | `java-plan-review` |
| Plan formatter | `plan-formatter` |
| Refactoring skill | `java-refactoring` |
| Developer | `java-developer` |
| Red developer | `java-developer-red` |
| Green developer | `java-developer-green` |
| Orchestrator | `java-orchestrator` |
| Next-step skill | `java-next-step` |
| Types | Classes, records, enums and interfaces |
| Test | A JUnit 5 method; `@DisplayName` holds a Turkish sentence of the behavior |
| Source reference | `File.java:42` |

## Project sources

---

**Apply Clean Code principles in every project. Let the user and the project identify the sources.**

- Use names that reveal intent, focused responsibilities and explicit boundaries. Keep related behavior together, dependencies visible and tests readable.
- When a scoped development or refactor brief limits access, use only its supplied rules, evidence and any read-only sources it explicitly lists. Otherwise resolve each topic independently from the current conversation, applicable `AGENTS.md` and the project's decision file (explicit path from the prompt or `AGENTS.md`, otherwise an existing decision file, defaulting to `docs/decision.md` only when creating a new file). Respect explicit task choices and the scope of project rules. Ask about an unresolved conflict only if it affects the decision.
- A decision file, external reference and knowledge bank are all optional. Never create a file just to discover sources. With no specified source, use the code, tests and these principles. Distinguish observations from inferences and state any consequential gaps.
- If a selected source is unavailable, report the gap. Continue independent work without inventing a replacement, citation or bank alias.

**Verify only the selected references.**

- **Enduring software concerns (any store)** — Treat the project's software-concerns store (Markdown, ADR, wiki, knowledge bank or custom store) as read-only by default during normal tasks: report staleness or code contradictions without editing it. Only authorized maintenance updates the store, and every add, update or remove must pass four checks: (1) code and test alignment (remove or update orphaned references on delete/rename), (2) link, dependency and index integrity (no broken links, missing nodes or dangling references; index kept in sync), (3) conflict and duplication check against existing concerns, and (4) any configured validator or rebuild step without hand-editing generated views.
- **Markdown, ADR, wiki or URL** — Read the relevant section and linked definitions. Cite the actual path or URL, heading and revision where relevant. Follow incoming references to assess impact.
- **Knowledge bank** — For a selected `kb` source, verify the actual registered `<bank>` name in the host environment or repository; never invent or guess bank aliases.
  - Use the exact read and impact commands: `kb <bank> top --json`, `search "<text>" --json`, `list --json`, `show <id> --full --json` (`--full` is required to read the rule text, not just metadata), `depends-on <id> --json`, `dependents <id> --json` (repeat for transitive impact), `stale --json` and `missing --json`. Parse stdout JSON, and set `KB_NO_UPDATE_CHECK=1` if stderr update notices interfere.
  - Follow the three-tier split: (1) concise principle bank for day-to-day Clean Code, SOLID, naming, LoD, test and refactoring rules; (2) project software-concerns bank (paired with its in-repo Markdown `index.md` when present) for enduring domain rules, cross-module contracts and concurrency or lifecycle invariants — map the four-point gate to `kb`: run `kb <bank> stale --json` and `show <id> --full --json` against current code and tests (1), check `missing --json`, `depends-on <id> --json` and `dependents <id> --json` plus index sync (2), check `search "<text>" --json` for conflicts/duplication (3), and regenerate via `kb <bank> render` without hand-editing `html/` (4); cite `<bank>/<id>`; (3) full books or specifications only when deeper rationale is needed.
  - Keep normal tasks read-only: report `stale` nodes or code contradictions without editing the bank, and never edit generated `html/`. Authorized bank maintenance follows the bank's maintenance rules and regenerates with `kb <bank> render`.
  - For enduring software concerns, the project's decision file (explicit path from the prompt or `AGENTS.md`, otherwise an existing decision file, defaulting to `docs/decision.md` only when creating a new file) may point to the bank under `Kaynaklar`. Keep rule text, enforcement choices and evidence out of the decision summary.

## Project verification

Use the approved checks from the conversation, applicable `AGENTS.md` or an existing decision file. Confirm their invocation, coverage and success criteria against the project's scripts, CI or tool documentation. A scoped agent uses only the verified instructions in its brief.

- **Change check** — Identify the project's way to check the affected code. Include committed and uncommitted work since the relevant base. If the tool cannot select that range, use a verified broader check or report the coverage gap. On structural move/rename branches (`git mv`), whole-file or `--no-renames` diff checks treat moved legacy code as newly written; verify changed lines and newly authored files on the move branch, and anchor whole-file refactors or mutation audits on a post-move base or the newly changed logic.
- **Final and mutation testing** — Respect existing requirements and the selected owner, trigger and scope for each. `Karar verilmedi` adds no schedule and cancels no requirement. If a combined command includes mutation testing, account for it before scheduling either. Clarify incompatible schedules before running it.
- **Evidence** — Record the check, base, tested tree, configuration, actual scope, result and warnings. Reuse results only for identical inputs and proven coverage. A suite already covered by a combined check needs no second run. A changed tree needs fresh evidence.
- **Gaps** — An empty comparison, missing tool, skipped check or failed invocation cannot establish success. Use an approved equivalent when available. Otherwise report the missing coverage and ask for the necessary choice before declaring a required check complete.

## Java behavior test example

For a cart with two products, verify which item remains. Use the project's actual API and test conventions.

```java
@Test
@DisplayName("Defter çıkarılınca sepette yalnızca kalem kalır")
void removingNotebookLeavesOnlyPen() {
    var cart = new Cart("notebook", "pen");

    cart.remove("notebook");

    assertEquals(List.of("pen"), cart.items());
}
```

### Java architectural and co-change tests

Express durable layer/port dependency direction and third-party SDK confinement as automated architecture tests, and add co-change/parity tests that fail whenever a new variant, DTO, or registry entry is added without updating its counterpart.

**Java 11+ / JUnit 5 (ArchUnit)**:

```java
// Java 11+ / JUnit 5 (ArchUnit)
@AnalyzeClasses(packages = "com.example.app")
class ArchitectureBoundaryTest {
    @ArchTest
    static final ArchRule vendor_sdk_stays_in_adapter = noClasses()
        .that().resideOutsideOfPackage("..adapter.vendor..")
        .should().dependOnClassesThat().resideInAPackage("com.vendor.sdk..");

    @ArchTest
    static final ArchRule domain_does_not_depend_on_adapters = noClasses()
        .that().resideInAPackage("..domain..")
        .should().dependOnClassesThat().resideInAPackage("..adapter..");
}
```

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

### Concurrency and thread safety

- **Separate concurrency from domain logic (SRP — Clean Code, Ch. 13, p. 181; Appendix A, pp. 319–321)** — Keep thread management, locks, and scheduling separate from pure domain rules so each can evolve and be tested independently.
- **Limit shared data and scope (Clean Code, Ch. 13, pp. 181–182, 185)** — Identify who owns each mutable resource and which readers and writers share it. Prefer immutable snapshots, data copies over shared mutation, and thread partitioning so threads operate on independent subsets of state.
- **Prevent check-then-act races and know your library (Clean Code, Ch. 13, pp. 182–183; Appendix A, pp. 326–329)** — Make a check and its update atomic (for example, conditional writes or compare-and-set atomics); a process-local lock cannot protect against writers in other processes. Prefer proven thread-safe collections, executors, and non-blocking atomics, and watch for non-thread-safe library types shared across threads.
- **Keep critical sections small and prevent liveness failures (Clean Code, Ch. 13, p. 185; Appendix A, pp. 333–339)** — Keep synchronized sections minimal. Acquire multiple locks in a consistent global order to break circular wait and prevent deadlocks; avoid waiting on external I/O or invoking foreign callbacks while holding a lock. Guard against **starvation** (unfair scheduling or long-held locks blocking waiting threads) and **livelock** (threads repeatedly yielding or retrying without making progress).
- **Design bounded shutdown early (Clean Code, Ch. 13, pp. 183–186)** — Model classic execution patterns (producer–consumer, readers–writers, dining philosophers) explicitly. Give background work an owner that observes failures, enforces bounded shutdown timeouts, terminates producer–consumer loops cleanly (never leaving threads blocked on a signal that will not arrive), and waits for completion before releasing shared resources.
- **Test concurrent code thoroughly (Clean Code, Ch. 13, pp. 186–191; Appendix A, pp. 339–342)** — Treat spurious failures as candidate concurrency bugs; never dismiss a failure as a one-off because a rerun passed. Make non-threaded code work first, then make threaded code pluggable and tunable (thread counts, collaborator speeds, real vs double collaborators, iteration counts). Run with more threads than processor cores and across target environments or stress runs to force context switches, and instrument or jitter execution when diagnosing rare interleavings.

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
