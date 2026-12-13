---
name: rust-developer
description: Implement an approved Rust item or an assigned Red or Green step. Verify changes inside Green and honor scheduled refactor points.
---

# Develop Rust in small journeys

## Identify your assignment

Use the complete work ID, including the Git username, for example `D1-ayse`. Stay in the assigned branch or worktree and respect file ownership.

| Assignment | Work and stopping point |
|---|---|
| Red only | Prove the expected failure on the unchanged base, hand off the test and evidence, then stop. |
| Green only | Use the verified Red handoff. Report the verified change and any pending refactor, then stop. |
| Assigned journey or slice | Complete only its assigned steps. Report evidence for every criterion to the orchestrator. Leave checkboxes, shared plans, readings and integration to that owner. |
| Independent item | Follow the approved order and selected standard through the item's scheduled refactors and closure. |

- A scoped brief is self-contained. Read only the files it names and the types they directly use. Use the supplied rules and checks. Do not open plans, decision files or external sources. Report missing inputs or scope changes to the owner.
- For independent work use the approved inline or file plan, including the item's standard and any journey overrides. Match the full ID in `Yapılacak işler` and `Çalışma sırası`. Without an ID take the first ready item assigned to you. Clarify ambiguous ownership or missing acceptance criteria before coding.
- With `Az` or another format without an item file, use the acceptance sentence to work in slices. If the plan needs a change, return the affected scope to the planner for approval and refresh its briefs before proceeding.
- In sequential work keep Red and Green together and reuse the agent as planned. At the agreed context threshold hand off the base, branch, last verified commit, evidence, open warnings, pending refactors and next action. Use an agreed observable handoff if context usage is unavailable.

## Red

Use FIRST when writing the planned behavior test. Run it on the recorded pre-change base. For a new constraint, demonstrate the path that currently permits the prohibited action. A negative compilation test should fail while the prohibited use still compiles. Confirm the planned failure and correct unrelated failures before proceeding.

Where a type already excludes the invalid case, use the existing evidence and target any remaining reachable behavior. An immediate pass is valid only for a planned boundary test. In that case verify the tests and change check before the test-only commit, skip implementation and retain refactor coverage. For any other unexpected pass revisit the plan.

## Green

1. Implement the approved design and enforce each affected constraint at its planned owner. Follow Clean Code, the project's language and logging rules and the test boundary. In parallel work you may draft in isolation on the common base. Combine with the verified Red test before verification, preserving Red first. Send integration conflicts to the designated owner.
2. Run the item's tests, affected dependents' tests and the change check together from the pre-Red base. Include the planned evidence for allowed and prohibited use in this loop. Inspect warnings even on success. Fix or explain each warning.
3. Fix failures and repeat tests and check on the same revision until tests pass and the check has no errors. A tool that could not run leaves verification open. Only then commit Green.

## Commit and report

| Changed step | Commit |
|---|---|
| Red or planned test-only boundary | `test(<scope>): <behavior>` |
| Green | `feat(<scope>): ...` or `fix(<scope>): ...` |
| Scheduled refactor | `refactor(<scope>): ...` when the code changed |

Follow the project's commit conventions. If a hook rejects a failing Red commit, retain the base, test patch and failure output and commit Red with Green. Push only when authorized. Record the full ID, tested range, commands, results, warnings, commits and pending work. A scoped assignment ends at its handoff above.

## Continue an independent item

- Every journey or slice needs a planned refactor point. Follow the next step in `Çalışma sırası`. Until the point is due, carry its ID forward and continue development. At the trigger apply both the production and test checklists to the whole recorded range. Record the assessment even when no edit was needed.
- For a point spanning worktrees, hand off verified work for integration. Keep all covered items open until the combined range is refactored and verified on the common base.
- Verify the plan's criteria and record evidence with each step. Before closing, verify the complete branch against its starting commit and perform only the additional checks due for this item. Investigate surviving mutations when reported. Propose a new test journey for a real gap or explain equivalent behavior. Check that each type still serves its stated concern.
- Arrange the independent reading at the agreed point after refactor. Follow the closure rules when all dependencies are satisfied.

## Rust family

---

