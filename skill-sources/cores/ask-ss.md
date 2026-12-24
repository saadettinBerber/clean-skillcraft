---
name: ask-ss-core
description: Live read-only discovery and concise plain-Markdown recommendation of available skills.
---

## Live skill-selection contract

- **Verify from live metadata only:** Read skill frontmatter (`name`, `description`, `disable-model-invocation`) from the active catalog or installed skill root. Never hard-code, guess or invent skill names.
- **Plain, terse output:** Lead with the matching skill(s) in a compact plain-Markdown table. Briefly explain unfamiliar labels or abbreviations and distinguish close siblings without unsolicited how-to prose.
- **Read-only boundary:** Recommend skills and stop without editing files, changing repository state, installing packages or invoking another skill.
