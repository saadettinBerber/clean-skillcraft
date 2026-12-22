---
name: sub-agent-brief-development
description: Draft, update or audit standalone development sub-agent briefs for Journey, Slice, Parallel Red/Green, Refactor and Blind-read roles. Use sub-agent-brief for general non-TDD tasks, plan-formatter for rendering a full approved plan, and *-orchestrator for dispatch, commits and merges. Stops at brief Markdown without editing code, committing or dispatching.
---

# Draft or audit a development sub-agent brief

This skill is a Decorator. It extends the sub-agent brief core with the shared brief contract, development assignment templates and role-specific prompts for TDD, refactor and blind-read agents.

- **Boundary:** Use `sub-agent-brief` for general non-TDD tasks (research, docs, reviews, analysis, ops); `plan-formatter` to render a full approved engineering plan into decision summaries, item plans and briefs; and `*-orchestrator` to commit briefs, dispatch agents and integrate merges. This skill stops at brief Markdown—do not edit code, commit, push or dispatch.

{{core}}

{{include:sub-agent-templates/partials/brief-contract.md}}

{{include:sub-agent-templates/partials/development-brief.md}}

{{include:sub-agent-templates/partials/agent-prompts.md}}
