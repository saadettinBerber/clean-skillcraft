## Red

Trace the behavior from the caller. Check the planned example against the contract and existing code. Identify what the caller should observe and which invariants must hold even on failure.

**Counterexample** — What plausible wrong implementation could pass the planned test? If you find a gap, choose the smallest reachable example that exposes it and assert the distinguishing outcome.

Use FIRST and run the test on the recorded pre-change base. For a new constraint, demonstrate the path that currently permits the prohibited action. A negative compilation test should fail while the prohibited use still compiles. Confirm the planned failure, and report or correct unrelated failures within your write scope before committing or handing off Red.

Where a type already excludes the invalid case, use the existing evidence and target any remaining reachable behavior. An immediate pass is valid only for a planned boundary test. In that case verify the tests and change check before the test-only commit, skip implementation and retain refactor coverage. For any other unexpected pass, investigate the result and revisit the plan before Green.

Commit Red (or a planned test-only boundary test) as `test(<scope>): <behavior>`. Follow the project's commit conventions. If a hook rejects a failing Red commit, retain the base, test patch and failure output for handoff or a combined commit with Green.
