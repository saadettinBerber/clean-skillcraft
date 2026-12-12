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

Run the planned behavior test on the recorded pre-change base. Confirm the expected failure and correct an unrelated failure before proceeding. An immediate pass is valid only for a planned boundary test. In that case verify the tests and change check before the test-only commit, skip implementation and retain refactor coverage. For any other unexpected pass revisit the plan.

## Green

1. Implement the approved design using Clean Code, the project's language and logging rules and the test boundary. In parallel work you may draft in isolation on the common base. Combine with the verified Red test before verification, preserving Red first. Send integration conflicts to the designated owner.
2. Run the item's tests, affected dependents' tests and the change check together from the pre-Red base. Inspect warnings even on success. Fix or explain each warning.
3. Fix failures and repeat tests and check on the same revision until tests pass and the check has no errors. A tool that could not run leaves verification open. Only then commit Green.

## Commit and report

| Changed step | Commit |
|---|---|
| Red or planned test-only boundary | `test(<scope>): <behavior>` |
| Green | `feat(<scope>): ...` or `fix(<scope>): ...` |
| Scheduled refactor | `refactor(<scope>): ...` when the code changed |

Follow the project's commit conventions. If a hook rejects a failing Red commit, retain the base, test patch and failure output and commit Red with Green. Push only when authorized. Record the full ID, tested range, commands, results, warnings, commits and pending work. A scoped assignment ends at its handoff above.

## Continue an independent item

- Every journey or slice needs a planned refactor point. Follow the next step in `Çalışma sırası`. Until the point is due, carry its ID forward and continue development. At the trigger apply the refactor checklist below to the whole recorded range. Record the assessment even when no edit was needed.
- For a point spanning worktrees, hand off verified work for integration. Keep all covered items open until the combined range is refactored and verified on the common base.
- Verify the plan's criteria and record evidence with each step. Before closing, verify the complete branch against its starting commit and perform the applicable final checks. Check that each type still serves its stated concern.
- Arrange the independent reading at the agreed point after refactor. Preserve standing decisions, outstanding dependencies and shared briefs. Reconcile designated project concerns and close only verified work. Report completion inline for an inline plan.

## Rust family

---

**Role names in this skill stand for these Rust skills, commands and conventions.**

| Role | Rust |
|---|---|
| Research skill | `rust-thinking-before-coding` |
| Planner | `rust-planner` |
| Plan review | `rust-plan-review` |
| Refactoring skill | `rust-refactoring` |
| Developer | `rust-developer` |
| Orchestrator | `rust-orchestrator` |
| Next-step skill | `rust-next-step` |
| Change check | `rust-check` |
| Final check | `rust-final` |
| Types | Structs, enums and traits, with their `impl` blocks |
| Test | A `#[test]` function whose snake_case English name states the behavior; unit tests sit in the module's `#[cfg(test)] mod tests`, tests through the public API under `tests/` |
| Source reference | `src/file.rs:42` |
| Build | Cargo |

- **Change check (`rust-check`):** A local command that checks only the Rust code changed since `HEAD`, or since a given commit with `--since`, so old debt stays out of the way. It runs rustfmt and Clippy with Clean Code thresholds (function length, argument count, flag arguments, panics, printing, ignored results, wildcard imports). `--class` widens it to the whole changed files.
- **Final check (`rust-final`):** Runs once when the work ends, over everything changed since the branch's merge base, committed or not. It runs the whole test suite, then cargo-mutants, which finds code the tests do not really check. Surviving mutants are warnings. Execution or test failures exit 2. A change to tests alone mutates nothing. It needs Cargo and cargo-mutants and leaves `Cargo.toml` untouched. When the branch did not start from the default branch, run `rust-final <base>`.
- **Missing command:** When a command is not installed, explain what it does and ask the user which checks take its place.
- **Law of Demeter:** The `law-of-demeter` CLI reads only Java; check envy and navigation by hand.

## Project sources

---

**Apply Clean Code principles in every project. Let the user and the project identify the sources.**

