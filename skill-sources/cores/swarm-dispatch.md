---
name: swarm-dispatch-core
description: Language-neutral parallel delegation rules for lean swarm or sub-agent teams.
---

## Delegate parallel work cleanly

1. **Size a lean team** — Split work only into genuinely independent pieces that benefit from running concurrently. Avoid spawning redundant agents for tightly coupled or trivial steps.
2. **Assign disjoint file ownership** — Give every author an explicit, non-overlapping write scope. Use `workspace: "share"` for concurrent authors that edit or build at the same time; keep `inherit` for readers and verifiers.
3. **Dispatch self-contained English briefs** — Follow the brief contract below. Include inline rationale, explicit read/write scopes, verification commands and delivery boundaries. Validate briefs with the project's brief validator when available.
4. **Respect model choice** — Use the model requested by the user. Otherwise inherit the coordinator's model.
5. **Pair authors with read-only verification** — Assign an independent read-only verifier to check outputs against acceptance criteria and contracts. For `4+` files or multi-concern reviews, partition read-only inspection across the relevant focused single-responsibility review skills (`naming-clean`, `smells-clean`, `errors-clean`, `solid-clean`, `demeter-clean`, `concurrency-clean`, `first-clean`, `constraints-clean`) instead of overloading one monolithic reviewer, slicing any configured deterministic sensor or check output to each matching lens before sign-off. When a verifier finds an issue, the author fixes it.
6. **Integrate and verify** — Merge verified commits cleanly one piece at a time, inspect the combined diff and run the repository's full checks on the integrated tree before finishing.

- **Hard stop:** Never let two authors edit the same file. Never push remotely unless explicitly authorized by the user or repository policy.
