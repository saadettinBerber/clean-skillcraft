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

### Diagnose production code smells

Use these signals to investigate checklist findings. Trace an affected caller or change to establish the cost. Recommend the smallest repair that preserves the contract. Leave untouched code alone when the signal has no concrete consequence — this never excuses inherited flagged control flow or structural lies in touched or split code.

| Smell | Signal and risk | Possible repair |
|---|---|---|
| Long Method | Pricing, persistence and notification share one routine. Their order and failure paths are hard to see. | Extract named steps. Keep their order, transaction scope and failure handling visible. |
| Large Class | Separate groups of methods use disjoint fields. Readers must track unrelated state. | Extract a cohesive group with its state and delegate through the existing interface. |
| Feature Envy | A caller reads several account fields to decide eligibility. Changes to account rules can bypass that caller. | Move the decision to the owner of the rule and ask for the result. |
| Data Clumps | Start and end dates travel together across several signatures. Callers can swap them. | Pass a named date range internally. Preserve the accepted endpoints and public signatures. |
| Primitive Obsession | Amounts in different units share a numeric type. Adding them can silently mix units. | Carry the unit in a domain value and preserve conversions at the boundary. |
| Shotgun Surgery | One change to a discount rule requires edits in several modules. Missing a site yields conflicting totals. | Bring the shared decision under one owner and route each entry point through it. |
| Divergent Change | Tax policy and file format changes both edit one class. Each change risks the other concern. | Separate calculation from serialization behind the existing entry point. |
| Message Chains | A caller walks through order, customer and address to get a region. Changing that structure breaks the caller. | Ask for the needed region at a stable boundary. Preserve how missing data is handled. |
| Speculative Generality | An unused extension hook forces every caller to configure a single implementation. | Inline the concrete path after checking registration, configuration and public extension contracts. |
| Temporary Field | A field is meaningful only during one calculation. A later call can observe stale state. | Move it into a local variable or a per-call calculation object. |
| Mutable Control-Flow Flag | A local boolean flag is mutated inside `try`/`catch` and branched on in `finally`, or a selector flag chooses distinct behaviors (`F3`/`G15`). Flow and failure paths become hidden. | Replace with outcome-bearing helpers, early returns, explicit branches, or distinct named operations. |
| Hidden Temporal Coupling | Methods must be called in an undocumented sequence, so reordering them silently corrupts state (`G31`, pp. 302–303). | Express the order physically by passing each step's result into the next operation or enforcing state transitions. |
| Commented-Out Code | Disabled statements remain in comments (`C5`, pp. 68–69, 287). Readers waste time guessing whether the code is still needed. | Delete it; rely on version control for history and keep only active runnable documentation examples. |
| Dead Code | A branch appears unreachable and obscures supported cases. | Check callers, configuration, dynamic dispatch and public use before removing a proven unused path. |
| Duplicated Code | Import and edit repeat the same validation. Fixes can leave the two paths inconsistent. | Confirm both enforce the same rule, then extract that rule and retain each path's error reporting. |

### Assess control flow and complexity

Use the project's configured tools and thresholds where available. Without a configured limit, describe the difficult path and its impact. Do not invent a cutoff.

- **Cyclomatic complexity** reflects independent control-flow paths. Trace branches, loops and compound conditions. Check which alternatives the tests distinguish. Consolidate repeated decisions without changing short-circuit evaluation or side effects.
- **Cognitive complexity** estimates how hard the flow is to follow. Look for deep nesting, abrupt changes of direction and conditions that mix business rules with low-level details. Name a predicate or use a guard clause when it makes the main path easier to follow.
- **Anti-Goodhart & Threshold-Compression Trap** (Clean Code Ch. 10, pp. 136–141): passing a numeric line, statement, or length ceiling never clears flag/selector arguments, CQS violations, or mutable control-flow flags. Inspect any class sitting near a configured cap (roughly 85–100% of the limit) for boolean-flag compression or disjoint field clusters, and ask whether it represents one cohesive actor or hides a collaborator waiting to be extracted.

For example, flattening nested checks into early returns can reduce nesting while leaving the same decisions in place. Recheck error precedence, cleanup and observable effects. If reporting a metric change, compare the same tool, settings and scope, including extracted helpers. Explain what became easier to understand.

# Clean Code cited review

Evaluate the requested diff, file(s) or design as a read-only Clean Code critic. Ground every non-trivial finding in verified primary-source citations.

## Write for the next reader

Make the code’s purpose, behavior and boundaries understandable from its structure. Apply these principles within the requested role. A review reports evidence and recommendations without changing files.

- Use names that reveal intent and domain meaning.
- Give each part a clear responsibility.
- Make data flow, dependencies and side effects easy to follow.
- Keep interfaces focused and contracts consistent. Separate business rules from infrastructure.
- Add structure only when it clarifies a real need.

## Enforce constraints through software

