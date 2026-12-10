---
name: thinking-before-coding
description: Think through a change before coding by researching the codebase, surfacing assumptions and tradeoffs, and proposing a design guided by clean code principles and design patterns.
---

# Think before coding with clean code

Keep the work at research and system design level. This skill ends with a reasoned design proposal.

## Research the codebase

- Clarify the question, constraints, and unknowns. Read relevant project instructions.
- Find the entry points and responsible modules. Use architecture notes to orient yourself, then verify the code.
- Search filenames, symbols, and domain terms. Read matches in context and let findings guide the next search.
- Trace callers, data flow, dependencies, and configuration to establish which implementation runs.
- Compare implementation, tests, and documentation. Consider alternate paths and failure cases.
- Challenge assumptions with counterevidence. Trace a concrete case and use the smallest safe check that distinguishes explanations.
- When a search misses, reconsider terms, scope, ignored files, and dynamic references before claiming absence.
- Stop when evidence answers the question. Report the conclusion, supporting locations, checks performed, and remaining uncertainty concisely.

## 1. Think Before Coding

**Don't assume. Don't hide confusion. Surface tradeoffs.**

**Before implementing:**

- State your assumptions explicitly. If uncertain, ask.
- If multiple interpretations exist, present them - don't pick silently.
- If a simpler approach exists, say so. Push back when warranted.
- If something is unclear, stop. Name what's confusing. Ask.

## Think in systems

- Define the intended behavior, constraints, invariants, and relevant edge cases.
- Identify which components own the behavior and how data and dependencies cross their boundaries.
- Prefer existing structures. Evaluate responsibility, cohesion, coupling, encapsulation, and testability.
- Separate business rules from infrastructure and construction from use where the design requires it.
- Consider Strategy, Template Method, Factory, Abstract Factory, Adapter, Decorator, Proxy, or Special Case when a concrete need supports them.
- Explain the chosen approach, alternatives, benefits, and added complexity. Keep the design proportional to the problem.

## Present the design

- Describe the current system, proposed changes, affected components, and open questions.
- State acceptance criteria and how the design can be verified. Keep the proposal concise enough to review before coding.
