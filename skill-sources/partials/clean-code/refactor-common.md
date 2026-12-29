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
