### Choose evidence for a design risk

**Start with a defect a caller could observe or a dependency the architecture forbids.** Select the checks that expose that risk. Reuse existing guarantees.

Keep fixtures faithful to the production path. If the real store can leave a partial write, a fake that always rolls it back hides missing recovery in the caller.

- **Substitution (LSP)** — For example, if every store promises that a missing key returns absence, run that case against the real adapter and its fake. An implementation that throws for the same valid key breaks the contract.

- **Dependency direction (DIP)** — Use the project's module or architecture checks to verify that business policy can depend on its contract and that a direct dependency on a forbidden adapter fails for the intended reason. Include public signatures when a vendor type could cross the boundary.

- **Third-party behavior** — Isolate an uncertain library default in a learning test. Then exercise the adapter against the real dependency to verify the result promised to callers, including how it translates a failure.

- **Missing data and failures** — Distinguish omitted fields, explicit `null`, empty values and valid input when the contract treats them differently. Trigger a domain rejection and an infrastructure failure separately. Check the error visible to the caller, cleanup and any state that must remain unchanged.

- **Concurrency** — Coordinate competing operations at the shared boundary with a barrier or observable event. Bound the wait and check each outcome and the final state. For a single remaining seat, verify one reservation succeeds, the other is refused and only one booking exists, regardless of which caller wins.

- **Partial failure and integrity** — Inject failure after a real effect. Check the saved state after rollback or compensation and retry where supported. For a failed file replacement, reopen the file and compare its contents with the original nonempty data. Checking only that the file exists would miss truncation. Check that recovery leaves no abandoned temporary file.

- **Resource lifetime** — Repeat the operation with a controlled limit. Observe peak use and what remains after completion, cancellation and failure. For a borrowed stream, verify the caller can still use it. For an owned stream, verify disposal exactly once.
