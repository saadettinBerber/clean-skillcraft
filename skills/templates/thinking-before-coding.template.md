---
name: thinking-before-coding
description: Research a proposed change, explain tradeoffs and propose a verifiable design before implementation.
---

# Design a change before coding

When invoked on its own, end with a design proposal. When planning, carry that proposal into the plan. Leave production code and tests unchanged.

{{core}}

## Decide what needs to change

- State the intended behavior, invariants, constraints, edge cases and assumptions. Ask about ambiguity that affects the choice. Continue work that is independent of an open question.
- Identify the owners of the behavior and the data crossing their boundaries. Prefer existing structures and evaluate cohesion, coupling, encapsulation and testability.
- For each affected invariant, explain where invalid use becomes impossible or gets rejected. Consider module boundaries, types and access before adding runtime checks. For shared state, identify which operation must be atomic.
- Specify how to verify the guarantee and which bypasses remain. Distinguish a mechanism that prevents a violation from a test or static check that detects a regression.
- Keep business rules separate from infrastructure. Introduce a pattern only when it solves an identified design problem.
- Compare viable approaches against the same criteria. Explain the chosen change, affected components, complexity and tradeoffs.
- State the acceptance criteria, how to verify them and which questions remain open.
