---
name: plan-review-core
description: Language-neutral plan review rules; a language template adds its family table and references.
---

## Read the plan

---

**Read `docs/decision.md`, `docs/plans/research.md`, every `docs/plans/D<n>.md`, the prompts in `docs/plans/sub-agent/` and the code the plan names.**

## Announce the review

---

**Before starting, say how many agents review and which lens each takes.**

| Lens | Looks at | Rules |
|---|---|---|
| Names and tests | Test names in the family's form, new type, function and field names, the test boundary | The **refactoring skill**'s Variable section; Clean Code chapter 2, chapter 9 and T1–T9 |
| Functions | Planned functions: one thing, arguments, level of abstraction, command or query, errors | The **refactoring skill**'s Function section |
| Types and the second book | Each changed type: its 25-word description, one concern node, cohesion; construction, access, immutability and composition | The **refactoring skill**'s Type section and the family's additions; the second book's references |
| Logic and logging | One decision per rule, boundaries treated alike, the plan's log lines | The **refactoring skill**'s Logic and Logging sections |
| Plan consistency (main agent) | Every acceptance criterion has a journey and a test; each red fails for a stated reason; each item names a standard from the `Geliştirme` table and its journeys follow their format, and its refactor and check places follow the standard; each prompt follows its `Ajan istemleri` row; no reading comes before the refactor it reads; each journey has a criteria table with evidence and a prompt that copies the journey, the test boundary and the touched types' rows from the plan without a difference; file ownership does not overlap; order follows prerequisites | The **planner**'s rules |

- **Size:** A plan with one or two items gets two agents: names, tests and functions; types, logic and logging. Three or more items get four agents, one per lens. When one lens has too much to read, split it further by item.
- **Runner:** Use the agents the user chose for this work. When none is set, ask: Claude Code sub-agents, DSH sessions through dsh-bridge, Paseo agents or another style.

## Brief each reviewer

---

**Each reviewer works alone, through its own lens only.**

- **Give:** As the `Plan inceleme` row says: the plan files, the code paths the plan names, its lens and the checklist sections it applies, copied into the brief, never a skill's path.
- **Withhold:** The planner's reasoning and the other reviewers' findings, so each review stays independent.
- **Ask for each finding:** Its place in the plan (`D2 · Y1 · Red`), its level, the rule with its page link, why it matters and the proposed change.
- **Evidence:** A finding needs a rule from the sources; taste alone is not a finding.
- **Format:** Review only the parts a journey's format in `Yolculuk biçimleri` lists; a part the format leaves out is not a finding. An item without a plan file is reviewed by its acceptance sentence and order.

## Merge the findings

---

**Check every finding yourself before it reaches the user; a report is not proof.**

- Merge duplicates and keep the clearest wording.
- Drop a finding whose place is not in the plan or whose rule the cited page does not support; say why it was dropped.
- Order by the cost of missing it: wrong behavior and misplaced rules first, then structure, then names.

## Report

---

**Show the findings with the plan, then stop.**

| Place | Level | Finding | Rule | Proposed change |
|---|---|---|---|---|

- Say how many findings each reviewer gave and how many were dropped.
- The user picks the findings to accept; the **planner** applies them and the plan goes to approval.
