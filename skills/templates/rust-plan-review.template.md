---
name: rust-plan-review
description: Review a Rust plan before approval with several independent agents, each through one lens - names and tests, functions, types and Effective Rust, logic and logging - then check and merge their findings. Changes no file. Use when rust-planner finishes a plan or when the user asks to review a Rust plan.
---

# Review a Rust plan

Review the plan, not the code: a weak name, a function with two jobs or a rule in the wrong type is cheapest to fix before any code exists. Change no file; `rust-planner` applies the findings the user accepts.

{{include:skills/partials/rust-family.md}}

{{core}}

{{include:skills/partials/agent-prompts.md}}

{{include:skills/partials/rust-references.md}}
