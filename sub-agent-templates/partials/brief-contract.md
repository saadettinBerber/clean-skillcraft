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
