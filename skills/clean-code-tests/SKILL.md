---
name: clean-code-tests
description: Write or review behavior tests at unit and integration boundaries, learn dependency behavior, verify contracts, and assess test reliability and effectiveness.
---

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
