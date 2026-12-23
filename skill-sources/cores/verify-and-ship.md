---
name: verify-and-ship-core
description: End-of-task verification, local sync, atomic commit and verified push gate.
---

## Verify and ship

Resolve the target repository's documented verification, local install or sync, commit and push policies from the request, applicable `AGENTS.md` or existing decision file before running commands.

1. **Fresh verification on the final tree** — Run all required checks fresh on the exact tree being shipped (tests, formatter, linter, generated-output checks, concerns and catalog consistency). Never rely on stale results from an earlier tree.
2. **Inspect staged diff and Git identity** — Inspect `git status`, `git diff --cached`, `git var GIT_AUTHOR_IDENT` and `git var GIT_COMMITTER_IDENT`. Never rewrite Git author or committer identity to an agent identity.
3. **Atomic Conventional Commit(s)** — Stage only the intended paths and create atomic Conventional Commit(s) whose header is at most 72 characters with no trailing period, satisfying any active repository hook.
4. **Local sync or install** — If the repository defines a local install or sync command (for example, updating installed skills or local artifacts), run it after committing and report the result.
5. **Authorized push and remote verification** — Push without force only when authorized by the user request or repository policy. After pushing, compare `git ls-remote` against `git rev-parse HEAD` to confirm the remote ref matches the committed revision. If push is not authorized, leave the branch local and report `local only`.

- **Hard stop:** Stop immediately on the first failing gate. Never loosen tests, skip required checks, rewrite Git identity, bypass commit hooks or force-push.
