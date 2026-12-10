---
name: rust-developer
description: Develop a planned Rust work item in small red-green-refactor journeys with clean code tests, coding and the rust-refactoring checklist, then finish with rust-check --class and rust-final. Use when the user invokes rust-developer.
---

# Develop Rust in small journeys

Work from the item's plan, one journey at a time. Each journey turns one behavior green and leaves the code clean.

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
| Second book | Effective Rust: [effective-rust.com](https://effective-rust.com/), one page per item, in English |
| Types | Structs, enums and traits, with their `impl` blocks |
| Test | A `#[test]` function whose snake_case English name states the behavior; unit tests sit in the module's `#[cfg(test)] mod tests`, tests through the public API under `tests/` |
| Source reference | `src/file.rs:42` |
| Build | Cargo |

- **Change check (`rust-check`):** A local command that checks only the Rust code changed since `HEAD`, or since a given commit with `--since`, so old debt stays out of the way. It runs rustfmt and Clippy with Clean Code thresholds (function length, argument count, flag arguments, panics, printing, ignored results, wildcard imports). `--class` widens it to the whole changed files.
- **Final check (`rust-final`):** Runs once when the work ends, over everything changed since the branch's merge base, committed or not. It runs the whole test suite, then cargo-mutants, which finds code the tests do not really check. Surviving mutants are warnings, so it exits 1 only when it fails; a change to tests alone mutates nothing. It needs Cargo and cargo-mutants and leaves `Cargo.toml` untouched. When the branch did not start from the default branch, run `rust-final <base>`.
- **Missing command:** When a command is not installed, explain what it does and ask the user which checks take its place.
- **Second book:** Cite Effective Rust as `Effective Rust, Item N` with its page link. It is licensed CC BY-NC-ND 4.0: link and cite it; do not translate or copy its text.
- **Law of Demeter:** The `law-of-demeter` CLI reads only Java; check envy and navigation by hand.

## Start from the plan

---

**Read the plan before writing code: the journey prompt you are given and nothing else, or without one `docs/decision.md`, `docs/plans/research.md` and the item's `docs/plans/D<n>.md`.**

- **Prompt:** A journey or slice prompt from `docs/plans/sub-agent/` starts with this skill's command and holds the whole journey or slice, the item's test boundary, the touched types and the standard's extra rules. It is the whole plan: open no file in `docs/plans/`, `docs/decision.md` or the concerns bank, and in the code read only the files it lists and the types they use directly. Do that journey or slice only, then report.
- **Standard:** Without a prompt, read the item's `Standart` cell and its rows in `Standartlar`: the journey format, where refactor and the check run, and the extra rules.
- **Item:** The one the prompt or the user names; else the first open item whose prerequisites are on the target branch.
- **Place:** Work in the item's branch or worktree and only in the files the order table gives it.
- **No plan:** When the item's format has `Plan` `yok`, work from its acceptance sentence in slices, each red → green, with refactor and the check where the standard says. Otherwise ask whether to run the **planner** first.
- **Wrong plan:** Say what changed: a new journey, a changed test or a new open question. Without a prompt, update the plan file and its prompts first; with a prompt, stop and report it, because the planner owns the plan.

## Commit each step

---

**Each step ends with its own commit, so the history shows red, green and refactor.**

| Step | Commit |
|---|---|
| Red | `test(<scope>): <behavior>`, with the failing test |
| Green | `feat(<scope>): ...` or `fix(<scope>): ...` |
| Refactor | `refactor(<scope>): ...`; no change, no commit |

- A test that passes at once gets only its `test` commit; no green commit follows.
- Write descriptions by the project's commit rules. Without a prompt, include the ticked criteria boxes in the step's commit.
- When a hook rejects the failing test, say so and commit red together with green as `feat` or `fix`.
- Invoking this skill allows these commits. Push nothing unless the user asks.

## Red

---

**Write the planned test and watch it fail for the planned reason.**

- Use the planned test, its name in the family's form, its setup and its expected result.
- Run it. A different failure means the test or the plan is wrong; fix that before green.
- A test that passes at once stays only when the plan says it locks a boundary. Otherwise the behavior already exists: say so and check the plan.

## Green

---

**Make the test pass with the smallest change.**

- Follow the plan's green step, its second-book items and its log line. Add nothing a later journey needs.
- Run the item's tests and the tests of the dependents the research named.
- When the standard's `Denetim` is `green'de`, run the **change check** with `--since <red commit>~1` before the green commit; fix or justify each warning.

## Refactor

---

**Refactor where the standard says, applying the whole refactoring checklist below, starting with the items the plan lists.**

- **Place:** With `her yolculukta`, at each journey's end. With `iş sonunda` or `grup sonunda`, a journey ends at green and the refactor follows the plan's `Refactor` section; a refactor prompt goes to the **refactoring skill**.

- Check each row of the journey's criteria table against its evidence. Without a prompt, tick its box in the plan file when it holds; with a prompt, tick nothing and report the row with its evidence, and the main agent ticks the box after verifying it.
- A broken test returns to green. New behavior opens a new journey that starts with red.
- Check everything the refactor covers with the **change check** and `--since <first red commit>~1`, so the committed green code is checked too; a group refactor uses `--class --since <group base>`.
- With `her yolculukta`, run the reading without the plan on this journey; when you work from a prompt, the main agent runs it.
- Move on only with green tests, and with a clean check when this journey refactored.

## Finish the item

---

**The item is done when every line of its plan's finish list holds.**

- Run the **change check** with `--class --since <branch base>`, the commit the branch started from, then the **final check** once for the branch.
  - The family table says what the final check runs and what it needs; when it cannot run, say so.
  - A surviving mutant points to a missing or weak test: add the test as a new journey, or say why the mutant does not matter.
  - With `grup sonunda`, both checks run in the group refactor.
- Check every type the item changed: its 25-word description still holds and it serves one concern node.
- With `iş sonunda`, run the reading without the plan on the item; with `grup sonunda` or `bütün iş bitince`, after the group's refactor or the last item.
- Update the concern node and run `kb <bank> render`.
- Delete the item's rows from `docs/decision.md`, its plan file and its prompts after the refactor and the reading that cover it. When no item is left, delete `docs/plans/research.md` too.
- Report each journey's tests, commits and criteria evidence, the check results and what was left.
- With a journey prompt, stop after the journey's report; this finish list belongs to the main agent.
- Under the **orchestrator**, run only the readings after each journey; leave the other readings, `decision.md`, deleting the plan file and the concerns bank to it, and report the concern-node change.

## Read without the plan

---

**An agent that has not seen the plan reads the behavior from the tests and code, at the time the user chose.**

| `Belgesiz okuma` in the item's standard | When and what |
|---|---|
| `her yolculukta` | After each journey's refactor, that journey's tests and code |
| `iş sonunda` | After the item's refactor, the item's tests and code |
| `grup sonunda` | After the group's refactor, every group item's tests and code together |
| `bütün iş bitince` | Once after the last item, every item's tests and code together |

- **Choice:** The user picks it in the `Belgesiz okuma` column of the item's standard in `decision.md`. When it is empty, ask the user and write it there.
- **After refactor:** A reading never runs before the refactor of the code it reads. When the item's standard refactors later than the chosen time, ask the user which choice to change.
- **Reader:** An agent that has seen neither `docs/decision.md` nor anything in `docs/plans/` reviews the tests and the code they reach with `clean-code-test-readability` and writes the behavior it reads. Brief it as the `Belgesiz okuma` row says.
- **Compare:** Check that against the rows it covers. A behavior it missed or misread gets a clearer test or code name, or a missing test as a new journey; a reason no name can carry goes to the concern node.
- **Delete:** An item's rows, plan file and prompts go only after the refactor and the reading that cover it. With `grup sonunda` they wait for the group's reading and with `bütün iş bitince` for the last item; so do those lines of each item's finish list.

## Brief an agent

---

**A brief carries the whole task; the agent never reads a skill or a plan file to learn it.**

- **Standard:** Follow the `Ajan istemleri` table under `decision.md`'s `Standartlar`. Before `decision.md` exists, or when it has no row for the agent, use the default below.
- **Carries:** The task or question, its scope, the checklist it applies copied into the brief, and the report form.
- **Reads:** Only what the work itself reads: the files in its scope. The plan goes only to an agent whose work is the plan.
- **Skills:** An agent that can run the skill starts with its slash command; otherwise the brief carries the sections it applies, never the skill's path.

| Ajan | İstem ne taşır | Ajan neyi okur | Rapor |
|---|---|---|---|
| Geliştirici | Yolculuğun tamamı, test sınırı, dokunulan türler, ek kurallar; plansız işte dilimin kabul cümlesi, bilinenler, kapsam dışı | İstemdeki dosyalar ve onların doğrudan kullandığı türler | Her ölçüt satırı ya da kabul kanıtıyla, commit'ler, kalanlar |
| Refactor | İlk satır refactoring skill'i; kapsam, ölçütler, ek kurallar | Kapsamdaki kod ve testleri | Her ölçüt satırı kanıtıyla, commit'ler, kalan uyarılar |
| Araştırma | Soru, alan, aranacaklar | O alanın dosyaları ya da kaynağı | Gözlem ve çıkarım ayrı, dosya ve satırıyla |
| Plan inceleme | Mercek ve kontrol listesi bölümleri | Plan dosyaları ve planın andığı kod | Yer, düzey, bulgu, kural, öneri |
| Belgesiz okuma | Görev ve test okunurluğu kontrol listesi | Testler ve ulaştıkları kod; `docs/decision.md` ve `docs/plans/` yok | Okuduğu davranış |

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

- For new behavior or fixes, confirm the test fails for the intended reason before implementation. Existing correct behavior may pass immediately.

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

## Refactor on green

---

**Start only when every test passes; keep them passing after each change.**

- Make one change at a time and run the tests after each.
- Walk the levels in order: variable, function, type, logic, logging. Each level checks the code the journey touched, its tests and their callers.
- At each level, also apply the family's additions for that level.
- Change no behavior. A checklist item that needs new behavior becomes a new journey.
- **Prompt:** A refactor prompt from `docs/plans/sub-agent/` starts with the **refactoring skill**'s command and is the whole plan: open no plan file, `docs/decision.md` or the concerns bank, refactor only its scope in `refactor(<scope>): ...` commits, report each criteria row with its evidence and tick no box.

## Variable

---

**A name tells its purpose; a value tells its meaning.**

- [ ] **Intent:** The name says why it exists and how it is used; no abbreviation, encoding or type prefix. [s.18](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-18.js), [N1, s.309](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-309.js), [N6, s.312](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-312.js)
- [ ] **Truth:** The name does not mislead and two names differ in meaning, not by number or noise word. [s.19](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-19.js), [s.20](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-20.js)
- [ ] **Domain:** Business values use the problem's words; technical values use the solution's words. [s.27](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-27.js), [N2, s.311](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-311.js)
- [ ] **Scope:** Name length follows scope: short in a small block, long and searchable across a type. [s.22](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-22.js), [N5, s.312](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-312.js)
- [ ] **Constant:** Magic numbers and strings become named constants; a fixed set of values becomes an enum. [G25, s.300](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-300.js)
- [ ] **Explanation:** A complex expression is split into variables whose names explain each step. [G19, s.296](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-296.js)
- [ ] **Placement:** A variable is declared next to its first use. [G10, s.292](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-292.js)

## Function

---

**A function is small, does one thing and says what it does.**

- [ ] **Size:** The body fits in a few lines; the **change check** reports the limits. [s.34](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-34.js)
- [ ] **One thing:** It does one thing, at one level of abstraction; callers sit above their helpers. [s.35](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-35.js), [s.36](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-36.js), [s.37](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-37.js), [G30, s.302](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-302.js), [G34, s.304](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-304.js)
- [ ] **Name:** The name says what it does, including any side effect. [s.39](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-39.js), [G20, s.297](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-297.js), [N7, s.313](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-313.js)
- [ ] **Arguments:** At most three; no flag or output argument; related arguments form an object. [s.40](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-40.js), [s.43](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-43.js), [F1–F3, s.288](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-288.js), [G15, s.294](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-294.js)
- [ ] **Command or query:** It either changes state or answers a question, never both; no hidden side effect. [s.44](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-44.js), [s.45](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-45.js)
- [ ] **Errors:** Failure uses the language's error mechanism, not `false` or a code; error handling is its own function. [s.46](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-46.js), [s.47](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-47.js)
- [ ] **Conditions:** Conditions are positive, named and encapsulated; boundary arithmetic lives in one place. [G28, s.301](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-301.js), [G29, s.302](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-302.js), [G33, s.304](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-304.js)
- [ ] **Type switches:** A branch on type repeated in several places becomes polymorphism. [s.37](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-37.js), [G23, s.299](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-299.js)
- [ ] **Order:** Calls that must run in order show it through their arguments and results. [G31, s.302](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-302.js)
- [ ] **Dead code:** Unused functions, branches and parameters are deleted. [F4, s.288](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-288.js), [G9, s.292](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-292.js)

## Type

---

**A type has one responsibility and hides how it does it.**

- [ ] **Responsibility:** For each type the journey changed, write its description in about 25 words without “if”, “and”, “or”, “but” and compare it with the research's description. A description that needs them shows a second responsibility. [s.136](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-136.js), [Tek sorumluluk, s.138](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-138.js)
- [ ] **Reason to change:** Each changed type serves one concern node; two nodes mean two reasons to change. [Tek sorumluluk, s.138](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-138.js)
- [ ] **Cohesion:** For each changed type, list which methods use which fields. Fields only a few methods use point to a type waiting to split out. [s.140](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-140.js), [s.141](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-141.js)
- [ ] **Order and access:** Constants, fields, public methods, then their private helpers; everything as private as it can be. [s.136](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-136.js)
- [ ] **State:** Data is immutable unless it must change.
- [ ] **Dependencies:** Collaborators are injected and named by the need, not by a concrete type; change is added by extension. [s.147](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-147.js), [s.149](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-149.js)
- [ ] **Reuse:** Composition is preferred to inheritance; a base type knows nothing of its derivatives. [G7, s.291](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-291.js)
- [ ] **Envy and navigation:** A method uses its own type's data, not another object's; no chains through other objects. [G14, s.293](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-293.js), [G36, s.306](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-306.js)
- [ ] **Interface:** The public surface is small; a static or free function is used only where no polymorphism is wanted. [G8, s.291](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-291.js), [G18, s.296](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-296.js)

## Logic

---

**Each business rule is decided in one place, and every place that applies it agrees.**

- [ ] **One decision:** The business rule is decided in one place; no copy elsewhere. [s.48](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-48.js), [G5, s.289](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-289.js)
- [ ] **Same way:** Similar cases are handled the same way and with the same words. [s.26](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-26.js), [G11, s.292](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-292.js)
- [ ] **Boundaries:** Every place that applies the rule treats its boundaries the same way. [G3, s.289](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-289.js), [G33, s.304](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-304.js)
- [ ] **Location:** The rule sits where a reader looks for it. [G17, s.295](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-295.js)
- [ ] **Expected behavior:** Behavior another developer would reasonably expect is there. [G2, s.288](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-288.js)
- [ ] **Dependencies:** A module that relies on another's rule asks it; it does not assume it. [G22, s.298](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-298.js)
- [ ] **Precision:** Money, time, rounding, nulls and concurrency are handled on purpose. [G26, s.301](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-301.js)
- [ ] **Agreement:** Code, tests and the concern node say the same thing; a difference is fixed in scope or reported.

## Logging

---

**A log says what happened, helps the next reader fix it and leaks nothing.**

- [ ] **Convention:** Logs follow the project's logging node: library, levels and format. Nothing is printed straight to standard output or error. [s.160](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-160.js)
- [ ] **Events:** Failures, input validation failures, authentication and authorization failures and higher-risk actions are logged; a query method logs nothing. [OWASP: Which events to log](https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html#which-events-to-log), [s.45](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-45.js)
- [ ] **Content:** The message names the operation and the failure, with enough data to reproduce it and the project's fields for when, where, who and what. [s.107](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-107.js), [OWASP: Event attributes](https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html#event-attributes)
- [ ] **Caught errors:** A caught error is handled or passed on, never swallowed silently.
- [ ] **Excluded data:** No passwords, access tokens, session ids, keys, connection strings, bank or card data or sensitive personal data; mask or hash them when they are needed. [OWASP: Data to exclude](https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html#data-to-exclude)
- [ ] **Injection:** Messages use constant templates with placeholders, not concatenation; values from users are encoded against CR, LF and delimiters. [OWASP: Log injection](https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html#log-injection)
- [ ] **Boundary:** The logging library is used through the project's own convention; a new library is learned with learning tests first. [s.116](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-116.js), [s.118](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-118.js)
- [ ] **Verification:** A log the plan names is checked by a test. [OWASP: Verification](https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html#verification)

## Run the change check

---

**Run the change check after the checklist; run it with `--class` when the type is done.**

- **What it is:** The family table names it and says what it runs. When it is not installed, ask the user which checks take its place.
- **Default:** Checks the functions changed since `HEAD`. Run it at the end of every refactor.
- **`--class`:** Checks whole changed types, including test types. Run it when the work item ends or when the task is to refactor a type.
- **`--since <commit>`:** Adds the changes committed after that commit. When red and green are already committed, refactor checks from the commit before red; the item's end checks from the branch base.
- **Warnings:** Fix each one, or write why it stays. The family's findings table maps each finding to its level and rule.

## Return

---

**Refactor ends with green tests and a clean change check.**

- **Test broke:** Fix or revert the last change; go back to green.
- **New behavior needed:** Stop refactoring; open a new journey that starts with red.
- **Notable issue outside the journey:** Fix it when it stays in the item's files and keeps behavior. Otherwise report it as a candidate work item.
- **Report:** What changed at each level, each changed type's description, the change check result and what was left, with the reason.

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
