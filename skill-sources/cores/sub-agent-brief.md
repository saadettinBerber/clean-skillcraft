---
name: sub-agent-brief
description: Domain-agnostic rules for creating, updating and auditing self-contained sub-agent briefs.
---

## Draft, update or audit a sub-agent brief

Identify the requested operation (**Create**, **Update**, or **Read-only audit**), the target agent role and whether the output is inline Markdown or a saved brief file. Reuse verified facts from the conversation and any requester-supplied context.

- **Create** — Build a self-contained, dispatch-ready brief using the role's template and the brief contract. Include only the context, rationale, scope and checks the assignee needs to complete and verify its assigned work.
- **Update** — Compare the requested change against the existing brief. Edit only the affected fields in place, preserve unrelated decisions, boundaries and verified facts, and report an unchanged result if the brief already matches.
- **Read-only audit** — Do not edit files. Check the brief against the contract and role boundaries. Report each violation, gap or leaked context with its location, impact and proposed fix; distinguish unverified references from confirmed defects.

- **Flag gaps instead of inventing:** When a required input (such as a verified path, command, rule ID, branch/worktree, base commit, delivery authorization or stopping point) is missing or ambiguous, stop and ask the requester or list an explicit open gap. Never fabricate values to make a brief look complete.
- **Check before marking ready:** Confirm the brief starts cleanly, respects the assignee's read/write boundaries, states its verification criteria and report format, and contains zero unresolved placeholders or stray references to external planning documents.
- **Hard stop:** Only create, update or audit brief Markdown text. Do not edit production or test code, shared plans or decision files, do not run implementation or test commands, and do not commit, push or dispatch sub-agents.
