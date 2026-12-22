---
name: plan-formatter
description: Format an approved engineering plan into repository Markdown templates for decision summaries, item plans and sub-agent briefs without altering decisions. Use when the user invokes plan-formatter.
---

# Format an approved plan into repository templates

This skill is a Decorator. It extends the language-neutral plan formatting core with repository document style, decision summary format, item-plan templates and sub-agent brief contracts.

- **Boundary:** Use `*-planner` to make engineering decisions and run review, `decision` to manage a standalone decision file independently of a plan, `sub-agent-brief` / `sub-agent-brief-development` to draft or audit standalone briefs outside full plan rendering, and `*-orchestrator` to commit briefs, dispatch agents and integrate merges. `plan-formatter` only renders already approved decisions into Markdown templates.

{{core}}

{{include:skill-sources/partials/development/document-style.md}}

{{include:skill-sources/partials/development/decision-format.md}}

{{include:skill-sources/partials/development/plan-templates.md}}

{{include:sub-agent-templates/partials/brief-contract.md}}

{{include:sub-agent-templates/partials/development-brief.md}}

{{include:sub-agent-templates/partials/agent-prompts.md}}
