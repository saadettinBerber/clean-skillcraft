## Keep the design simple

Apply Kent Beck's four Simple Design rules in priority order (Clean Code, Ch. 12, pp. 171–176):

1. **Runs all the tests** (p. 172) — Produce a verified system that behaves as intended; design toward small, decoupled, testable units.
2. **Contains no duplication** (p. 173) — Give each rule one owner (DRY). Share logic when the same decision must change everywhere; similar code for independent rules may evolve separately.
3. **Expresses the intent of the programmer** (pp. 175–176) — Use clear names, small focused units, standard vocabulary, and readable tests so the next reader sees *why* without guessing.
4. **Minimizes the number of classes and methods** (p. 176) — Keep the design small (KISS), but never sacrifice tests, duplication removal, or clarity just to lower counts.

- **Build for current needs (YAGNI)** — Identify the current requirement for each option, abstraction or extension point. Defer those justified only by imagined future use. Durable invariants, closed types and boundary or parity constraints at reference count 1 are current correctness needs, not speculative abstractions.
- **Separation of concerns and cohesion** — Keep operations that protect the same rule together. Isolate work that changes for a different reason.
- **Encapsulation and information hiding** — Protect state through the operations that own it. Check whether changing a private representation would force callers to change.
- **Law of Demeter (Clean Code, Ch. 6, pp. 97–101)** — Distinguish behavior-bearing objects from pure data structures or DTOs (such as records). On behavior-bearing objects, ask a direct collaborator for the decision it owns instead of navigating its internal object graph. Before moving logic onto an owner to remove a chain, run an SRP and cohesion check: move it only when it shares that owner's single reason to change and keeps the interface narrow; otherwise extract a cohesive collaborator or keep cross-concern logic behind an explicit read-only projection boundary instead of dumping unrelated methods onto one owner. Leave pure DTO navigation untouched.
