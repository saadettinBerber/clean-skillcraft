---
name: plan-review-core
description: Language-neutral plan review rules; a language template adds its family table and references.
---

## Read the plan

---

**Read the plan in its supplied form, including inline decisions, available research, item plans, briefs and referenced code.**

## Announce the review

---

**Before starting, say how many agents review and which lens each takes.**

| Lens | Looks at | Rules |
|---|---|---|
| Names and tests | Test names in the family's form, new type, function and field names, the test boundary | The **refactoring skill**'s Variable section; the selected naming and test principles |
| Functions | Planned functions: one thing, arguments, level of abstraction, command or query, errors | The **refactoring skill**'s Function section |
| Types and language rules | Each changed type: its 25-word description, one software concern, cohesion; construction, access, immutability and composition | The **refactoring skill**'s Type section and the family's additions; selected language guidance when available |
| Logic and logging | One decision per rule, boundaries treated alike, the plan's log lines | The **refactoring skill**'s Logic and Logging sections |
| Plan consistency (main agent) | Trace acceptance criteria, evidence, standards and integration across all work items | Planner's template and execution standards |

- **Sources:** Check that each claim follows from code, tests, explicit decisions or verified references. Check that each brief carries the applicable constraints. A missing optional file or bank alone is no finding.
- **Item IDs:** For new work verify the Git username suffix, unique full IDs and matching file paths. Trace references by exact ID. Equal numbers for different owners are valid. Flag duplicate full IDs, ambiguous dependencies and mismatched briefs.
- **Journeys:** Check every acceptance condition has a test, Red has a reason, Green includes the test/check loop, and briefs match their format and role. For parallel Red/Green verify isolation, common base and Red evidence before integration. For context reuse verify the handoff rule.
- **Verification:** Check the selected project commands against their actual scope, base and success criteria. Flag missing required checks, unsupported options, duplicate suites, hidden mutation runs or a schedule inferred from an undecided choice.
- **Refactor coverage:** Trace every journey and slice to a mandatory point, including any tail after the last explicit trigger. Check the base, full checklist, evidence, branch availability and reading order. Reject an early reading or premature cleanup.
- **Parallel plan:** Check prerequisites, shared contracts, distinct worktrees and write ownership, ordered merges, a consistent group conflict policy, concern references and tests covering both sides. Flag dependent edits scheduled concurrently and unowned overlap. Independent edits in a shared file require an explicit integration owner.

- **Size:** A plan with one or two items gets two agents: names, tests and functions; types, logic and logging. Three or more items get four agents, one per lens. When one lens has too much to read, split it further by item.
- **Runner:** Use the agents the user chose for this work. When none is set, ask: Claude Code sub-agents, DSH sessions through dsh-bridge, Paseo agents or another style.

## Brief each reviewer

---

**Each reviewer works alone, through its own lens only.**

- **Give:** As the `Plan inceleme` row says: the plan files, the code paths the plan names, its lens and the checklist sections it applies, copied into the brief, never a skill's path.
- **Withhold:** The planner's reasoning and the other reviewers' findings, so each review stays independent.
- **Ask for each finding:** Its place in the plan (`D2-ayse · Y1 · Red`), its level, the rule and supporting evidence, why it matters and the proposed change.
- **Evidence:** Support each finding with a principle and concrete evidence.
- **Format:** Review the selected journey format in `Geliştirme standartları`. Check the summary is scannable and preserves decisions, exceptions and order. An item without a plan file is reviewed by its acceptance sentence and order.

## Merge the findings

---

**Check every finding yourself before it reaches the user; a report is not proof.**

- Merge duplicates and keep the clearest wording.
- Drop a finding whose place is not in the plan or whose rule the evidence does not support; say why it was dropped.
- Order by the cost of missing it: wrong behavior and misplaced rules first, then structure, then names.

## Report

---

**Show the findings with the plan, then stop.**

| Place | Level | Finding | Rule | Proposed change |
|---|---|---|---|---|

- Say how many findings each reviewer gave and how many were dropped.
- The user picks the findings to accept; the **planner** applies them and the plan goes to approval.
