---
name: development-setup
description: Onboard a project by inspecting its code, tests and constraints and recommending a development workflow. Use before planning to choose standards, checks, worktrees and agent handoffs. Return a read-only proposal.
---

# Set up a development workflow

Help a new contributor answer how to work here and which choices still need agreement. Keep this investigation read-only. Apply the research steps to the workflow, using one representative change to check assumptions.

{{core}}

## Establish what already works

1. Locate repository instructions, existing decisions, target branch, languages, build manifests and CI. Trace a representative entry point to its owning module and tests. Cite the files that establish conventions and prerequisites. Distinguish observed practice from required policy.
2. Identify the normal local test, change check, integration suite and release checks. Verify commands, tooling, scope, baseline and warning rules against scripts or CI. Check whether a command also runs end-to-end or mutation tests. Mark unrun checks and missing dependencies explicitly. Do not install tools or run a suite for onboarding.
3. Identify the contributor's goals, available disk, agent capacity and relevant usage limits where observable. Check whether the work shares files, state or fixtures. Ask only about unresolved constraints that could change a recommendation.

{{include:skills/partials/sources.md}}

{{include:skills/partials/development-standards.md}}

{{include:skills/partials/resource-guidance.md}}

## Hand off the choices

Return a compact inline proposal with the observed baseline, confirmed choices, recommended changes and reasons, fallback triggers and unanswered questions. Explain the first verification step and when to reassess. For example, when two items edit the same module, sequence them even if two worktrees fit.

For a requested decision file, pass only approved choices and their sources to `/decision`. For a feature plan, pass the confirmed workflow to the appropriate planner. Otherwise stop at the proposal. Leave project files, settings, worktrees and agents unchanged.
