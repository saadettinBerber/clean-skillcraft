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
