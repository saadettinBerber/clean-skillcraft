---
name: development-setup
description: Onboard a project by inspecting its code, tests and constraints and recommending a development workflow. Use before planning to choose standards, checks, worktrees and agent handoffs. Propose by default. Configure supported project settings only on explicit request.
---

# Set up a development workflow

Help a new contributor answer how to work here and which choices still need agreement. Keep this investigation read-only. Apply the research steps to the workflow, using one representative change to check assumptions.

{{core}}

## Establish what already works

1. Locate repository instructions, existing decisions, target branch, languages, build manifests and CI. Trace a representative entry point to its owning module and tests. Cite the files that establish conventions and prerequisites. Distinguish observed practice from required policy.
2. Identify the normal local test, change check, integration suite and release checks. Verify commands, tooling, scope, baseline and warning rules against scripts or CI. Check whether a command also runs end-to-end or mutation tests. Note whether heavy UI or framework dependencies slow local tests or mutation runs and, when observed, propose workspace/core separation or local build-cache/linker options without modifying machine settings automatically. Mark unrun checks and missing dependencies explicitly. Do not install tools or run a suite for onboarding.
3. Identify the contributor's goals, available disk, agent capacity and relevant usage limits where observable. Check whether the work shares files, state or fixtures. Ask only about unresolved constraints that could change a recommendation.

{{include:skill-sources/partials/development/sources.md}}

{{include:skill-sources/partials/development/development-standards.md}}

{{include:skill-sources/partials/development/resource-guidance.md}}

## Configure only on explicit request

For a requested harness change, verify the installed version, supported keys, effective model and project layer before editing. Change only authorized project settings. Preserve unrelated values and global defaults. If support or the usable window is unknown, leave the affected setting alone and explain the checkpoint fallback.

For example, check the [Codex configuration reference](https://developers.openai.com/codex/config-reference/) against the installed harness. In a trusted project that supports these keys, use the project's `.codex/config.toml` for a requested 50% threshold.

- For turn-end compaction, set `model_post_turn_compact_threshold_percent = 50`.
- For in-turn compaction, set `model_auto_compact_token_limit` to half the verified usable window in tokens, rounded down, with `model_auto_compact_token_limit_scope = "total"`. Check the model and usable fraction for each affected agent. Avoid one fixed threshold across unequal windows.

Verify syntax and inspect the effective settings from the project directory. Confirm which agents load the values and whether a restart is needed. If verification fails, undo only your failed edit, explain the gap and provide the handoff fallback. Report the path, previous and effective values and evidence. Distinguish loaded settings from an observed compaction event.

## Hand off the choices

Return a compact inline proposal with the observed baseline, confirmed choices, recommended changes and reasons, fallback triggers and unanswered questions. Explain the first verification step and when to reassess. For example, when two items edit the same module, sequence them even if two worktrees fit.

For a requested decision file, pass only approved choices and their sources to `/decision`. For a project `AGENTS.md` or nested module guides, pass observed commands, local tools and boundaries to `/agents-md`. For a feature plan, pass the confirmed workflow to the appropriate planner. Stop after the proposal and any requested configuration. Leave development, worktree creation and dispatch to their owners.
