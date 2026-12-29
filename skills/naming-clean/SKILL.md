---
name: naming-clean
description: Perform a read-only meaningful-names and small-focused-functions audit (Clean Code Ch. 2–3) backed by verified primary-source citations. Distinct from clean-code-formatting, which edits code layout, and from clean-code-cited-review, which runs a broad critique. Use directly or from an orchestrator or reviewer when auditing identifiers, function boundaries, abstraction levels, side effects or parameter design.
---

# Naming & functions Clean Code audit

Audit the requested diff, file(s) or design strictly through the **meaningful names and small focused functions** lens (Clean Code Ch. 2–3) with verified primary-source citations. Keep every finding tied to reader comprehension, searchability or contract surprise.

## Focused audit questions

- **Intention-revealing names:** Do names explain why an entity exists, what it represents and how it is used—without relying on comments, mental mapping or encoded noise?
- **Searchable & meaningfully distinct:** Are important constants and concepts searchable by name, and do nearby identifiers clearly distinguish different meanings instead of using vague suffixes or synonyms?
- **Consistent team vocabulary:** Is one domain term used consistently for one concept across modules, types and functions (no drifting synonyms for the same concept or overloaded terms for different ones)?
- **Single level of abstraction & size:** Does each function do one cohesive thing at a consistent level of abstraction so callers can read it top-down without jumping between policy and low-level mechanics?
- **Hidden side effects & command-query separation:** Do function names hide state mutations, I/O or global effects, or mix returning queried state with mutating it?
- **Parameter lists:** Are parameter lists short and clear, avoiding confusing adjacent arguments of the same type or flag arguments that split a function into two unrelated behaviors?
- **Scope focus:** Stay on names, function boundaries, abstraction levels, side effects and parameter design; defer unrelated concurrency, error-handling or test-suite critiques unless they directly cause a naming/contract lie.

### Names and responsibilities

- Use intention-revealing, pronounceable, searchable names rooted in domain vocabulary and meaningful units (Clean Code Ch. 2, pp. 18–23; Ch. 17 `N1–N7`). Prefer `timeoutSeconds` to `timeout` when the unit would be ambiguous. Avoid cute jokes, mental mapping, and gratuitous context — let the owning type carry its share, as in `customer.address` (Ch. 2, pp. 25–30).
- Name types with noun phrases and flag vague grab-bag names (`Manager`, `Processor`, `Data`, `Info`, `Helper`, `Utils`). Name operations with verb phrases, and predicates with `is`, `has`, or `can` (Ch. 2, p. 25). Name constants for their meaning, as in `MAX_DELIVERY_ATTEMPTS`.
- Match the name to the abstraction level (`N2`, p. 311) and disclose every side effect in the name (`G20`/`N7`, pp. 44, 297, 312–313). For example, `sendInvoices(pendingInvoices)` explains what changes.
- Keep each function focused on one responsibility at a single level of abstraction (`G34`, pp. 36–37, 304–306). Extract a helper when it names a useful concept; find the owner before adding another branch for the same alternatives; share behavior that changes for the same reason while keeping independent concepts separate.
- Express required temporal ordering physically in types, return values, or arguments so callers cannot invoke steps out of order (`G31`, pp. 302–303).
- Do not thread mutable local control-flow flags (for example, `boolean persisted = false` or `boolean paused = false`) across `try`/`catch`/`finally` blocks. Restructure into outcome-bearing helpers, early returns, or explicit branches.
- Prefer positive, encapsulated conditionals (`G28`/`G29`, pp. 301–302). Name complex predicates such as `isEligibleForDiscount(order)` and inspect every `!` condition — especially `if (!flag) ... else ...` and repeated lone `if (!flag)` checks.
- Delete dead functions, branches, and unused parameters (`F4`, p. 288).

### Inputs and effects

- Keep parameter lists short (`F1`, pp. 40, 43, 288): prefer zero arguments for operations on owned state, one for a transformation, and two for a natural pair. Reconsider the design at three inputs; group related values (such as a circle's center point separate from its radius) and avoid unrelated bundles or hidden globals.
- Ban flag and selector arguments (`F3`/`G15`, pp. 41, 288, 294–295): do not pass `boolean`, `enum`, or `int` parameters that branch into distinct behaviors inside the function. Split into separate named operations or polymorphic dispatch — never excuse a selector flag as "clear enough" or "unambiguous". Exclude pure stored values and setters (such as `setEnabled(boolean)` or value objects) that store the value rather than selecting a branch.
- Ban output arguments (`F2`, pp. 41, 45, 288). Return transformation results directly instead of mutating an input parameter; if an operation must mutate state, mutate its owning object.
- Enforce strict Command–Query Separation (Ch. 3, pp. 45–46): a function either mutates state / performs I/O or answers a query, never both. Flag every non-`void` mutating or I/O method regardless of its name. Narrowly allow explicit atomic CAS, queue, or terminal-state transitions (such as `compareAndSet` or `poll`) where returning the outcome prevents a TOCTOU race and is part of the contract.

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
