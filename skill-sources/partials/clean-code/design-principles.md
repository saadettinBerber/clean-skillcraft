## Keep the design simple

- **Avoid duplicated knowledge (DRY)** — Give each decision one owner. Share logic when the same rule must change everywhere. Similar code for independent rules can evolve separately.
- **Keep it simple (KISS)** — Choose the simplest design that preserves the required behavior. Check whether removing a layer makes the path easier to follow without weakening a guarantee.
- **Build for current needs (YAGNI)** — Identify the current requirement for each option, abstraction or extension point. Defer those justified only by imagined future use.
- **Separation of concerns and cohesion** — Keep operations that protect the same rule together. Isolate work that changes for a different reason.
- **Encapsulation and information hiding** — Protect state through the operations that own it. Check whether changing a private representation would force callers to change.
- **Law of Demeter** — Ask a direct collaborator for the decision it owns. Watch for callers that navigate its internal object graph to reconstruct that decision.
