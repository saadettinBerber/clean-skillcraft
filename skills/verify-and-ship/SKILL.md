---
name: verify-and-ship
description: Run fresh end-of-task verification, local sync, atomic commit and verified push when authorized, stopping immediately on the first failing gate. Use when the user invokes verify-and-ship.
disable-model-invocation: true
---

# Verify and ship

## Verify and ship

Resolve the target repository's documented verification, local install or sync, commit and push policies from the request, applicable `AGENTS.md` or existing decision file before running commands.

1. **Fresh verification on the final tree** — Run all required checks fresh on the exact tree being shipped (tests, formatter, linter, generated-output checks, concerns and catalog consistency). Never rely on stale results from an earlier tree.
2. **Inspect staged diff and Git identity** — Inspect `git status`, `git diff --cached`, `git var GIT_AUTHOR_IDENT` and `git var GIT_COMMITTER_IDENT`. Never rewrite Git author or committer identity to an agent identity.
3. **Atomic Conventional Commit(s)** — Stage only the intended paths and create atomic Conventional Commit(s) whose header is at most 72 characters with no trailing period, satisfying any active repository hook.
4. **Local sync or install** — If the repository defines a local install or sync command (for example, updating installed skills or local artifacts), run it after committing and report the result.
5. **Authorized push and remote verification** — Push without force only when authorized by the user request or repository policy. After pushing, compare `git ls-remote` against `git rev-parse HEAD` to confirm the remote ref matches the committed revision. If push is not authorized, leave the branch local and report `local only`.

- **Hard stop:** Stop immediately on the first failing gate. Never loosen tests, skip required checks, rewrite Git identity, bypass commit hooks or force-push.

## Project verification

Use the approved checks from the conversation, applicable `AGENTS.md` or an existing decision file. Confirm their invocation, coverage and success criteria against the project's scripts, CI or tool documentation. A scoped agent uses only the verified instructions in its brief.

- **Change check** — Identify the project's way to check the affected code. Include committed and uncommitted work since the relevant base. If the tool cannot select that range, use a verified broader check or report the coverage gap. On structural move/rename branches (`git mv`), whole-file or `--no-renames` diff checks treat moved legacy code as newly written; verify changed lines and newly authored files on the move branch, and anchor whole-file refactors or mutation audits on a post-move base or the newly changed logic.
- **Final and mutation testing** — Respect existing requirements and the selected owner, trigger and scope for each. `Karar verilmedi` adds no schedule and cancels no requirement. If a combined command includes mutation testing, account for it before scheduling either. Clarify incompatible schedules before running it.
- **Evidence** — Record the check, base, tested tree, configuration, actual scope, result and warnings. Reuse results only for identical inputs and proven coverage. A suite already covered by a combined check needs no second run. A changed tree needs fresh evidence.
- **Gaps** — An empty comparison, missing tool, skipped check or failed invocation cannot establish success. Use an approved equivalent when available. Otherwise report the missing coverage and ask for the necessary choice before declaring a required check complete.

## Close verified work

Only the independent item owner or the orchestrator updates shared records. Keep each item open through its last covering refactor, scheduled reading and dependent integration. Verify the agreed checks on the resulting code.

- Update only a designated writable source of project concerns; for read-only sources report proposed changes. On every add, update or remove before closing work, run all four consistency and freshness checks: (1) code and test alignment (remove or update orphaned references on delete/rename), (2) link, dependency and index integrity (no broken links, missing nodes or dangling references; index kept in sync), (3) conflict and duplication check against existing concerns, and (4) any configured validator or rebuild step without hand-editing generated views.
- Remove completed rows and temporary files by exact work ID. Preserve sources, standards, pending prerequisites and shared briefs still needed by another item. Remove temporary research only after the last item closes.
- Report evidence and remaining work. For an inline plan, report completion in the conversation.

## Report format

Lead with the ship verdict (`shipped`, `committed local only`, or `stopped at gate`). Report:

- Each verification command executed, its tested revision and pass/fail result.
- Commit hash(es), subject line(s) and author/committer identity verification.
- Local sync or install result (or `not configured`).
- Push status (`git ls-remote` compared with `git rev-parse HEAD`, or `local only`).
- First failing gate and next action, if stopped.