For each important constraint, ask what prevents a caller who has never read the rule from breaking it, or what reliably exposes the violation. A comment, convention or written instruction alone cannot enforce a rule.

- Prefer a design that makes invalid states, calls or dependencies impossible through module boundaries, types or restricted construction.
- When validity depends on runtime data or shared state, enforce it at the boundary that owns the decision. Use an atomic operation or a storage constraint when concurrent writers can bypass a local check.
- Choose evidence that exercises the risk, such as a compiler diagnostic, an architecture check or a test of rejected input. Reuse effective guarantees. Add a new type or check only to close an identified gap.

## Project sources

---

**Apply Clean Code principles in every project. Let the user and the project identify the sources.**

- Use names that reveal intent, focused responsibilities and explicit boundaries. Keep related behavior together, dependencies visible and tests readable.
- When a scoped development or refactor brief limits access, use only its supplied rules, evidence and any read-only sources it explicitly lists. Otherwise resolve each topic independently from the current conversation, applicable `AGENTS.md` and the project's decision file (explicit path from the prompt or `AGENTS.md`, otherwise an existing decision file, defaulting to `docs/decision.md` only when creating a new file). Respect explicit task choices and the scope of project rules. Ask about an unresolved conflict only if it affects the decision.
- A decision file, external reference and knowledge bank are all optional. Never create a file just to discover sources. With no specified source, use the code, tests and these principles. Distinguish observations from inferences and state any consequential gaps.
- If a selected source is unavailable, report the gap. Continue independent work without inventing a replacement, citation or bank alias.

**Verify only the selected references.**

- **Enduring software concerns (any store)** — Treat the project's software-concerns store (Markdown, ADR, wiki, knowledge bank or custom store) as read-only by default during normal tasks: report staleness or code contradictions without editing it. Only authorized maintenance updates the store, and every add, update or remove must pass four checks: (1) code and test alignment (remove or update orphaned references on delete/rename), (2) link, dependency and index integrity (no broken links, missing nodes or dangling references; index kept in sync), (3) conflict and duplication check against existing concerns, and (4) any configured validator or rebuild step without hand-editing generated views.
- **Markdown, ADR, wiki or URL** — Read the relevant section and linked definitions. Cite the actual path or URL, heading and revision where relevant. Follow incoming references to assess impact.
- **Knowledge bank** — For a selected `kb` source, verify the actual registered `<bank>` name in the host environment or repository; never invent or guess bank aliases.
  - Use the exact read and impact commands: `kb <bank> top --json`, `search "<text>" --json`, `list --json`, `show <id> --full --json` (`--full` is required to read the rule text, not just metadata), `depends-on <id> --json`, `dependents <id> --json` (repeat for transitive impact), `stale --json` and `missing --json`. Parse stdout JSON, and set `KB_NO_UPDATE_CHECK=1` if stderr update notices interfere.
  - Follow the three-tier split: (1) concise principle bank for day-to-day Clean Code, SOLID, naming, LoD, test and refactoring rules; (2) project software-concerns bank (paired with its in-repo Markdown `index.md` when present) for enduring domain rules, cross-module contracts and concurrency or lifecycle invariants — map the four-point gate to `kb`: run `kb <bank> stale --json` and `show <id> --full --json` against current code and tests (1), check `missing --json`, `depends-on <id> --json` and `dependents <id> --json` plus index sync (2), check `search "<text>" --json` for conflicts/duplication (3), and regenerate via `kb <bank> render` without hand-editing `html/` (4); cite `<bank>/<id>`; (3) full books or specifications only when deeper rationale is needed.
  - Keep normal tasks read-only: report `stale` nodes or code contradictions without editing the bank, and never edit generated `html/`. Authorized bank maintenance follows the bank's maintenance rules and regenerates with `kb <bank> render`.
  - For enduring software concerns, the project's decision file (explicit path from the prompt or `AGENTS.md`, otherwise an existing decision file, defaulting to `docs/decision.md` only when creating a new file) may point to the bank under `Kaynaklar`. Keep rule text, enforcement choices and evidence out of the decision summary.

## Verify every citation

- Read the full rule text before citing a knowledge-bank node (`kb <bank> show <id> --full --json`) using only verified registered bank aliases discovered from the host environment or applicable `AGENTS.md`.
- When shorthand rule codes return zero hits in search, fall back to concept terms or page-number search before concluding a rule is absent.
- Cite primary book chapter and page references only when directly verified from the selected source.
- Never invent citations, rule IDs, page numbers, quotes or bank aliases. If a claim cannot be verified against a selected source, label it explicitly as `unverified` and state what is missing.

## Report and hard stop

Present prioritized findings (severity, exact location, observed issue, verified citation or `unverified` label, impact and concrete recommendation), followed by scope checked and any source gaps.

- **Hard stop:** This is a strictly read-only review. Stop after reporting findings and recommendations without editing files, mutating Git state or launching write agents.
