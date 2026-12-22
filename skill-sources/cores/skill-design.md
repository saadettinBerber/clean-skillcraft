---
name: skill-design
description: Define the responsibility, name and composition of an agent skill.
---

## Give the skill a meaningful name

State the request that should select the skill, its result and where it stops. Pick a short lowercase, hyphenated name that identifies the task. Write a description that distinguishes it from its nearest sibling. A reader should be able to choose from the names and descriptions alone.

Compare the proposed name with every instruction. Move unrelated work to its owner. If the responsibility itself changed, check callers and installed names before renaming. For example, `clean-code-test-readability` reports what a reader understands. `clean-code-test-refactoring` can change existing tests.

## Design the Decorator

Trace one request through the Decorator. In the proposal or handoff, explain why the name fits the task, identify the core and state what each layer adds and which guarantees it preserves.

| SOLID principle | Design decision |
|---|---|
| Single responsibility | Give each maintained Markdown file one job and one reason to change. Split independently changing rules. Keep related steps together. |
| Open/closed | Add a specialized behavior in a decorator. Change the core when the rule belongs to every consumer. |
| Liskov substitution | Preserve inherited scope, safeguards and results. If the new behavior contradicts the base, choose a narrower shared core or a sibling. |
| Interface segregation | Include only the instructions the role needs. Keep independent review separate from implementation. |
| Dependency inversion | Express the required outcome in shared rules. Resolve project tools, sources and language conventions at the edge. |

Apply DRY to maintained sources. Give each rule one owner and reuse it wherever the meaning and reason to change coincide. Prefer the simplest composition that solves the current request (KISS and YAGNI). Extract a fragment when it has a distinct responsibility or real consumers.
