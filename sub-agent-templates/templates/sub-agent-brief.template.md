---
name: sub-agent-brief
description: Draft, update or audit self-contained sub-agent briefs for general non-TDD tasks such as research, documentation, reviews, analysis and operations. Use sub-agent-brief-development for TDD/Refactor/Blind-read briefs, plan-formatter for rendering a full approved plan, and *-orchestrator for dispatch and execution.
---

# Draft or audit a sub-agent brief

This skill is a Decorator. It extends the sub-agent brief core with the shared brief contract, a general task template and a read-only audit checklist.

- **Boundary:** Use `sub-agent-brief-development` for implementation, test-first, refactor or blind-read briefs; `plan-formatter` to render a full approved engineering plan; and `*-orchestrator` to commit briefs, dispatch agents and integrate merges.

{{core}}

{{include:sub-agent-templates/partials/brief-contract.md}}

## General task brief template

Use this template for standalone research, documentation, review, analysis or operational briefs. Omit optional sections that do not apply, and remove all angle-bracket placeholders before dispatch.

````markdown
/<assigned-skill> <task-id> — <English task title>

**Task** <assigned role, concrete deliverable and stopping point>

Work from this brief and the permitted read scope only. Do not open unlisted documents or external sources; if required evidence lies outside the read scope, report which item could not be verified.

- **Decisions & rationale** <non-trivial rules, assumptions or choices — Why: concise reason (basis: domain rule | software concern | architecture/language invariant | coding principle | security/performance/concurrency constraint | project decision + verified ref/ID)>
- **Read scope** <verified files, directories or read-only sources the assignee may inspect; explicit exclusions>
- **Write scope** <exact files/paths the assignee may create or edit, or `none` for read-only tasks>
- **Boundaries & non-goals** <what must stay untouched and what is explicitly out of scope>
- **Delivery** <local only (default) | push authorized to <branch>>
- **Verification** <checks, evidence or review steps required before finishing; warning or citation policy>
- **Report** <expected structure: outcome, evidence, citations, open questions and unverified gaps>
````

## Read-only brief audit

Check an existing brief against every item below without editing files. Report each defect with its quoted line, impact and recommended fix.

- **Invocation:** Starts at byte 0 with `/<skill> <id> — <English title>` (no preamble, heading or outer fence), or supplies applied skill sections inline without naming a skill file path.
- **English compliance:** Prompt, follow-up expectations and handoff instructions are in English.
- **Zero indirection:** Contains all needed facts inline and avoids pointing to external plan, decision or research paths.
- **Inline rationale:** Non-trivial decisions, rules and constraints include a concise `Why:` and verified basis rather than bare imperatives.
- **Verified references:** Cited paths, rule IDs, commands and read-only source aliases are confirmed or explicitly flagged as unverified.
- **Scope separation:** Read scope and write scope are explicit; read-only tasks specify `write scope: none`.
- **Delivery boundary:** States `local only` or explicit `push authorized` with target branch without trying to self-authorize a push.
- **Dispatch readiness:** Zero unresolved placeholders (`<...>`, `{{...}}`, `TBD`, `TODO`) remain if marked ready to dispatch.
