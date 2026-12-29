---
name: errors-clean
description: Perform a read-only error handling, exception boundary and null/absence safety audit (Clean Code Ch. 7) backed by verified primary-source citations. Distinct from clean-code-coding, which implements fixes, and from clean-code-cited-review, which runs a broad critique. Use directly or from an orchestrator or reviewer when auditing failure boundaries, extracted try/catch handling, Special Case modeling or null/absence safety.
---

# Error handling & null safety Clean Code audit

Audit the requested diff, module or design strictly through the **error handling and null/absence safety** lens (Clean Code Ch. 7) with verified primary-source citations. Focus on how failures and missing values cross boundaries, preserve context and avoid corrupting caller logic.

## Focused audit questions

- **Error boundaries & separation:** Are happy paths separated from recovery logic—with non-trivial `try/catch` blocks extracted into dedicated functions—and are errors handled where a meaningful decision is possible instead of swallowed or prematurely caught?
- **Domain vs infrastructure failures:** Are domain rejections clearly distinguished from dependency/infrastructure failures via error types or stable codes rather than display-text parsing?
- **Actionable, safe context:** Does each failure preserve its cause, failed operation and safe diagnostic context without leaking sensitive details?
- **Partial writes & cleanup:** Are multi-step writes atomic or reconcilable, and is resource acquisition paired with scoped cleanup on every exit path (including cancellation and cleanup failures)?
- **Null & absence semantics:** Are missing required values rejected at entry, do callers avoid passing `null` across function or constructor boundaries, are valid absences modeled explicitly (including Special Case objects where callers would otherwise repeat absence checks, and distinguishing omitted vs explicit `null` when meaningful), and are empty collections distinguishable from failed/unavailable lookups?
- **Scope focus:** Skip unrelated naming, SOLID or style findings unless they obscure failure paths or hide missing-value states.

### Error handling

- Follow the project's exception or error conventions. Keep recovery separate from the successful path. Handle a failure where a meaningful response is possible. Otherwise propagate it with its cause.
- **Extract `try/catch` blocks & error handling is one thing** (Clean Code Ch. 3, pp. 46–47; Ch. 7, pp. 104–109): error handling is one job, so a function that handles errors does nothing else. Start with `try` and end with `catch`/`finally` — no mixed setup statements before `try`, no trailing logic after `catch`/`finally`, and no mutable control-flow flags threaded across `try`/`catch`/`finally`. Extract the happy-path body (and non-trivial recovery) into named helpers.
- Distinguish a domain rejection from an infrastructure failure. Translate dependency errors at the adapter when callers need a stable contract. Preserve the distinction with error types or stable codes that callers can use. Never classify failures by parsing display text.
- Include the failed operation and safe context. Keep sensitive details out of public errors.
- For a multi-step write, commit related changes together where possible. If an external effect cannot roll back, record enough to reconcile it before retrying. Keep the original failure visible if cleanup also fails.
- For scoped resource cleanup, ownership transfer, cancellation disposal, and bounded resource growth, follow the `lifecycle` risk trace rather than maintaining a separate cleanup checklist here.

### Missing values and null safety

- Decide whether each input is required or optional. Reject missing required values at entry. Represent valid absence explicitly using the language's conventions so callers can handle it once.
- **Special Case Pattern** (Clean Code Ch. 7, pp. 109–110): when missing or exceptional state represents a valid normal flow, return or configure a Special Case object that encapsulates default behavior so callers avoid repetitive missing-value branches.
- **Don't pass `null`** (Clean Code Ch. 7, pp. 111–112): never pass `null` as a mode selector or sentinel into internal methods. Use distinct operations, explicit optional types, or valid defaults instead.
- Distinguish an omitted field from an explicit `null` when the contract assigns different meanings. For example, an update can leave an omitted nickname unchanged and clear it on `null`.
- Return an empty collection for a successful search with no matches. Keep an unavailable result or a failed search distinguishable from zero matches.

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