- Use names that reveal intent, focused responsibilities and explicit boundaries. Keep related behavior together, dependencies visible and tests readable.
- Resolve each topic independently from the current conversation, applicable `AGENTS.md` and any existing `decision.md` (including `docs/decision.md`). Respect explicit task choices and the scope of project rules. Ask about an unresolved conflict only if it affects the decision.
- A decision file, external reference and knowledge bank are all optional. Never create a file just to discover sources. With no specified source, use the code, tests and these principles. Distinguish observations from inferences and state any consequential gaps.
- If a selected source is unavailable, report the gap. Continue independent work without inventing a replacement, citation or bank alias.

**Verify only the selected references.**

- **Markdown or URL** — Read the relevant section and linked definitions. Cite the actual path or URL, heading and revision where relevant. Follow incoming references to assess impact.
- **Knowledge bank** — Only for a selected `kb` source, use `kb "<bank>" search "<topic>"` and `kb "<bank>" show <id>`. Read the node's Markdown under `${XDG_DATA_HOME:-$HOME/.local/share}/knowledge-bank/<bank>/` for the rule. Cite the bank and node ID.
  - For project concerns use `dependents <id>`. Check `stale` when the bank tracks code. Verify affected paths and tests against the working revision.
- **Handoff** — The main agent passes relevant rules, boundaries and verified locations in each scoped brief. A developer or refactor agent with such a brief uses it alone. The orchestrator rechecks relevant evidence at integration.
- **Closure** — Update only a designated writable project concerns source. Verify Markdown links or edit the bank node and run `kb "<bank>" render` if configured. For read-only sources, report proposed updates. Leave reference material unchanged.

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
- **Compare:** Check that against the rows it covers. A behavior it missed or misread gets a clearer test or code name, or a missing test as a new journey; record lasting rationale in the designated project concerns source when available.
- **Delete:** Keep each item's rows, plans and prompts until all covering refactors, readings and dependent integrations have been verified. Preserve `Kaynaklar` and `Geliştirme standartları` when present. With `grup sonunda` they wait for the group's reading and with `bütün iş bitince` for the last item; so do those lines of each item's finish list.

# Write for the next reader

Make the code's purpose, behavior, and boundaries understandable without comments.

- Use names that reveal intent and domain meaning.
- Give each part a clear responsibility.
- Make data flow, dependencies, and side effects easy to follow.
- Keep interfaces focused and contracts consistent; separate business rules from infrastructure.
- Add structure only when it clarifies a real need.

## Make code read like an article

---

**Start with the headline and main idea; unfold the details below. Never write code comments.**

- Give the file a name that works like a newspaper headline: the reader should recognize its subject before opening it.

- Let the opening code explain the main behavior without requiring the reader to study implementation details first.

- Place supporting functions near and preferably below their callers, moving from the main idea to finer details.

- Preserve behavior and respect the language's definition and initialization order when arranging code.

**Example situation:** `invoice_summary.py` produces a short invoice summary. Each invoice has a number and a list of items with quantities. The summary shows the invoice number and total quantity.

```python
def summarize_invoice(invoice):
    item_count = count_items(invoice["items"])
    return format_summary(invoice["number"], item_count)


def count_items(items):
    return sum(item["quantity"] for item in items)


def format_summary(invoice_number, item_count):
    return f"Invoice {invoice_number}: {item_count} items"
```

The file name gives the subject. `summarize_invoice` gives the main idea. The functions below explain how the quantity is counted and the summary is written.

Apply the behavior-test rules throughout. Use the other sections when their scope fits the task; not every change needs every kind of test. Never write code comments.

For test-only requests, report required production changes without implementing them.

Run relevant suites, including all intended modules and packages; report results, exclusions, and remaining gaps.

## How to write a behavior test

---

**Make the situation, action, and expected result clear.**

**When:** Writing or reviewing any test.

- Test through the interface intended for callers of the unit. Check observable results rather than private helpers or internal structure.

- Keep each test focused on one behavior. One method may need several scenarios; one scenario may need several assertions.

- Name the behavior and expected outcome so the test report identifies what stopped working.

- **Use Given–When–Then (Build–Operate–Check).**

  - **Given:** Prepare the initial state, inputs, and necessary dependencies.

  - **When:** Exercise the behavior being tested.

  - **Then:** Compare the observable result with the expected outcome.

  - Separate phases with blank lines and clear names. Literal `given`, `when`, and `then` prefixes are optional.

