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
