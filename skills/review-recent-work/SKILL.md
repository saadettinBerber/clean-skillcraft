---
name: review-recent-work
description: Run a fast, read-only self-review of recent local Git changes (status, diff, recent log) for defects, missing tests and doc drift, ending with a ship verdict. Distinct from clean-code-cited-review, which requires verified primary-source citations. Use when the user invokes review-recent-work.
disable-model-invocation: true
---

# Review recent work

Run a fast, read-only self-review of recent local work using `git status`, `git diff`, `git diff --cached` and `git log -n <N>` (defaulting to the recent commits relevant to the current task). Keep this pass lightweight: do not run heavy primary-source `--full` lookups (use `clean-code-cited-review` when cited primary-source critique is requested).

## Research the codebase

- Clarify the question, constraints, and unknowns. Read relevant project instructions.
- Find the entry points and responsible modules. Use architecture notes to orient yourself, then verify the code.
- Search filenames, symbols, and domain terms. Read matches in context and let findings guide the next search.
- Trace callers, data flow, dependencies, and configuration to establish which implementation runs.
- For a relevant constraint, follow a concrete invalid action to the code that prevents or detects it. Look for paths around that protection, including alternate callers and concurrent writes where relevant.
- Compare implementation, tests, and documentation. Consider alternate paths and failure cases.
- Challenge assumptions with counterevidence. Trace a concrete case and use the smallest safe check that distinguishes explanations.
- When a search misses, reconsider terms, scope, ignored files, and dynamic references before claiming absence.
- End the investigation when evidence answers the question. In a standalone inquiry, report the conclusion, locations, checks and uncertainty without editing files. For a design or plan, use that evidence in the requested output.

## Project verification

Use the approved checks from the conversation, applicable `AGENTS.md` or an existing decision file. Confirm their invocation, coverage and success criteria against the project's scripts, CI or tool documentation. A scoped agent uses only the verified instructions in its brief.

- **Change check** — Identify the project's way to check the affected code. Include committed and uncommitted work since the relevant base. If the tool cannot select that range, use a verified broader check or report the coverage gap. On structural move/rename branches (`git mv`), whole-file or `--no-renames` diff checks treat moved legacy code as newly written; verify changed lines and newly authored files on the move branch, and anchor whole-file refactors or mutation audits on a post-move base or the newly changed logic.
- **Final and mutation testing** — Respect existing requirements and the selected owner, trigger and scope for each. `Karar verilmedi` adds no schedule and cancels no requirement. If a combined command includes mutation testing, account for it before scheduling either. Clarify incompatible schedules before running it.
- **Evidence** — Record the check, base, tested tree, configuration, actual scope, result and warnings. Reuse results only for identical inputs and proven coverage. A suite already covered by a combined check needs no second run. A changed tree needs fresh evidence.
- **Gaps** — An empty comparison, missing tool, skipped check or failed invocation cannot establish success. Use an approved equivalent when available. Otherwise report the missing coverage and ask for the necessary choice before declaring a required check complete.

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
