### Diagnose production code smells

Use these signals to investigate checklist findings. Trace an affected caller or change to establish the cost. Recommend the smallest repair that preserves the contract. Leave untouched code alone when the signal has no concrete consequence — this never excuses inherited flagged control flow or structural lies in touched or split code.

| Smell | Signal and risk | Possible repair |
|---|---|---|
| Long Method | Pricing, persistence and notification share one routine. Their order and failure paths are hard to see. | Extract named steps. Keep their order, transaction scope and failure handling visible. |
| Large Class | Separate groups of methods use disjoint fields. Readers must track unrelated state. | Extract a cohesive group with its state and delegate through the existing interface. |
| Feature Envy | A caller reads several account fields to decide eligibility. Changes to account rules can bypass that caller. | Move the decision to the owner of the rule and ask for the result. |
| Data Clumps | Start and end dates travel together across several signatures. Callers can swap them. | Pass a named date range internally. Preserve the accepted endpoints and public signatures. |
| Primitive Obsession | Amounts in different units share a numeric type. Adding them can silently mix units. | Carry the unit in a domain value and preserve conversions at the boundary. |
| Shotgun Surgery | One change to a discount rule requires edits in several modules. Missing a site yields conflicting totals. | Bring the shared decision under one owner and route each entry point through it. |
| Divergent Change | Tax policy and file format changes both edit one class. Each change risks the other concern. | Separate calculation from serialization behind the existing entry point. |
| Message Chains | A caller walks through order, customer and address to get a region. Changing that structure breaks the caller. | Ask for the needed region at a stable boundary. Preserve how missing data is handled. |
| Speculative Generality | An unused extension hook forces every caller to configure a single implementation. | Inline the concrete path after checking registration, configuration and public extension contracts. |
| Temporary Field | A field is meaningful only during one calculation. A later call can observe stale state. | Move it into a local variable or a per-call calculation object. |
| Mutable Control-Flow Flag | A local boolean flag is mutated inside `try`/`catch` and branched on in `finally`, or a selector flag chooses distinct behaviors (`F3`/`G15`). Flow and failure paths become hidden. | Replace with outcome-bearing helpers, early returns, explicit branches, or distinct named operations. |
| Hidden Temporal Coupling | Methods must be called in an undocumented sequence, so reordering them silently corrupts state (`G31`, pp. 302–303). | Express the order physically by passing each step's result into the next operation or enforcing state transitions. |
| Commented-Out Code | Disabled statements remain in comments (`C5`, pp. 68–69, 287). Readers waste time guessing whether the code is still needed. | Delete it; rely on version control for history and keep only active runnable documentation examples. |
| Dead Code | A branch appears unreachable and obscures supported cases. | Check callers, configuration, dynamic dispatch and public use before removing a proven unused path. |
| Duplicated Code | Import and edit repeat the same validation. Fixes can leave the two paths inconsistent. | Confirm both enforce the same rule, then extract that rule and retain each path's error reporting. |
