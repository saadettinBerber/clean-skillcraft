---
name: agents-md
description: Create, update or audit root and nested AGENTS.md project guides from verified repository evidence, including local tools, skill workflows, Git discipline and verification gates. Report findings without editing during a review.
---

# Author or audit AGENTS.md

Use this skill to create, update or audit a repository's root and nested `AGENTS.md` guides. Workflow selection and harness configuration belong to `development-setup`. Active work items, execution order and merge standards belong to `decision`.

- For a **review or audit**, stay read-only: report findings with locations and proposed fixes, then stop without editing files.
- For **create or update**, research the repository first, clarify unverified policies and defaults in short grouped questions, then edit only the requested `AGENTS.md` file(s) and leave production code, tests, plans and the project's decision file untouched.

{{core}}

{{include:skill-sources/partials/development/document-style.md}}

{{include:skill-sources/partials/development/sources.md}}

{{include:agents-md/partials/local-cli-contract.md}}

{{include:skill-sources/partials/clean-code/law-of-demeter.md}}

{{include:skill-sources/partials/clean-code/architectural-constraints.md}}

{{include:agents-md/partials/agents-md-standard.md}}

{{include:agents-md/partials/agents-md-interview.md}}
