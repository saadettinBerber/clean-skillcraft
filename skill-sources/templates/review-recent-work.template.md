---
name: review-recent-work
description: Run a fast, read-only self-review of recent local Git changes (status, diff, recent log) for defects, missing tests and doc drift, ending with a ship verdict. Distinct from clean-code-cited-review, which requires verified primary-source citations. Use when the user invokes review-recent-work.
disable-model-invocation: true
---

# Review recent work

Run a fast, read-only self-review of recent local work using `git status`, `git diff`, `git diff --cached` and `git log -n <N>` (defaulting to the recent commits relevant to the current task). Keep this pass lightweight: do not run heavy primary-source `--full` lookups (use `clean-code-cited-review` when cited primary-source critique is requested).

{{core}}

{{include:skill-sources/partials/development/verification.md}}

## Inspection checklist

1. **Summary of changes** — Briefly list what changed across commits and uncommitted files.
2. **Defects and edge cases** — Flag concrete bugs, unhandled failures, boundary gaps or unintended behavior changes.
3. **Test coverage** — Check whether new or changed behavior has matching tests and whether any existing test was weakened or skipped.
4. **Docs and catalog consistency** — Check for code/documentation contradictions, stale counts, broken links or out-of-sync catalogs/generated outputs.
5. **Unverified assumptions** — Distinguish observed facts from claims that still lack verification.

## Verdict and hard stop

End with a single explicit verdict:

- `ready` — No blocking issues found; ready to proceed.
- `fix before ship` — Concrete defects, missing tests or contradictions must be fixed first.
- `follow-up` — Safe for now, with non-blocking improvements worth tracking.

- **Hard stop:** This is a strictly read-only self-review. Never edit files or mutate Git state.