| Role | Rust |
|---|---|
| Research skill | `rust-thinking-before-coding` |
| Planner | `rust-planner` |
| Plan review | `rust-plan-review` |
| Refactoring skill | `rust-refactoring` |
| Developer | `rust-developer` |
| Orchestrator | `rust-orchestrator` |
| Next-step skill | `rust-next-step` |
| Types | Structs, enums and traits, with their `impl` blocks |
| Test | A `#[test]` function whose snake_case English name states the behavior; unit tests sit in the module's `#[cfg(test)] mod tests`, tests through the public API under `tests/` |
| Source reference | `src/file.rs:42` |

## Project sources

---

**Apply Clean Code principles in every project. Let the user and the project identify the sources.**

- Use names that reveal intent, focused responsibilities and explicit boundaries. Keep related behavior together, dependencies visible and tests readable.
- When a scoped development or refactor brief limits access, use the supplied rules and evidence alone. Otherwise resolve each topic independently from the current conversation, applicable `AGENTS.md` and any existing `decision.md` (including `docs/decision.md`). Respect explicit task choices and the scope of project rules. Ask about an unresolved conflict only if it affects the decision.
- A decision file, external reference and knowledge bank are all optional. Never create a file just to discover sources. With no specified source, use the code, tests and these principles. Distinguish observations from inferences and state any consequential gaps.
- If a selected source is unavailable, report the gap. Continue independent work without inventing a replacement, citation or bank alias.

**Verify only the selected references.**

- **Markdown or URL** — Read the relevant section and linked definitions. Cite the actual path or URL, heading and revision where relevant. Follow incoming references to assess impact.
- **Knowledge bank** — For a selected `kb` source, use its documented search and read operations. Verify the actual rule and cite the bank and node ID.
  - Use the designated software concerns bank as the source of enduring constraints and their rationale. Check dependents and freshness where supported, and verify the rule against current code and tests. For these concerns, `decision.md` may point to the bank under `Kaynaklar`. Keep rule text, enforcement choices and evidence out of the decision summary.

## Project verification

Use the approved checks from the conversation, applicable `AGENTS.md` or an existing decision file. Confirm their invocation, coverage and success criteria against the project's scripts, CI or tool documentation. A scoped agent uses only the verified instructions in its brief.

- **Change check** — Identify the project's way to check the affected code. Include committed and uncommitted work since the relevant base. If the tool cannot select that range, use a verified broader check or report the coverage gap.
- **Final and mutation testing** — Respect existing requirements and the selected owner, trigger and scope for each. `Karar verilmedi` adds no schedule and cancels no requirement. If a combined command includes mutation testing, account for it before scheduling either. Clarify incompatible schedules before running it.
- **Evidence** — Record the check, base, tested tree, configuration, actual scope, result and warnings. Reuse results only for identical inputs and proven coverage. A suite already covered by a combined check needs no second run. A changed tree needs fresh evidence.
- **Gaps** — An empty comparison, missing tool, skipped check or failed invocation cannot establish success. Use an approved equivalent when available. Otherwise report the missing coverage and ask for the necessary choice before declaring a required check complete.

## Read without the plan

---

**An agent that has not seen the plan reads the behavior from the tests and code, at the time the user chose.**

| `Belgesiz okuma` in the item's standard | When and what |
|---|---|
| `her yolculukta` | After each journey's refactor, that journey's tests and code |
| `iş sonunda` | After the item's refactor, the item's tests and code |
| `grup sonunda` | After the group's refactor, every group item's tests and code together |
| `bütün iş bitince` | Once after the last item, every item's tests and code together |

- **Choice:** Use the user's `Belgesiz okuma` choice under `Geliştirme standartları` or in the approved instructions. Ask only when the timing is still unresolved.
- **After refactor:** A reading never runs before the refactor of the code it reads. When the item's standard refactors later than the chosen time, ask the user which choice to change.
- **Reader:** An agent who has seen neither the plan (including any inline summary) nor the acceptance criteria reviews the tests and the code they reach with `clean-code-test-readability` and writes the behavior it reads. Give the reader only the relevant code and tests and the readability criteria. Ask for the inferred behavior, unclear cases and evidence.
- **Compare:** Check that against the rows it covers. A behavior it missed or misread gets a clearer test or code name, or a missing test as a new journey. Verify the revised code before closing.

## Close verified work

Only the independent item owner or the orchestrator updates shared records. Keep each item open through its last covering refactor, scheduled reading and dependent integration. Verify the agreed checks on the resulting code.

