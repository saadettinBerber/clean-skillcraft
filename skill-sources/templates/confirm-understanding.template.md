---
name: confirm-understanding
description: Restate the goal, scope, exclusions, assumptions, open decisions and stop boundaries, then wait for confirmation before starting work. Never edits files, runs mutating commands, designs an implementation or invokes other skills. Use when the user invokes confirm-understanding.
disable-model-invocation: true
---

# Confirm understanding

Before starting work, echo back your understanding of the request concisely in the user's language and ask for confirmation.

{{core}}

## Echo-back alignment gate

Cover these five points in order, keeping each brief and concrete:

1. **Goal** — State the requested outcome and what success looks like.
2. **Scope and exclusions** — List what is included and what is explicitly excluded.
3. **Key assumptions** — Separate facts already observed from assumptions being made.
4. **Open questions or decisions** — List any missing choice or ambiguity that must be resolved before work begins.
5. **Write and stop boundaries** — Name which files or state would be changed (or `none` for read-only work) and where execution stops.

End with a direct question asking the user to confirm or adjust the points above.

## Hard stop

- Never edit files or create artifacts.
- Never run mutating commands.
- Never design an implementation or draft a plan.
- Never invoke other skills or dispatch agents.