- Keep decisive values visible; hide incidental detail in helpers. Prefer clarity over removing duplication.

- Derive expected values independently of the implementation. Avoid calculations or branching that reproduce its logic.

- Make assertion failures show the expected result, actual result, and relevant input.

- For new behavior or fixes, confirm the test fails for the intended reason before implementation. When drafting in parallel, verify that failure in isolation on the original code before combining the changes. Existing correct behavior may pass immediately.

**Example situation:** A shopping cart contains a notebook and a pen. Removing the notebook should leave exactly the pen. This illustrative API exposes `Cart`, its `remove` operation, and a public `items` property.

```python
def test_removing_notebook_keeps_pen():
    cart = Cart(items=["notebook", "pen"])

    cart.remove("notebook")

    assert cart.items == ["pen"]
```

The three blocks prepare the cart, remove the notebook, and check the remaining contents.

## How to write unit tests

---

**Exercise a coherent unit with focused inputs and controlled dependencies.**

**When:** A rule or component can be checked without exercising a larger application flow.

- Choose the smallest coherent boundary that exposes the behavior; it may contain several cooperating functions or classes.

- Supply values directly when that is enough. Add a fake or abstraction only when a dependency needs to be controlled.

- Prefer fast, deterministic, controllable real dependencies; otherwise use faithful fakes or focused stubs.

- Verify calls or their ordering when the interaction itself is the contract.

**Example situation:** A discount calculator receives a subtotal of 100 and a discount of 10 percent. Assert a total of 90 directly. This calculation needs no database, clock, or mocked service.

## How to write integration and boundary tests

---

**Verify that cooperating parts work through their real connection.**

**When:** Behavior depends on module wiring, storage, an external API, or an adapter.

- Exercise the path used by production code with the relevant real dependency, including its configuration and data conversion.

- Assert observable results and meaningful failure behavior at that boundary.

- Use isolated resources and explicit environment requirements. Report unavailable prerequisites visibly.

- Retain boundary coverage even when the dependency's API is already familiar.

**Example situation:** Saving a document must persist its new title. Save through the real storage adapter into a temporary database, then reload the document and check its title. This checks the connection between application code and storage.

## How to write learning tests

---

**Turn an uncertain dependency assumption into an executable check.**

**When:** Adopting an unfamiliar API, investigating surprising behavior, or checking an upgrade.

- State one concrete question and call the real dependency as the application intends to use it, outside production code.

- Use a small controlled input that distinguishes the possible behaviors.

- Keep useful checks discoverable by dependency name and run them against the project's resolved version, including after upgrades.

- Investigate changed results before accepting new expectations; check the effect on application behavior.

- Preserve the assumption as an assertion if the check moves into a boundary test. A test name alone does not verify it.

**Example situation:** An XML import depends on the parser rejecting an inline document type declaration (DTD) unless explicitly enabled. Call the real parser with a small document containing a DTD and assert the default rejection. Separately verify that the application's configured import accepts the document.

## How to write contract tests

---

**Keep interchangeable implementations aligned with the behavior their callers rely on.**

**When:** A fake replaces a real dependency or several implementations promise the same interface behavior.

- Run the same observable scenarios against the real implementation and its fake or alternatives.

- Cover the success, absence, and failure behavior that callers rely on.

- Keep the assertions independent of each implementation's internals.

- Recheck the contract when the dependency or fake changes. Passing fake-only tests does not establish compatibility with the real dependency.

**Example situation:** Both a real document store and an in-memory fake promise to retrieve a saved document by ID and report a missing ID as not found. Run those same cases against both stores.

## How to cover edge cases and regressions

---

**Test where behavior changes and where it has already failed.**

**When:** A rule has limits, exceptional inputs, or a reported defect.

- Cover the normal case and relevant empty, invalid, and failure cases.

- Check below, at, and above meaningful thresholds.

- Turn a reported defect into a focused regression test and inspect nearby cases for the same mistake.

- Keep regression and edge cases with the behavior they exercise; separate suites when execution needs differ.

**Example situation:** Autosave becomes due 2,000 milliseconds after the latest edit. Check elapsed times of 1,999, 2,000, and 2,001 milliseconds so a change from `>=` to `>` cannot silently delay saving.

