---
name: verify-and-ship
description: Run fresh end-of-task verification, local sync, atomic commit and verified push when authorized, stopping immediately on the first failing gate. Use when the user invokes verify-and-ship.
disable-model-invocation: true
---

# Verify and ship

{{core}}

{{include:skill-sources/partials/development/verification.md}}

{{include:skill-sources/partials/development/closure.md}}

## Report format

Lead with the ship verdict (`shipped`, `committed local only`, or `stopped at gate`). Report:

- Each verification command executed, its tested revision and pass/fail result.
- Commit hash(es), subject line(s) and author/committer identity verification.
- Local sync or install result (or `not configured`).
- Push status (`git ls-remote` compared with `git rev-parse HEAD`, or `local only`).
- First failing gate and next action, if stopped.
