---
name: codebase-research
description: Research codebase behavior and architecture through focused searches, traced dependencies, and tested assumptions.
---

## Research the codebase

- Clarify the question, constraints, and unknowns. Read relevant project instructions.
- Find the entry points and responsible modules. Use architecture notes to orient yourself, then verify the code.
- Search filenames, symbols, and domain terms. Read matches in context and let findings guide the next search.
- Trace callers, data flow, dependencies, and configuration to establish which implementation runs.
- For a relevant constraint, follow a concrete invalid action to the code that prevents or detects it. Look for paths around that protection, including alternate callers and concurrent writes where relevant.
- Compare implementation, tests, and documentation. Consider alternate paths and failure cases.
- Challenge assumptions with counterevidence. Trace a concrete case and use the smallest safe check that distinguishes explanations.
- When a search misses, reconsider terms, scope, ignored files, and dynamic references before claiming absence.
- End the investigation when evidence answers the question. In a standalone inquiry, report the conclusion, locations, checks and uncertainty without editing files. For a design or plan, use that evidence in the requested output.