## How to keep tests reliable

---

**Make results independent of timing, execution order, and leftover state.**

**When:** Tests use clocks, randomness, concurrency, shared resources, or external services.

- Control time and randomness; use explicit synchronization instead of arbitrary sleeps.

- Give tests their own mutable state and temporary resources, including cleanup after failures.

- Keep routine tests fast enough to run frequently. Make slower or environment-dependent suites separately runnable.

- Keep skipped tests and their reasons visible. Do not report a test as passed when its checks did not run.

- Investigate flakes and unexpected failures; a successful retry does not explain the cause.

- Preserve behavior assertions when changing test structure.

**Example situation:** A reservation expires at a known time. Advance an injected clock to that instant and check expiration immediately, without waiting for the wall clock or sharing state with another test.

## How to evaluate test effectiveness

---

**Check whether tests detect incorrect behavior, not merely execute code.**

**When:** Reviewing test gaps or seeking stronger evidence for important assertions.

- Use coverage to locate unexercised behavior; no percentage proves correctness.

- Before mutation testing, confirm the relevant tests pass on unchanged code.

- Use focused mutation testing when useful: deliberately alter production behavior in an isolated test workspace and check whether tests fail.

- Investigate surviving mutations. Add behavior tests for meaningful gaps; avoid assertions tied to an equivalent or irrelevant mutation.

- Keep explicit boundary cases even when every generated mutation is detected; tools do not generate every possible defect.

**Example situation:** An autosave test 3,000 milliseconds after the latest edit exercises the 2,000-millisecond threshold, but still passes if `>=` becomes `>`. Coverage alone misses this gap; the exact-threshold test exposes it.

## Write clear code

---

**Make the code understandable from its names, calls, and flow. Never write code comments.**

- **Choose names that explain intent.**

  - Use the project's domain vocabulary consistently.

  - Include meaningful units.

    **Example situation:** A network request has a timeout measured in seconds. `timeoutSeconds` makes that unit clear; `timeout` leaves it unknown.

  - Replace vague names with the actual meaning or action.

    **Example situation:** A function sends pending invoices. `pendingInvoices` identifies its input better than `data` or `info`; `sendInvoices` describes its action better than `process`.

  - Name non-obvious constants and intermediate calculations.

    **Example situation:** A delivery service allows two attempts. `MAX_DELIVERY_ATTEMPTS` explains the limit; `TWO` merely repeats its value.

  - Let the surrounding context carry meaning.

    **Example situation:** An address belongs to a customer object. `customer.address` already identifies whose address it is; `customer.customerAddress` repeats that context.

- **Keep functions focused.**

  - Keep each function's steps at the same level of detail. Separate business actions from string manipulation or storage details.

  - Extract a helper when its name introduces a useful concept, not merely to reduce line count.

  - Name complex conditions by their meaning.

    **Example situation:** Discount eligibility depends on an order's total and items. `isEligibleForDiscount(order)` names that combined decision.

  - Prefer positive conditions over double negatives.

  - Use early returns when they reduce nesting and preserve the intended flow.

- **Prefer fewer arguments: zero, then one, then two.**

  - **Zero:** Prefer when the operation naturally needs no supplied input. The caller has no argument meanings or ordering to decode.

    **Example situation:** A message queue owns its buffered messages and configured destination. `queue.flush()` sends those messages without additional input.

  - **One:** Prefer for an operation on one input. The relationship between the action and its input stays clear.

    **Example situation:** A user's email address needs normalization before storage. `normalizeEmail(email)` operates on that one address.

  - **Two:** Accept when both inputs are necessary and their relationship is clear. Make their roles and order distinguishable.

    **Example situation:** A point on a two-dimensional canvas needs a horizontal coordinate `x` and a vertical coordinate `y`. `Point(x, y)` expresses that natural pair.

  - **Three:** Avoid where possible. Readers must track more roles and ordering, while tests must cover more input combinations. Check whether some values form one meaningful concept.

  - **Four or more:** Strongly avoid. Reconsider the function's responsibility and input model. Retain this many only for a compelling practical reason.

  - Group related values meaningfully.

    **Example situation:** Creating a circle requires its center position and radius. In `makeCircle(x, y, radius)`, `x` and `y` locate the circle's center. Group them into a `Point` named `center`: `makeCircle(center, radius)`. The radius remains the distance from that center to the circle's edge.

  - Never hide dependencies in global state or bundle unrelated values merely to lower the argument count.

