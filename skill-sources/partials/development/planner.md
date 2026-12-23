## Plan, then stop

---

**Reuse current research, present a free-form, readable engineering plan, run plan review and stop for approval. Planning never starts implementation or dispatches development work.**

- For standalone onboarding or harness configuration use `/development-setup`. For a standalone decision record use `/decision`. For rendering an approved plan into repository Markdown templates or sub-agent brief files use `/plan-formatter`. Reuse confirmed choices and flag stale evidence; none of these skills is a prerequisite.
- Follow the project's decision guide when available. Reuse existing decisions from the conversation and project instructions. Ask only about missing choices that affect the work.
- Present the plan in plain, concise engineering prose, lists or small tables that fit the change. Rigid repository templates and brief files are not required during planning.
- Run the **plan review** before approval. Show findings, apply accepted revisions and identify open questions that block an item.
- Leave production code, test code, `AGENTS.md` and harness settings unchanged during planning.

## What a complete plan decides

---

**Cover every engineering decision the reviewer and implementers need, regardless of formatting.**

- **Item identity and scope:** Assign a unique item ID when needed (explicit or verified Git username suffix if creating repo files), observable acceptance criterion, prerequisites and explicit exclusions.
- **Constraints and protection:** For each material software concern affected, name the verified reference (bank and node ID when available), the enforcing component, the invalid action it prevents and the check that would expose a regression. Omit when none apply. When a durable rule or closed event/variant set would break if teammates forget a second update site, tie it to a compile-time exhaustiveness construct or an automated boundary/parity test in the journey where the boundary is created (or record an explicit enforcement gap).
- **Risks:** Include only credible failure, concurrency, data integrity and resource risks, tied to the journey, observable outcome and verification. Note plausible defects for mutation testing when due.
- **Test boundary:** Name the public interface tests drive, what they catch, what remains for other tests and an existing test to follow.
- **Ordered journeys:** Sequence small journeys so each builds on the last, with explicit links to mandatory refactor points:
  - **Red:** Test name in the family's form, setup (FIRST), expected outcome, failure reason, applicable principle and a reachable distinguishing case that separates intended behavior from a plausible mistake. When the type system already excludes an invalid state, verify that guarantee and note any approved passing boundary-test exception.
  - **Green:** Approved behavior and design, the owner of each affected decision, the guarantee callers must still distinguish, the test and check loop before committing, and any required log (event, project level, fields and test; omit when no log is needed).
  - **Refactor:** Link every journey and slice (including tails) to a mandatory point covering both production quality and tests (FIRST and defect-detection preservation), with trigger, scope, base and owner. If refactor breaks a test, fix or revert back to Green; new behavior starts a new Red.
- **Work order and parallelism:** Specify execution order, equal order for concurrent work, distinct worktrees and write ownership, shared boundaries, common base commit, merge owner and order, conflict policy and combined tests.
- **Verification and policy:** Record verified commands, exact scope, base, success criteria and warning policy for Green, Refactor, blind reading and closure checks (including mutation testing when selected). Flag missing required checks before dispatch.
- **Finish criteria:** State when the item completes: journey and dependent tests pass, full branch range and closure checks are verified, concerns are reconciled with evidence and all refactor points have evidence.

## Hand off to formatting

---

**Stop after presenting the reviewed plan and obtaining approval.**

- Do not emit rigid repository decision tables, item-plan templates or sub-agent brief files during planning unless the user explicitly asks for them.
- Once the user approves the plan (or confirms the decisions to persist), hand the approved plan and any target paths to `/plan-formatter` to render `docs/decision.md` (or the project's decision file), `docs/plans/D<n>-<git-username>.md` and `docs/plans/sub-agent/*.md` briefs without changing any engineering decision.
