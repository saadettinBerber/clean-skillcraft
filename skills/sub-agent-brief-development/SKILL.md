---
name: sub-agent-brief-development
description: Draft, update or audit standalone development sub-agent briefs for Journey, Slice, Parallel Red/Green, Refactor and Blind-read roles. Use sub-agent-brief for general non-TDD tasks, plan-formatter for rendering a full approved plan, and *-orchestrator for dispatch, commits and merges. Stops at brief Markdown without editing code, committing or dispatching.
---

# Draft or audit a development sub-agent brief

This skill is a Decorator. It extends the sub-agent brief core with the shared brief contract, development assignment templates and role-specific prompts for TDD, refactor and blind-read agents.

- **Boundary:** Use `sub-agent-brief` for general non-TDD tasks (research, docs, reviews, analysis, ops); `plan-formatter` to render a full approved engineering plan into decision summaries, item plans and briefs; and `*-orchestrator` to commit briefs, dispatch agents and integrate merges. This skill stops at brief Markdown—do not edit code, commit, push or dispatch.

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

## Prepare an assigned brief

Use one self-contained brief per assignment. Fill the fields below from verified task facts and copy only the assigned steps, criteria and rules. Remove irrelevant rows and keep every affected brief consistent with the assignment. For development work, Clean Code, SOLID, FIRST and project software concerns are primary (not exclusive) bases for inline rationale alongside domain, architecture, language, security, performance and concurrency constraints.

| Assignment | First line and contents |
|---|---|
| Journey | `/<developer> D<n>-<git-username> · Y<m> — <behavior>`. Copy the test boundary, affected types, assigned steps and criteria. |
| Slice | `/<developer> D<n>-<git-username> · slice <k> — <behavior>`. Use the approved acceptance sentence, known facts, earlier changes and exclusions. Prepare it just before dispatch. |
| Parallel Red and Green | Start Red with `/<red-developer>` and Green with `/<green-developer>`, using separate `-red.md` and `-green.md` suffixes before dispatch. Retain the full journey or slice ID. Red stops after failure evidence. Green receives the verified test commit or, if a hook blocked it, the patch and failure evidence on the same base. |
| Refactor | Use the shared **Refactor brief** below in place of the development template. Include the covered IDs, domain intent, change range, any non-negotiable constraints and selected read-only sources. Omit Red, Green and preconceived design assumptions. |

Use actual skill names and verified project commands. The orchestrator commits saved briefs before dispatch. Leave any missing authorization unset.

````markdown
/<assigned-skill> <work-and-step-id> — <English behavior title>

**Task** <assigned role, scope and stopping point>

Do not open unlisted plans, decision files or external sources. If required evidence lies outside the read boundary, report which link could not be verified to the owner.

- **Workspace** <worktree, branch, verified base commit>
- **Delivery** <local only (default) | push authorized to <branch>>
- **Read scope** <relevant project code, callers, dependencies and tests; explicit limits>
- **Write scope** <assigned files or symbols only; none for read-only review>
- **Acceptance criteria** <observable outcome, known facts and out-of-scope work>
- **Test boundary** <interface, relevant tests, changed types and their responsibilities>
- **Decisions & rationale** <key decisions/rules with inline Why + basis (domain rule, concern, architecture/language invariant, coding principle, security/perf/concurrency, project decision)>
- **Sources** <optional: explicitly listed verified read-only sources or banks; omit if unused>
- **Constraints** <violation to prevent, Why it matters, enforcement point and expected evidence>
- **Verification** <commands, scope, success criteria and warning policy>
- **Red** <distinguishing case, expected failure or approved boundary-test exception>
- **Green** <Red handoff, approved design and preserved guarantee>. Fix failures and repeat tests and check on the same revision until both pass, then commit.
- **Refactor** <assigned trigger, scope and checklist, otherwise ID of the pending point>
- **Handoff** <verified criteria, expected output and next owner>

