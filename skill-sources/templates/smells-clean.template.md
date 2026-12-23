---
name: smells-clean
description: Perform a read-only code smells and cyclomatic/cognitive complexity audit (Clean Code Ch. 17) backed by verified primary-source citations. Distinct from clean-code-production-refactoring, which edits code, and from clean-code-cited-review, which runs a broad critique. Use when the user invokes smells-clean.
disable-model-invocation: true
---

# Code smells & complexity Clean Code audit

Audit the requested diff, module or design strictly through the **code smells and control-flow complexity** lens (Clean Code Ch. 17) with verified primary-source citations. Report only signals with a concrete maintenance, readability or defect cost; never invent complexity cutoffs when none are configured.

## Focused audit questions

- **High-cost smells:** Which of the 12 concrete smells (Long Method, Large Class, Feature Envy, Data Clumps, Primitive Obsession, Shotgun Surgery, Divergent Change, Message Chains, Speculative Generality, Temporary Field, Dead Code, Duplicated Code) appear with observable caller or change cost?
- **Cyclomatic complexity:** Where do branching paths, loops or compound conditions multiply untested or redundant alternatives?
- **Cognitive complexity:** Where do deep nesting, abrupt control-flow jumps or mixed business/detail conditions make the main path hard to trace?
- **Minimal repair cost:** What is the smallest contract-preserving change that eliminates each confirmed smell or simplifies the flow, and where is leaving code alone better?
- **Scope focus:** Keep findings grounded in concrete smells and control-flow risk; avoid drifting into test-suite FIRST checks or unrelated architecture reviews unless directly tied to a confirmed smell.

{{include:skill-sources/partials/clean-code/code-smells.md}}

{{include:skill-sources/partials/clean-code/complexity.md}}

{{core}}
