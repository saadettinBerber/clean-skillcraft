---
name: swarm-dispatch
description: Delegate parallel work across a lean swarm or sub-agent team with disjoint file ownership, English self-contained briefs, read-only verification and clean integration. Distinct from sub-agent-brief, which drafts brief Markdown and stops before dispatch. Use when the user invokes swarm-dispatch.
disable-model-invocation: true
---

# Swarm dispatch

## Delegate parallel work cleanly

1. **Size a lean team** — Split work only into genuinely independent pieces that benefit from running concurrently. Avoid spawning redundant agents for tightly coupled or trivial steps.
2. **Assign disjoint file ownership** — Give every author an explicit, non-overlapping write scope. Use `workspace: "share"` for concurrent authors that edit or build at the same time; keep `inherit` for readers and verifiers.
3. **Dispatch self-contained English briefs** — Follow the brief contract below. Include inline rationale, explicit read/write scopes, verification commands and delivery boundaries. Validate briefs with the project's brief validator when available.
4. **Respect model choice** — Use the model requested by the user. Otherwise inherit the coordinator's model.
5. **Pair authors with read-only verification** — Assign an independent read-only verifier to check outputs against acceptance criteria and contracts. For `4+` files or multi-concern reviews, partition read-only inspection across the relevant focused single-responsibility review skills (`naming-clean`, `smells-clean`, `errors-clean`, `solid-clean`, `demeter-clean`, `concurrency-clean`, `first-clean`, `constraints-clean`) instead of overloading one monolithic reviewer, slicing any configured deterministic sensor or check output to each matching lens before sign-off. When a verifier finds an issue, the author fixes it.
6. **Integrate and verify** — Merge verified commits cleanly one piece at a time, inspect the combined diff and run the repository's full checks on the integrated tree before finishing.

- **Hard stop:** Never let two authors edit the same file. Never push remotely unless explicitly authorized by the user or repository policy.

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

## Integration checklist

Before reporting completion:

- Confirm every author stayed inside its assigned write scope and no two authors edited the same file.
- Confirm the read-only verifier checked each deliverable against its contract and acceptance criteria.
- Record integrated commit hashes, workspace/branch cleanup status, combined verification command outputs and delivery status (`local only` unless push is explicitly authorized).
