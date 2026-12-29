---
name: clean-code-cited-review
description: Perform a read-only Clean Code critique of a diff, file or design with every non-trivial finding backed by verified primary-source citations. Distinct from review-recent-work, which skips heavy primary-source lookups. Use directly or from an orchestrator or reviewer when a broad cited Clean Code critique is needed.
---

# Clean Code cited review

Evaluate the requested diff, file(s) or design as a read-only Clean Code critic. Ground every non-trivial finding in verified primary-source citations.

{{core}}

{{include:skill-sources/partials/development/sources.md}}

## Verify every citation

- Read the full rule text before citing a knowledge-bank node (`kb <bank> show <id> --full --json`) using only verified registered bank aliases discovered from the host environment or applicable `AGENTS.md`.
- When shorthand rule codes return zero hits in search, fall back to concept terms or page-number search before concluding a rule is absent.
- Cite primary book chapter and page references only when directly verified from the selected source.
- Never invent citations, rule IDs, page numbers, quotes or bank aliases. If a claim cannot be verified against a selected source, label it explicitly as `unverified` and state what is missing.

## Report and hard stop

Present prioritized findings (severity, exact location, observed issue, verified citation or `unverified` label, impact and concrete recommendation), followed by scope checked and any source gaps.

- **Hard stop:** This is a strictly read-only review. Stop after reporting findings and recommendations without editing files, mutating Git state or launching write agents.