- **Make arguments easy to understand.**

  - Pass only the inputs the operation needs.

  - Replace opaque behavior selectors with named operations when they represent distinct actions.

    **Example situation:** A test-page renderer supports a whole test suite or a single test. `renderForSuite()` names the suite mode; `render(true)` hides which mode the flag selects.

  - Return transformation results instead of hiding them in output arguments.

- **Keep behavior visible.**

  - Make the name and signature reveal caller-relevant effects, including mutation, creation, and units.

  - Keep queries distinguishable from state-changing operations.

  - Express required ordering through data flow: pass one operation's result into the next.

  - Preserve necessary atomic operations when clarifying an interface.

- **Reuse meaningful structure.**

  - Look for an existing implementation before adding another.

  - Share repeated rules or algorithms when they represent the same responsibility.

  - Keep superficially similar code separate when it represents different concepts.

  - Consider Strategy or Template Method for varying algorithms, Abstract Factory for construction, and Special Case for meaningful default behavior.

  - Introduce a pattern only when it makes the current problem clearer.

- **Make failures understandable.**

  - Keep error handling from obscuring the normal flow.

  - Follow the language and project's error-handling conventions.

  - Include the failed operation and useful context in errors.

  - Handle failures where a meaningful response is possible; otherwise propagate them.

  - Preserve consistent state and release resources on failure.

  - Use empty values for valid absence, never to disguise a failed operation.

## Refactor production code and tests

---

**Review production code and tests for improvements.**

Simplify them using clean code principles, preserve behavior, and keep tests passing.

## Refactor at the assigned point

---

**Use this checklist only for a standalone refactoring request or a scheduled point. Start on passing tests.**

- Match each covered work item by its complete ID, including the Git username in `D<n>-<git-username>`. Preserve it in evidence and reports.
- For a planned refactor, read the scheduled scope and base from the `R<n>` step in `Çalışma sırası` and its linked plan, or the assigned brief. Use the selected coding, language and concern rules to evaluate each level. Include the whole range since that base when Green changes were committed earlier.

- Make one change at a time and run the tests after each.
- Walk the levels in order: variable, function, type, logic, logging. Each level checks all changes covered by this refactor point, its tests and their callers.
- At each level, also apply the family's additions for that level.
- Change no behavior. A checklist item that needs new behavior becomes a new journey.
- **Prompt:** A refactor brief, inline or from `docs/plans/sub-agent/` starts with the **refactoring skill**'s command and is the whole plan: open no plan file, `docs/decision.md` or external sources, refactor only its scope in `refactor(<scope>): ...` commits, report each criteria row with its evidence and tick no box.

## Variable

---

**A name tells its purpose; a value tells its meaning.**

- [ ] **Intent:** The name says why it exists and how it is used; no abbreviation, encoding or type prefix.
- [ ] **Truth:** The name does not mislead and two names differ in meaning, not by number or noise word.
- [ ] **Domain:** Business values use the problem's words; technical values use the solution's words.
- [ ] **Scope:** Name length follows scope: short in a small block, long and searchable across a type.
- [ ] **Constant:** Magic numbers and strings become named constants; a fixed set of values becomes an enum.
- [ ] **Explanation:** A complex expression is split into variables whose names explain each step.
- [ ] **Placement:** A variable is declared next to its first use.

## Function

---

**A function is small, does one thing and says what it does.**

- [ ] **Size:** The body fits in a few lines; the **change check** reports the limits.
- [ ] **One thing:** It does one thing, at one level of abstraction; callers sit above their helpers.
- [ ] **Name:** The name says what it does, including any side effect.
- [ ] **Arguments:** At most three; no flag or output argument; related arguments form an object.
- [ ] **Command or query:** It either changes state or answers a question, never both; no hidden side effect.
- [ ] **Errors:** Failure uses the language's error mechanism, not `false` or a code; error handling is its own function.
- [ ] **Conditions:** Conditions are positive, named and encapsulated; boundary arithmetic lives in one place.
- [ ] **Type switches:** A branch on type repeated in several places becomes polymorphism.
- [ ] **Order:** Calls that must run in order show it through their arguments and results.
- [ ] **Dead code:** Unused functions, branches and parameters are deleted.

