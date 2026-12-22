---
name: decision
description: Create, update or validate the project's decision file (default docs/decision.md) in place or inline. Use for decision records, development standards and work order consistency. Leave detailed planning and implementation to their owners.
---

# Maintain project decisions

{{core}}

## Apply the project format

- Use the existing location or approved inline record. Create a file only when requested or required by the project. Leave `AGENTS.md` unchanged unless explicitly asked to edit it. Keep the project's language and layout when updating an existing record.
- Check the target branch and language, chosen sources, applicable standard for each item and any overrides. Verify commands and coverage from project scripts or CI. Compare full IDs, acceptance criteria, prerequisites, ordering, refactor coverage and integration rules across existing links. Check for missing dependencies and cycles.
- With no planned work, keep the standing choices alone. Never invent an item to fill the example. Flag any affected plans and briefs for the planner. Stop at the decision record. Leave code, tool settings, plans, briefs and dispatch untouched.

{{include:skill-sources/partials/development/sources.md}}

{{include:skill-sources/partials/development/document-style.md}}

{{include:skill-sources/partials/development/development-standards.md}}

{{include:skill-sources/partials/development/resource-guidance.md}}

{{include:skill-sources/partials/development/decision-format.md}}
