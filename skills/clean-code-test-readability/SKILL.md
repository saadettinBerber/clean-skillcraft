---
name: clean-code-test-readability
description: Review whether behavior is understandable from test organization, names, scenarios, assertions, and available results without the original specification. Use for a focused test-readability review.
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

## Make behavior readable through tests

---

**A reader should understand the behavior from the tests without returning to the original specification.**

- **Check that the behavior can be found.**

  - Folder, file, and test-group names should identify the behavior they cover.

  - Keep normal, boundary, failure, and regression scenarios discoverable with their behavior. Separate suites when execution needs differ.

  - Respect the project's existing organization; do not impose a fixed folder structure.

- **Check that names explain the scenario.**

  - Read group and test names together: the condition, action, and expected outcome should be clear, including in the test report.

  - Avoid repeating context already supplied by surrounding names.

  - Check that the assertions actually verify the outcome promised by the test name.

- **Check that each test explains one behavior.**

  - Make the initial state, action, and result checks easy to distinguish: Given–When–Then, also called Build–Operate–Check.

  - Separate these parts with blank lines and clear names; literal `given`, `when`, and `then` prefixes are optional.

  - Allow several assertions that explain the same behavior. One operation may need several scenarios.

  - Report unrelated scenarios mixed into a single test.

- **Check that decisive information is visible.**

  - Inputs, thresholds, units, and expected values that determine the outcome should be understandable from the scenario.

  - Helpers may hide incidental setup, but must not hide information needed to understand the behavior. Prefer clarity over removing duplication.

  - Understanding the expected result should not require reconstructing the production algorithm.

- **Make verification status clear.**

  - When current results are available, distinguish passed, failed, skipped, and unrun tests. Keep skip reasons visible.

  - Never report skipped or unrun checks as passed.

  - If current results are unavailable, do not claim the behavior has been verified.

  - Check that assertion failures identify the relevant input, expected result, and actual result.

  - Do not treat passing tests as proof that every behavior is covered.

## Report concrete findings

---

**Explain what the reader cannot understand and how to clarify it.**

- For each finding, identify the file and test, the unclear or misleading point, why it matters, and a concrete improvement.

- If the original input was not reviewed, do not claim that every requirement is covered.

- Report ambiguous behavior as an open question; do not invent the expected behavior.

## Keep the review independent

---

**Inspect readability and report findings without changing files.**

- This review is separate from `clean-code-tests` and the development workflow. Invoking those skills does not invoke this review.
