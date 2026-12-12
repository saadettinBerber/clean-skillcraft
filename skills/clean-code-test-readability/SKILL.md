---
name: clean-code-test-readability
description: Review whether behavior is understandable from test organization, names, scenarios, assertions, and available results without the original specification. Use for a focused test-readability review.
---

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

## Make behavior readable through tests

---

**Read the tests independently without editing files.** Infer the behavior from names, setup, assertions and available results. During a blind reading, keep the plan, acceptance criteria and earlier findings out of scope. State the inferred behavior before reporting gaps.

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
