### Assess control flow and complexity

Use the project's configured tools and thresholds where available. Without a configured limit, describe the difficult path and its impact. Do not invent a cutoff.

- **Cyclomatic complexity** reflects independent control-flow paths. Trace branches, loops and compound conditions. Check which alternatives the tests distinguish. Consolidate repeated decisions without changing short-circuit evaluation or side effects.
- **Cognitive complexity** estimates how hard the flow is to follow. Look for deep nesting, abrupt changes of direction and conditions that mix business rules with low-level details. Name a predicate or use a guard clause when it makes the main path easier to follow.
- **Anti-Goodhart & Threshold-Compression Trap** (Clean Code Ch. 10, pp. 136–141): passing a numeric line, statement, or length ceiling never clears flag/selector arguments, CQS violations, or mutable control-flow flags. Inspect any class sitting near a configured cap (roughly 85–100% of the limit) for boolean-flag compression or disjoint field clusters, and ask whether it represents one cohesive actor or hides a collaborator waiting to be extracted.

For example, flattening nested checks into early returns can reduce nesting while leaving the same decisions in place. Recheck error precedence, cleanup and observable effects. If reporting a metric change, compare the same tool, settings and scope, including extracted helpers. Explain what became easier to understand.
