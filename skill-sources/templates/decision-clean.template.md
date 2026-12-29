---
name: decision-clean
description: Analyze and explain a conversation decision or plan section from both sides using verified Clean Code primary-source citations (supporting principles, counterbalancing warnings and tradeoffs). Read-only; distinct from decision (which edits or validates decision files) and clean-code-cited-review (which critiques code or diffs for violations). Use directly or from an orchestrator or reviewer when a balanced, cited assessment of a design or plan decision is needed.
---

# Decision analysis with Clean Code sources

Evaluate the latest conversation decision or the pointed plan/decision section from **both sides** using verified Clean Code primary-source citations. Surface why the decision holds and where over-application would cause harm so the reader gets a balanced assessment instead of confirmation bias.

## Analysis flow

1. **Restate the decision:** Summarize the latest conversation decision or pointed plan/decision section and the concrete problem it addresses.
2. **Supporting principles:** Cite verified `coding-principles` (`kb <bank> show <id> --full --json`, using only a verified registered `<bank>` name) and primary book chapter/page references showing why the decision is sound.
3. **Counterbalancing principles & tradeoffs:** Cite verified principles that warn against over-application, dogma or hidden cost (for example, Ch. 12 simple-design pragmatism vs premature splitting, or change-as-trigger) so the reader sees both sides rather than one-sided confirmation bias.
4. **Verdict & boundaries:** Explain in plain language when this decision holds, when the opposite choice would be better, and label any unverified claim explicitly as `unverified`.

- **Scope and stop:** Strictly read-only. Never edit code, plans or the project's decision file; route recording or editing decisions to `decision`.

{{core}}
