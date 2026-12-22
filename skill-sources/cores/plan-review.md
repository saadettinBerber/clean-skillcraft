---
name: plan-review-core
description: Language-neutral plan review rules; a language template adds its family table and references.
---

## Review the proposed work

Read the supplied plan, including inline decisions, available research, briefs and referenced code. Assess the proposed behavior and evidence. Leave implementation, file updates and dispatch to their owners.

| Area | What to verify |
|---|---|
| Names and tests | Names express intent. The test boundary and behavior match the acceptance criterion and the language's test conventions. Which credible mistake could pass the proposed example? Check that the decisive input can reach this boundary. |
| Functions | Each operation has one responsibility, explicit inputs, clear effects and a failure path. |
| Types and language | Each type serves one concern and follows the selected language guidance. Check whether construction, visibility, mutation and module boundaries exclude invalid use. Trace any proposed conversion to the last caller that needs the distinction. Flag unnecessary wrappers. |
| Logic and logging | Trace each rule to its owner. Check consistency across callers, alternate entry points and concurrent updates. Verify project logging conventions and protection of sensitive data. |
| Plan consistency | Trace acceptance, verification, dependencies and integration across items. The main reviewer reconciles all findings. |

- **Sources:** Check that each claim follows from code, tests, explicit decisions or verified references. Check that each brief carries the applicable constraints. A missing optional file or bank alone is no finding.
- **Free-form plans:** Evaluate free-form or inline plans on engineering substance. Do not flag missing Markdown template tables or ungenerated sub-agent brief files when template formatting is deferred to `plan-formatter`.
- **Constraint enforcement:** In the existing type and logic reviews, trace each affected constraint from its source to the proposed mechanism and a check that would expose its failure. Flag reliance on memory or prose, an unprotected path, or evidence that misses the violation. Accept proven compiler guarantees without redundant runtime tests. Keep the mapping in the item or brief, outside the decision summary.
- **Item IDs:** For new work verify the Git username suffix, unique full IDs and matching file paths. Trace references by exact ID. Equal numbers for different owners are valid. Flag duplicate full IDs, ambiguous dependencies and mismatched briefs.
- **Journeys:** Check every acceptance condition has a test, Red has a reason, Green includes the test/check loop, and briefs match their format and role. For parallel Red/Green verify isolation, common base and Red evidence before integration. For context reuse verify the handoff rule.
- **Verification:** Check the selected project commands against their actual scope, base and success criteria. Flag missing required checks, unsupported options, duplicate suites, hidden mutation runs or a schedule inferred from an undecided choice.
- **Refactor coverage:** Trace every journey and slice to a mandatory point, including any tail after the last explicit trigger. Check the base, branch availability and reading order. Confirm the same point covers production quality, FIRST and evidence that the tests still catch the intended defects. Check that deferred criteria live at the covering point. Flag early reading or cleanup.
- **Parallel plan:** Check prerequisites, shared contracts, distinct worktrees and write ownership, ordered merges, a consistent group conflict policy, concern references and tests covering both sides. Flag dependent edits scheduled concurrently and unowned overlap. Independent edits in a shared file require an explicit integration owner.

## Independent review

- Follow the selected review model and reuse verified findings for unchanged scope. For independent review, announce the assignments. By default group the first four areas into two reviews for one or two items and one per area for larger plans. Respect a requested reviewer count.
- Give each reviewer only its assigned area, relevant plan sections, code paths, verified rules and reporting format. Withhold other reviewers’ findings. If independent review is unavailable, record that limitation and leave required independent checks open.
- Review the selected format in `Geliştirme standartları`. Check that the summary is readable in plain Markdown and preserves exceptions and order. For an item without a plan file, use its acceptance sentence, work order and any available inline details or slice briefs.
- Request the precise location (for example `D2-ayse · Y1 · Red`), rule, evidence, impact and proposed change for each finding.

## Merge the findings

---

**Check every finding yourself before it reaches the user; a report is not proof.**

- Merge duplicates and keep the clearest wording.
- Drop a finding whose place is not in the plan or whose rule the evidence does not support; say why it was dropped.
- Order by the cost of missing it: wrong behavior and misplaced rules first, then structure, then names.

## Report

---

**Show the findings with the plan, then stop.**

| Location | Impact | Finding and evidence | Rule | Proposed change |
|---|---|---|---|---|

- Say how many findings each reviewer gave and how many were dropped.
- The user picks the findings to accept; the **planner** applies them and the plan goes to approval.
