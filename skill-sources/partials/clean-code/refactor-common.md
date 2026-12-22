## Refactor on green

Use the relevant checklist for a review, a standalone refactor or a scheduled refactor. During planned development wait for the agreed trigger. For a review, report findings and evidence without editing.

These five steps guide one refactor. They require no extra roles or commits.

1. **Discover** — Confirm the scope, expected behavior and affected tests. Trace values from producers through conversions to consumers. Locate the rule's owner and its observable effects. Establish a passing baseline before edits. Report missing evidence or failures and resolve the baseline separately.
2. **Challenge** — Even when tests pass, question the design and its assumptions. Is this operation needed? Does a consumer reconstruct a decision the producer already made? Could another caller bypass the rule? Which plausible defect would leave the tests green?
3. **Evaluate** — Apply the checklist across the recorded range. Compare a simpler design with the current one. Identify the concrete benefit, the guarantees at risk and the evidence that protects them. Report behavior or contract changes separately for Red. Flag missing coverage of existing behavior for a planned boundary test.
4. **Refactor** — Edit only when the evidence supports a concrete improvement within scope. Make one cohesive, behavior-preserving change at a time. Run the affected tests after each change. Fix or undo any regression from that change before continuing.
5. **Verify** — Compare observable results and defect detection with the baseline. Cite the code paths, test cases and results behind each finding. Explain exclusions and remaining risks. Even when no edit is warranted, show which assumption you checked and why the current design holds.
