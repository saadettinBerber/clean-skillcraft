## Project sources

---

**Apply Clean Code principles in every project. Let the user and the project identify the sources.**

- Use names that reveal intent, focused responsibilities and explicit boundaries. Keep related behavior together, dependencies visible and tests readable.
- When a scoped development or refactor brief limits access, use only its supplied rules, evidence and any read-only sources it explicitly lists. Otherwise resolve each topic independently from the current conversation, applicable `AGENTS.md` and any existing `decision.md` (including `docs/decision.md`). Respect explicit task choices and the scope of project rules. Ask about an unresolved conflict only if it affects the decision.
- A decision file, external reference and knowledge bank are all optional. Never create a file just to discover sources. With no specified source, use the code, tests and these principles. Distinguish observations from inferences and state any consequential gaps.
- If a selected source is unavailable, report the gap. Continue independent work without inventing a replacement, citation or bank alias.

**Verify only the selected references.**

- **Markdown or URL** — Read the relevant section and linked definitions. Cite the actual path or URL, heading and revision where relevant. Follow incoming references to assess impact.
- **Knowledge bank** — For a selected `kb` source, use its documented search and read operations. Verify the actual rule and cite the bank and node ID.
  - When a project provides tiered references, start with concise principle banks for day-to-day coding and review rules, consult the software concerns bank and project concerns document for enduring boundaries, and open full books or specifications only when deeper rationale is needed.
  - Use the designated software concerns bank as the source of enduring constraints and their rationale. Check dependents and freshness where supported, and verify the rule against current code and tests. For these concerns, `decision.md` may point to the bank under `Kaynaklar`. Keep rule text, enforcement choices and evidence out of the decision summary.