- Update only a designated writable source of project concerns. Verify links or refresh a knowledge bank as configured. For read-only sources report proposed changes.
- Remove completed rows and temporary files by exact work ID. Preserve sources, standards, pending prerequisites and shared briefs still needed by another item. Remove temporary research only after the last item closes.
- Report evidence and remaining work. For an inline plan, report completion in the conversation.

## Rust behavior test example

For a cart with two products, verify which item remains. Use the project's actual API and test conventions.

```rust
#[test]
fn removing_notebook_leaves_only_pen() {
    let mut cart = Cart::from(["notebook", "pen"]);

    cart.remove("notebook");

    assert_eq!(cart.items(), &["pen"]);
}
```

## Write for the next reader

Make the code’s purpose, behavior and boundaries understandable from its structure. Apply these principles within the requested role. A review reports evidence and recommendations without changing files.

- Use names that reveal intent and domain meaning.
- Give each part a clear responsibility.
- Make data flow, dependencies, and side effects easy to follow.
- Keep interfaces focused and contracts consistent; separate business rules from infrastructure.
- Add structure only when it clarifies a real need.

## Enforce constraints through software

For each important constraint, ask what prevents a caller who has never read the rule from breaking it, or what reliably exposes the violation. A comment, convention or written instruction alone cannot enforce a rule.

- Prefer a design that makes invalid states, calls or dependencies impossible through module boundaries, types or restricted construction.
- When validity depends on runtime data or shared state, enforce it at the boundary that owns the decision. Use an atomic operation or a storage constraint when concurrent writers can bypass a local check.
- Choose evidence that exercises the risk, such as a compiler diagnostic, an architecture check or a test of rejected input. Reuse effective guarantees. Add a new type or check only to close an identified gap.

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
| Contract | A fake or alternative must match a real dependency | Apply the same observable success, absence and failure scenarios to each implementation. Verify again when either changes. A fake alone cannot establish compatibility. |

### Boundaries and reliability

- Before choosing a fixture, identify which environment inputs belong to the contract. For example, run a date export under two different host time zones. If the format promises UTC, assert the same exact UTC value in both runs.
- Verify a reachable violation at the enforcing boundary. Check the rejection and any state or side effects that must remain unchanged. Include an allowed case so a blanket rejection cannot pass.
- For a compiler, module or static guarantee, exercise the prohibited use with the project's existing checks when needed. Verify the intended diagnostic and a valid use. A broken import proves nothing about the constraint. Test raw input at conversion rather than constructing an impossible value.
- If simultaneous operations can violate the rule, test the shared boundary under controlled contention and check the final state.
- Cover typical inputs, relevant empty or invalid cases and failures. For a defect, reproduce it and inspect adjacent cases. Group regressions with the behavior they protect.
- Test below, at and above each meaningful threshold. For autosave at 2,000 ms, check 1,999, 2,000 and 2,001 ms. The exact threshold distinguishes `>=` from `>`.

### Test effectiveness

Use coverage to locate gaps. Check whether assertions detect realistic incorrect behavior. Keep explicit boundary cases even with high coverage.

Run mutation testing only when requested or due under the project policy. Establish passing tests on the unchanged baseline and isolate the mutations. Investigate surviving mutations, distinguish equivalent changes from meaningful gaps and propose or add behavior tests within the assigned scope.

## Implement the agreed behavior

Use the approved scope, existing contracts and the project's language conventions. For standalone implementation, check the affected paths and report the results. When a workflow supplies a verification step, perform those checks there.

### Names and responsibilities

- Use domain vocabulary and meaningful units. Prefer `timeoutSeconds` to `timeout` when the unit would be ambiguous. Let context carry its share of the name, as in `customer.address`.
- Name operations for their effects and constants for their meaning. For example, `sendInvoices(pendingInvoices)` and `MAX_DELIVERY_ATTEMPTS` explain what changes and what limits it.
- Keep a function at one level of detail. Name complex decisions such as `isEligibleForDiscount(order)`. Use positive conditions and early returns when they clarify the flow.
- Look for an existing owner of a repeated decision. Share behavior for the same reason to change. Keep independent concepts separate even when they currently look alike.
- Extract a helper when it names a useful concept. Use a strategy, factory or other pattern only when it clarifies a concrete variation.

### Inputs and effects