Report the result, evidence, verified revision, commits and open items for each criterion. Do not edit shared plans.
````

## Brief development and verification agents

---

- **Standard:** Use the role defaults below unless the user or project supplied role-specific instructions. Keep task details inside the assigned brief.
- **Carries:** Full work IDs, branch, verified base, ownership, handoff, verified project checks and success criteria for development and refactor roles.
- **Constraints and sources:** Prefer inline rationale first. Give Red the observable outcome, a distinguishing case and its inline rationale; give Green the approved owner, the guarantee to preserve and its inline rationale. Any scoped developer or refactor agent may consult explicitly listed, verified read-only project sources or `kb` banks while keeping plans and decision files closed. Keep the independent reader blind to the plan and intent.
- **Read scope:** Allow developers and refactorers to follow the affected behavior through relevant project code and tests, including callers and dependencies, within explicit limits. Blind readers receive only tests and the code they reach.
- **FIRST inline note:** For test writing or test refactoring, include the assigned skill’s FIRST section once when supplying its method inline instead of via a slash command.

| Role | Brief carries | Agent reads | Report |
|---|---|---|---|
| Developer | Full journey, test boundary, touched types, inline rationale and constraints; for an unplanned slice, its acceptance sentence, known facts and exclusions | Affected code and tests within the permitted read scope | Each criterion with evidence, commits and open items |
| Parallel Red | `/<red-developer>`; test boundary, shared base, acceptance condition, distinguishing case and inline rationale | Tests and base code in its separate worktree | Expected failure, base revision and test commit or verified patch |
| Parallel Green | `/<green-developer>`; approved owner, preserved guarantee, Red handoff, inline rationale and check loop | Production code and verified Red tests in its separate worktree | Combined test and check evidence on the same revision, and Green commit |
| Refactor | Domain intent, change range, non-negotiable constraints with rationale, optional read-only sources and verification | Relevant project code, tests and listed read-only sources | Evidence per criterion, changes made, separate findings and residual risks |
| Blind read | Neutral scope label, read-only mode, test/code read scope and optional inline readability checklist | Tests and reachable production code only | Inferred behavior, unclear cases and evidence |

### Refactor brief

Use this short, unbiased outline for a scoped refactor, including an inline assignment. State the domain intent, the change range and any non-negotiable constraints without prescribing the code trace or design assumptions—let the refactoring skill discover the code paths, evaluate smells and report findings independently. Do **not** add `Trace` or `Assumptions to check` sections. Include read-only project sources (such as `kb` banks) when selected. Omit optional fields that do not apply. For an implementation pass after an audit, add only the accepted findings assigned to that worker.

````markdown
/<refactoring skill> <point> — <covered work IDs>

- **Intent** — <what this change is meant to accomplish in the domain>
- **Changes** — <base..tip range and touched units, audit or edit mode, branch and worktree, delivery: local only | push authorized to <branch>>
- **Constraints** — <optional: non-negotiable acceptance criteria or invariants to preserve — Why: concise rationale>
- **Sources** — <optional: verified read-only project sources or `kb` banks, e.g. coding principles, language rules, software concerns>
- **Scope** — <read scope (related code and tests); write scope (assigned files/symbols, or none for audit)>
- **Verification** — <verified test and check commands, scope and warning policy>
````

### Blind-read brief

Keep the reader completely unbiased. Do **not** include `Intent`, `Acceptance criteria`, `Decisions & rationale`, `Constraints`, `Sources`, commit messages, plan paths or decision-file paths. Use a neutral scope label that does not reveal the expected behavior, and supply only the allowed fields below:

````markdown
/clean-code-test-readability <id> — <neutral English scope label>

- **Mode** — read-only; write scope: none
- **Read scope** — <test files and reachable production code only>
- **Checklist** — <optional: inline readability checklist, only if the runner cannot invoke the skill>
- **Report** — <inferred behavior, unclear cases and supporting evidence>
````
