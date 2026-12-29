## Choose development standards

Reuse the project's current choices. For each unresolved choice that affects the work, explain how the alternatives change the handoff, verification cost or risk. Recommend a feasible option and distinguish it from an approved decision.

- Prefer sequential items for shared state or dependencies. For independent work in parallel worktrees, agree on the base, ownership, order of integration, conflict policy and combined verification.
- Choose the development model separately from worktree scheduling. Parallel worktrees may combine built-in agents and external coding runners while reserving independent high-reasoning reviewers for plan review, wide refactors and blind reading. For sequential Red and Green record agent reuse and any context threshold or observable handoff point. For parallel Red and Green record both roles, isolated worktrees, the common base and the verified Red handoff in the brief.
- Name the verified checks for Green and refactor with their respective scopes. Flag refactor-only change checks for review. For each additional check record the selected trigger, owner, scope and any included tests.
- Set a mandatory production and test refactor after each journey, item or group, or name the exact steps and covered range. Include the final partial group. For `1–3` files a single refactor agent may audit and apply directly; for `4+` files prefer two-stage refactoring (read-only multi-lens audit, orchestrator filtering into disjoint file groups, then parallel application). Place the selected independent reading after the covering refactor, whether per journey, item, group or once at the end. Ask about incompatible timing.
- Record unresolved Final or mutation scheduling as `Karar verilmedi`. This sets no new schedule and leaves existing checks in force. When Final or mutation testing runs long, recommend running it on a separate branch and worktree cut from the verified target branch so the user can test the target branch immediately while any resulting fixes return via a separate verified merge.

**Journey formats** — Offer existing choices first. The user can change these formats or add one. Keep the selected name in the summary and apply its details in the item plan.

- **Tam** — One behavior per journey. Write the full template with setup, expected failure, approved design, relevant logging and evidence for each criterion. Cite verified sources where available.
- **Kısa** — Group related behaviors. In the item plan give the test name and expectation, one sentence for implementation, Red evidence and Green test and check results.
- **Az** — Use the acceptance sentence directly. No separate item plan. The main agent writes each slice brief just before dispatch. Keep its Red evidence and Green verification.
- Every format includes mandatory refactor coverage. Put the checklist at the covering point. Keep custom briefing rules in the corresponding agent brief.
