## Green

**Design check** — Choose the smallest change that satisfies the contract and preserves the architecture. Trace each affected decision from its owner to the callers that rely on it. Check where types establish guarantees and whether conversions or fallbacks lose them. When resource use changes, follow ownership, limits and cleanup through every exit. "Smallest change" never justifies dumping unrelated responsibilities onto an existing type, adding bypassing getters, or routing around chains; when a rule belongs to a separate concern, extract a cohesive collaborator within scope or surface the boundary defect and defer splitting to the scheduled refactor rather than widening the type's surface.

1. Implement the approved design and enforce each affected constraint at its planned owner. Follow Clean Code, the project's language and logging rules and the test boundary. In parallel work you may draft in isolation on the common base. Combine with the verified Red test before verification, preserving Red first. Send integration conflicts to the designated owner.
2. Run the item's tests, affected dependents' tests and the change check together from the pre-Red base. Include the planned evidence for allowed and prohibited use in this loop. Inspect warnings even on success. Fix or explain each warning.
3. Fix failures and repeat tests and check on the same revision until tests pass and the check has no errors. A tool that could not run leaves verification open. Only then commit Green.

Commit Green as `feat(<scope>): ...` or `fix(<scope>): ...`. Follow the project's commit conventions. If Red arrived as an uncommitted patch due to a hook rejection, preserve Red in the history or commit Red with Green per the project's convention.
