---
name: thinking-before-coding
description: Research a proposed change, explain tradeoffs and propose a verifiable design before implementation.
---

# Design a change before coding

When invoked on its own, end with a design proposal. When planning, carry that proposal into the plan. Leave production code and tests unchanged.

{{core}}

## Decide what needs to change

- State the intended behavior, invariants, constraints, edge cases and assumptions. Ask about ambiguity that affects the choice. Continue work that is independent of an open question.
- Prefer existing structures. Evaluate cohesion, coupling, encapsulation and testability. Introduce a pattern only when it solves an identified design problem.

## Check the design against a concrete change

Use the traced path to answer the questions that affect the proposal.

- **Ownership** — Who owns each business rule? Which data crosses that boundary and which details stay private?
- **Dependencies** — Which modules depend on which contracts? Where should external services, library types or infrastructure details be isolated from business rules?
- **Validity** — Where does each invalid state or call become impossible or get rejected? Consider module boundaries, types and access before adding runtime checks.
- **Atomicity** — Which operations must succeed together? Could concurrent callers violate the rule between a check and a write?
- **Failures** — Which layer can recover or translate the error? What should callers observe and what state must remain intact?
- **Evidence** — What enforces each guarantee, which paths could bypass it and what test or static check would detect a regression?

{{include:skill-sources/partials/clean-code/architectural-constraints.md}}

## Propose the change

- Compare viable approaches against the same criteria. Explain the chosen change, affected components, complexity and tradeoffs.
- State the acceptance criteria, how to verify them and which questions remain open.