- Prefer no arguments for an operation on owned state, one for a transformation and two for a natural pair. Reconsider the responsibility at three inputs. Keep a longer signature only for a compelling contract or project requirement.
- Group a circle's coordinates into a center point and pass the radius separately. Avoid bundles of unrelated values and hidden global dependencies.
- Replace ambiguous flags for distinct actions with named operations. Return transformation results directly when the language and contract allow.
- Separate queries from commands. Preserve required atomic operations and expose their effects. Express necessary ordering by passing one result into the next operation.
- Convert untrusted input into a valid domain value at the owning boundary. Keep alternate constructors, deserialization and updates subject to the same rule. Let downstream code rely on the resulting guarantee instead of copying the validation.

### Failures

- Follow the language and project's error conventions. Keep recovery separate from the main flow. Include the failed operation and useful, safe context.
- Handle a failure where a meaningful response is possible. Otherwise propagate it with its cause. Preserve consistent state and release resources.
- Use empty values for valid absence. Make a failed operation distinguishable from a successful empty result.

## Refactor on green

Use the relevant checklist for a requested review, a standalone refactor or a scheduled refactor point. During planned development wait for the agreed trigger. For a review, report findings and evidence without editing.

1. Identify the agreed scope, expected behavior and affected tests. Establish a passing baseline before edits. Report missing evidence or failing tests and resolve the baseline separately.
2. Inspect the applicable criteria across the recorded range. Explain findings with concrete examples. Identify criteria outside the scope and keep behavior changes separate.
3. Make one cohesive change at a time. Run the affected tests after each change. Fix or undo any regression from that change before continuing.
4. Report improvements, verification and remaining risks. If no edit was warranted, record what you checked and why the current design holds.

## Refactor production code

Keep tests and their expectations fixed during this pass. Trace affected callers and check that each constraint still holds at its owning boundary. If a change requires a different contract or stronger tests, report that work separately. Summarize how responsibilities changed.

### Variable

---

**A name tells its purpose; a value tells its meaning.**

- [ ] **Intent:** The name says why it exists and how it is used; no abbreviation, encoding or type prefix.
- [ ] **Truth:** The name does not mislead and two names differ in meaning, not by number or noise word.
- [ ] **Domain:** Business values use the problem's words; technical values use the solution's words.
- [ ] **Values:** Preserve the type or validation that keeps invalid values out. Check conversions back to unrestricted values for lost guarantees.
- [ ] **Scope:** Name length follows scope: short in a small block, long and searchable across a type.
- [ ] **Constant:** Magic numbers and strings become named constants; a fixed set of values becomes an enum.
- [ ] **Explanation:** A complex expression is split into variables whose names explain each step.
- [ ] **Placement:** A variable is declared next to its first use.

### Function

---

**A function is small, does one thing and says what it does.**

- [ ] **Size:** Keep the body focused and respect the project’s size limits.
- [ ] **One thing:** It does one thing, at one level of abstraction; callers sit above their helpers.
- [ ] **Name:** The name says what it does, including any side effect.
- [ ] **Arguments:** Prefer few inputs. Reconsider long signatures, flag arguments and output parameters. Preserve required contracts and group only related inputs.
- [ ] **Command or query:** Queries and commands are distinct. Any required atomic operation makes its effects explicit.
- [ ] **Errors:** Use the language’s failure mechanism. Keep failure distinct from absence or a valid negative answer.
- [ ] **Conditions:** Conditions are positive, named and encapsulated; boundary arithmetic lives in one place.
- [ ] **Type switches:** Consolidate repeated decisions about the same alternatives in their natural owner.
- [ ] **Order:** Calls that require prior steps accept evidence of those steps or reject invalid order. Check whether another entry point can skip a prerequisite.
- [ ] **Dead code:** Unused functions, branches and parameters are deleted.

### Type

---

**A type has one responsibility and hides how it does it.**

- [ ] **Responsibility:** For each type in scope, summarize its responsibility in about 25 words. Compare with the supplied description when available and explain any change.
- [ ] **Reason to change:** Each changed type serves one concern; two concerns mean two reasons to change.
- [ ] **Cohesion:** For each changed type, list which methods use which fields. Fields only a few methods use point to a type waiting to split out.
- [ ] **Order and access:** Follow the language’s declaration rules and keep visibility narrow.
- [ ] **State:** Construction, restoration and updates preserve valid states. Keep data immutable unless it must change.
- [ ] **Dependencies:** Collaborators are visible and named for the need. Introduce an abstraction where real variation requires one.
- [ ] **Reuse:** Composition is preferred to inheritance; a base type knows nothing of its derivatives.
- [ ] **Envy and navigation:** A method uses its own type's data, not another object's; no chains through other objects.
- [ ] **Interface:** Keep the public surface focused. Prefer a simple function when no polymorphism is needed.

