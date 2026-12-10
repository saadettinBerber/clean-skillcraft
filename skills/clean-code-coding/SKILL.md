---
name: clean-code-coding
description: Implement requested behavior with clean code principles, clear names, focused functions, understandable arguments, and explicit effects and failures.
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
