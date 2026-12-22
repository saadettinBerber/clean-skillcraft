---
name: sub-agent-brief
description: Draft, update or audit self-contained sub-agent briefs for general non-TDD tasks such as research, documentation, reviews, analysis and operations. Use sub-agent-brief-development for TDD/Refactor/Blind-read briefs, plan-formatter for rendering a full approved plan, and *-orchestrator for dispatch and execution.
---

# Draft or audit a sub-agent brief

This skill is a Decorator. It extends the sub-agent brief core with the shared brief contract, a general task template and a read-only audit checklist.

- **Boundary:** Use `sub-agent-brief-development` for implementation, test-first, refactor or blind-read briefs; `plan-formatter` to render a full approved engineering plan; and `*-orchestrator` to commit briefs, dispatch agents and integrate merges.

## Draft, update or audit a sub-agent brief

Identify the requested operation (**Create**, **Update**, or **Read-only audit**), the target agent role and whether the output is inline Markdown or a saved brief file. Reuse verified facts from the conversation and any requester-supplied context.

- **Create** — Build a self-contained, dispatch-ready brief using the role's template and the brief contract. Include only the context, rationale, scope and checks the assignee needs to complete and verify its assigned work.
- **Update** — Compare the requested change against the existing brief. Edit only the affected fields in place, preserve unrelated decisions, boundaries and verified facts, and report an unchanged result if the brief already matches.
- **Read-only audit** — Do not edit files. Check the brief against the contract and role boundaries. Report each violation, gap or leaked context with its location, impact and proposed fix; distinguish unverified references from confirmed defects.

- **Flag gaps instead of inventing:** When a required input (such as a verified path, command, rule ID, branch/worktree, base commit, delivery authorization or stopping point) is missing or ambiguous, stop and ask the requester or list an explicit open gap. Never fabricate values to make a brief look complete.
- **Check before marking ready:** Confirm the brief starts cleanly, respects the assignee's read/write boundaries, states its verification criteria and report format, and contains zero unresolved placeholders or stray references to external planning documents.
- **Hard stop:** Only create, update or audit brief Markdown text. Do not edit production or test code, shared plans or decision files, do not run implementation or test commands, and do not commit, push or dispatch sub-agents.

## Sub-agent brief contract

---

**A brief supplies the task, its rationale and its limits. The skill supplies the method.**

- **Language:** Write sub-agent prompts, follow-ups and handoffs in English. Keep user communication and project documents in the project's language.
- **First-character `/` discipline:** When invoking a skill, byte 0 of the dispatched brief must be `/` (`/<skill> <id> — <English title>`). Put no greeting, preamble, Markdown heading or outer code fence before `/`.
- **Self-contained, zero indirection:** Carry every fact, rule and stopping point the assignee needs directly inside the brief. Never mention or reference external plan, decision or research paths inside a scoped developer, refactor or blind-reader brief.
- **Inline rationale (multi-source):** Give every non-trivial decision, rule or constraint a concise inline reason: `<decision, rule, or constraint> — Why: <1–2 sentence reason> (basis: <domain rule | software concern | architecture/language invariant | coding principle | security/performance/concurrency constraint | project decision + verified ref/ID>)`.
- **Verify before citing:** Verify every file path, rule ID, command and read-only source alias before quoting or listing it inline. Never invent paths, IDs or knowledge-bank aliases.
- **Read/write separation:** State the read scope and write scope explicitly (`none` for read-only reviews and audits). Reading a dependency grants no edit rights.
- **Delivery boundary:** State `local only` (default) or explicit `push authorized` with the target branch. A brief cannot grant permission to push on its own.
- **Placeholder-free dispatch gate:** Never dispatch a brief that still contains unresolved placeholders (`<...>`, `{{...}}`, `TBD`, `TODO`). While drafting, stop and obtain missing facts (or flag explicit open gaps to the requester) before marking the brief dispatch-ready.
- **Skills fallback:** An agent that can run the skill starts with its slash command; otherwise supply the sections it applies inline, never the skill's file path.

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