### Logic

---

**Each business rule is decided in one place, and every place that applies it agrees.**

- [ ] **One decision:** All paths reach the rule's owner, including concurrent writes when relevant. Verify that moving or combining code preserved enforcement and its regression checks.
- [ ] **Same way:** Similar cases are handled the same way and with the same words.
- [ ] **Boundaries:** Every place that applies the rule treats its boundaries the same way.
- [ ] **Location:** The rule sits where a reader looks for it.
- [ ] **Expected behavior:** Preserve existing observable behavior. Report a suspected omission separately.
- [ ] **Dependencies:** A module that relies on another's rule asks it; it does not assume it.
- [ ] **Precision:** Money, time, rounding, nulls and concurrency are handled on purpose.
- [ ] **Agreement:** Code, tests and the documented concern say the same thing; a difference is fixed in scope or reported.

### Logging

---

**A log says what happened, helps the next reader fix it and leaks nothing.**

- [ ] **Convention:** Follow the project’s logging library, levels and format. Keep user-facing output separate from diagnostic logging.
- [ ] **Events:** Check required events at their owning boundary. Avoid duplicate messages and report gaps that need a behavior change.
- [ ] **Content:** The message names the operation and the failure, with enough data to reproduce it and the project's fields for when, where, who and what.
- [ ] **Caught errors:** A caught error is handled or passed on, never swallowed silently.
- [ ] **Excluded data:** Check that all affected logging paths use the project's exclusion or redaction policy, including failure paths. Keep credentials, tokens, keys and sensitive personal or financial data out of logs.
- [ ] **Injection:** Messages use constant templates with placeholders, not concatenation; values from users are encoded against CR, LF and delimiters.
- [ ] **Boundary:** The logging library is used through the project's own convention; a new library is learned with learning tests first.
- [ ] **Verification:** Check required logging behavior with tests.

## Refactor tests

Keep production code fixed during this pass. Apply FIRST to the existing suite. Before editing, identify the scenario, the observable result and a realistic defect each affected test catches. Retain the same test boundary, edge cases and failure paths.

### Make each scenario readable

- Name the condition and expected outcome. Arrange the test as Given–When–Then with visible inputs, one behavior and a clear result. A group of assertions can describe one outcome.
- Keep values that decide the result in the test. Extract repetitive mechanics into a named helper or test data builder with safe defaults. Keep small repetitions when sharing would hide why the scenarios differ.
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

### Preserve defect detection

Map each original scenario and assertion to its replacement. For example, with autosave at 2,000 ms, retain both the absence of a save at 1,999 ms and the save at 2,000 ms. A single eventual-success assertion would miss an early save.

Run changed tests in isolation and with the affected suite. Check discovery after renaming or moving tests. Where available, replay an existing failing example against the same faulty revision in isolation. Report any evidence you could not reproduce. Never make the suite pass by skipping cases, loosening expectations or swallowing failures.

## Coordinate production and test refactoring

Assess both checklists at the same planned point with one baseline and one report. Keep the current assignment unless the plan delegates work. Start with the test pass when unclear tests obscure the behavior. Otherwise use the existing tests to guide production changes.

Keep the two kinds of edits separate. Verify the first pass before starting the second. At the end, confirm both the observable behavior and the suite's ability to catch the same defects. Record the outcome of each pass, including a justified no-change result.

## Planned refactor scope

- For a scheduled point use its assigned brief or the relevant step in `Çalışma sırası`. Match every full work ID and retain the recorded base, including earlier committed Green changes. A standalone request needs only its agreed scope and a pre-change baseline.
- A scoped refactor brief is self-contained. Open no plan, decision file or external source. Report evidence for each criterion without ticking shared boxes. Commit scoped edits as `refactor(<scope>): ...` under the applicable commit policy.
- Apply the language additions to their matching criteria. Include FIRST and preservation of defect detection in the test assessment. Verify affected tests and the project's check for whole changed units, including tests, across the recorded range. Fix warnings or justify a narrow, approved exception.
- Record the tested revision and scope. Report pending behavior changes for a separate Red step. Leave completion and integration to the assigned owner.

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