## Type

---

**A type has one responsibility and hides how it does it.**

- [ ] **Responsibility:** For each type in scope, write its description in about 25 words without “if”, “and”, “or”, “but” and compare it with the research's description. A description that needs them shows a second responsibility.
- [ ] **Reason to change:** Each changed type serves one concern; two concerns mean two reasons to change.
- [ ] **Cohesion:** For each changed type, list which methods use which fields. Fields only a few methods use point to a type waiting to split out.
- [ ] **Order and access:** Constants, fields, public methods, then their private helpers; everything as private as it can be.
- [ ] **State:** Data is immutable unless it must change.
- [ ] **Dependencies:** Collaborators are injected and named by the need, not by a concrete type; change is added by extension.
- [ ] **Reuse:** Composition is preferred to inheritance; a base type knows nothing of its derivatives.
- [ ] **Envy and navigation:** A method uses its own type's data, not another object's; no chains through other objects.
- [ ] **Interface:** The public surface is small; a static or free function is used only where no polymorphism is wanted.

## Logic

---

**Each business rule is decided in one place, and every place that applies it agrees.**

- [ ] **One decision:** The business rule is decided in one place; no copy elsewhere.
- [ ] **Same way:** Similar cases are handled the same way and with the same words.
- [ ] **Boundaries:** Every place that applies the rule treats its boundaries the same way.
- [ ] **Location:** The rule sits where a reader looks for it.
- [ ] **Expected behavior:** Behavior another developer would reasonably expect is there.
- [ ] **Dependencies:** A module that relies on another's rule asks it; it does not assume it.
- [ ] **Precision:** Money, time, rounding, nulls and concurrency are handled on purpose.
- [ ] **Agreement:** Code, tests and the documented concern say the same thing; a difference is fixed in scope or reported.

## Logging

---

**A log says what happened, helps the next reader fix it and leaks nothing.**

- [ ] **Convention:** Logs follow the project's logging guidance: library, levels and format. Nothing is printed straight to standard output or error.
- [ ] **Events:** Failures, input validation failures, authentication and authorization failures and higher-risk actions are logged; a query method logs nothing.
- [ ] **Content:** The message names the operation and the failure, with enough data to reproduce it and the project's fields for when, where, who and what.
- [ ] **Caught errors:** A caught error is handled or passed on, never swallowed silently.
- [ ] **Excluded data:** No passwords, access tokens, session ids, keys, connection strings, bank or card data or sensitive personal data; mask or hash them when they are needed.
- [ ] **Injection:** Messages use constant templates with placeholders, not concatenation; values from users are encoded against CR, LF and delimiters.
- [ ] **Boundary:** The logging library is used through the project's own convention; a new library is learned with learning tests first.
- [ ] **Verification:** A log the plan names is checked by a test.

## Run the change check

---

**Run the change check after the checklist; run it with `--class` when the type is done.**

- **What it is:** The family table names it and says what it runs. When it is not installed, ask the user which checks take its place.
- **Range:** For an explicit refactor point use `--class --since <recorded base>` over the whole range, including committed Green changes. Check the tests of all covered items. Without a plan, the default check covers local changes since `HEAD`.
- **`--class`:** Checks whole changed types, including test types. Run it when the work item ends or when the task is to refactor a type.
- **`--since <commit>`:** Adds the changes committed after that commit. When red and green are already committed, refactor checks from the commit before red; the item's end checks from the branch base.
- **Warnings:** Read the warning log when present. Fix each warning or record why it stays. The family's findings table maps each finding to its level and rule.

## Return

---

**Refactor ends with green tests and a clean change check.**

- **Test broke:** Fix or revert the last change; go back to green.
- **New behavior needed:** Stop refactoring; open a new journey that starts with red.
- **Notable issue outside the journey:** Fix it only inside the approved refactor scope while preserving behavior. Report anything else as a candidate item.
- **Report:** Explain the principle and evidence for each finding. Cite selected project sources when available. Report what changed at each level, each changed type's description, the change check result and what was left, with the reason.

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
