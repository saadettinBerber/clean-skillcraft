---
name: smells-clean
description: Perform a read-only code smells and cyclomatic/cognitive complexity audit (Clean Code Ch. 17) backed by verified primary-source citations. Distinct from clean-code-production-refactoring, which edits code, and from clean-code-cited-review, which runs a broad critique. Use directly or from an orchestrator or reviewer when auditing concrete code smells, control-flow complexity, hidden temporal coupling or near-cap compression.
---

# Code smells & complexity Clean Code audit

Audit the requested diff, module or design strictly through the **code smells and control-flow complexity** lens (Clean Code Ch. 17) with verified primary-source citations. Report only signals with a concrete maintenance, readability or defect cost; never invent complexity cutoffs when none are configured.

## Focused audit questions

- **High-cost smells:** Which of the 15 concrete smells (Long Method, Large Class, Feature Envy, Data Clumps, Primitive Obsession, Shotgun Surgery, Divergent Change, Message Chains, Speculative Generality, Temporary Field, Mutable Control-Flow Flag, Hidden Temporal Coupling, Commented-Out Code, Dead Code, Duplicated Code) appear with observable caller or change cost?
- **Cyclomatic complexity:** Where do branching paths, loops or compound conditions multiply untested or redundant alternatives?
- **Cognitive complexity:** Where do deep nesting, abrupt control-flow jumps or mixed business/detail conditions make the main path hard to trace?
- **Control-flow flags, dead comments & coupling:** Where do mutable control-flow flags coordinate branching across lines, commented-out code linger instead of relying on version control, hidden temporal coupling force callers into an unenforced call order, or near-cap compression pack unrelated logic into dense code just to stay under a size or line limit?
- **Minimal repair cost:** What is the smallest contract-preserving change that eliminates each confirmed smell or simplifies the flow, and where is leaving code alone better?
- **Scope focus:** Keep findings grounded in concrete smells and control-flow risk; avoid drifting into test-suite FIRST checks or unrelated architecture reviews unless directly tied to a confirmed smell.

{{include:skill-sources/partials/clean-code/code-smells.md}}

{{include:skill-sources/partials/clean-code/complexity.md}}

{{core}}
