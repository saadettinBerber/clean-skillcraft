## Identify your assignment

Use the complete work ID, including the Git username, for example `D1-ayse`. Stay in the assigned branch or worktree and respect file ownership.

| Assignment | Work and stopping point |
|---|---|
| Red only | Prove the expected failure on the unchanged base, hand off the test and evidence, then stop. |
| Green only | Use the verified Red handoff. Report the verified change and any pending refactor, then stop. |
| Assigned journey or slice | Complete only its assigned steps. Report evidence for every criterion to the orchestrator. Leave checkboxes, shared plans, readings and integration to that owner. |
| Independent item | Follow the approved order and selected standard through the item's scheduled refactors and closure. |

- A scoped brief is self-contained. Use the supplied rules and checks. Within the permitted read scope, follow the behavior through project code, tests, callers and dependencies. Honor explicit limits and edit only assigned files or symbols. Do not open plans, decision files or external sources.
- In Red or Green, report missing inputs or evidence that contradicts the plan or brief to the lead. Explain the impact and pause only the affected path. Obtain approval before changing scope.
- For independent work use the approved inline or file plan, including the item's standard and any journey overrides. Match the full ID in `Yapılacak işler` and `Çalışma sırası`. Without an ID take the first ready item assigned to you. Clarify ambiguous ownership or missing acceptance criteria before coding.
- With `Az` or another format without an item file, use the acceptance sentence to work in slices. If the plan needs a change, return the affected scope to the planner for approval and refresh its briefs before proceeding.
- In sequential work keep Red and Green together and reuse the agent as planned. At the agreed context threshold hand off the base, branch, last verified commit, evidence, open warnings, pending refactors and next action. Use an agreed observable handoff if context usage is unavailable.

## Red

Trace the behavior from the caller. Check the planned example against the contract and existing code. Identify what the caller should observe and which invariants must hold even on failure.

**Counterexample** — What plausible wrong implementation could pass the planned test? If you find a gap, choose the smallest reachable example that exposes it and assert the distinguishing outcome.

Use FIRST and run the test on the recorded pre-change base. For a new constraint, demonstrate the path that currently permits the prohibited action. A negative compilation test should fail while the prohibited use still compiles. Confirm the planned failure and correct unrelated failures before proceeding.

Where a type already excludes the invalid case, use the existing evidence and target any remaining reachable behavior. An immediate pass is valid only for a planned boundary test. In that case verify the tests and change check before the test-only commit, skip implementation and retain refactor coverage. For any other unexpected pass, investigate the result and revisit the plan before Green.

## Green

**Design check** — Choose the smallest change that satisfies the contract and preserves the architecture. Trace each affected decision from its owner to the callers that rely on it. Check where types establish guarantees and whether conversions or fallbacks lose them. When resource use changes, follow ownership, limits and cleanup through every exit.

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
