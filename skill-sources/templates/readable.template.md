---
name: readable
description: Use /readable to write or reorganize instructions, checklists and procedures into scannable Markdown. Keep each condition with its action and preserve the order of steps.
---

{{core}}

## Readable instructions

---

**Make rules easy to scan without changing their meaning.**

Apply this section to instructions, checklists and procedures. For other prose, use the shared communication guidance.

- **Preserve the request**

  - Keep requirements, conditions, exceptions and scope. Do not invent rules.

  - Follow the requested language and format. Preserve existing headings and intentionally empty sections.

  - Provide previews when requested. Edit files only within the authorized scope.

- **Shape the text**

  - Open each filled section with a brief, bold guiding sentence.

  - Give each bullet one action. Keep its condition attached.

  - Group related rules under short, bold parent bullets. Indent children by two spaces.

  - Leave blank lines between bullets and put `---` below headings.

  - Keep simple lists flat. Use natural wording without fixed word limits.

Before finishing, check that the result preserves obligations, permissions, limits and order. More bullets may make the same content easier to read.

## Examples

---

These examples demonstrate formatting. Their policies apply only to the examples.

### Split and Group

---

**Before**

```markdown
## Local Refinement

Preserve existing conventions and unaffected behavior. Improve touched code in small, verified steps only when a concrete benefit supports the task.
```

**After**

```markdown
## Local Refinement

---

**Improve in small steps. Preserve behavior.**

- **When editing**

  - Follow existing conventions.

  - Preserve unaffected behavior.

  - Improve touched code only when a concrete benefit supports the task.

  - Verify each small change.
```

### Keep Conditions

---

**Before**

```markdown
## Retries

Check the error before retrying. Retry temporary failures at most twice. Report permanent failures without retrying.
```

**After**

```markdown
## Retries

---

**Check the error before retrying.**

- Retry temporary failures at most twice.

- Report permanent failures without retrying.
```
