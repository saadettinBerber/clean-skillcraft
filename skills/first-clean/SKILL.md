---
name: first-clean
description: Perform a read-only FIRST test audit (Fast, Independent, Repeatable, Self-Validating, Timely — Clean Code Ch. 9) backed by verified primary-source citations. Distinct from clean-code-tests and clean-code-test-refactoring, which write or edit tests, and from clean-code-cited-review, which runs a broad critique. Use directly or from an orchestrator or reviewer when auditing test reliability, isolation, speed, assertion clarity or timeliness.
---

# FIRST Clean Code audit

Audit the requested test suite, diff or test design strictly through the **FIRST** lens (Clean Code Ch. 9) with verified primary-source citations. Stay on test reliability, isolation, speed, assertion clarity and timeliness; defer unrelated production-code findings unless they directly prevent FIRST compliance.

## Focused audit questions

- **Fast:** Does each test run at the fastest boundary capable of exposing its defect, without unnecessary I/O, sleeps or heavy wiring when a narrower seam works?
- **Independent:** Can every test run alone or in parallel in any order without shared mutable state, fixed ports/paths or leftover artifacts on failure?
- **Repeatable:** Are time, randomness, working directory, line endings, locale, time zone, environment variables and external inputs isolated so results match across supported environments?
- **Self-Validating:** Does each test assert an independently derived outcome with a failure message naming scenario, input, expected and actual values rather than requiring manual log inspection?
- **Timely:** For new or changed behavior, is there clear evidence of a pre-change failing test (or documented boundary gap), and do existing tests clearly protect observable behavior?
- **Scope focus:** Skip pure naming, formatting or production architecture critiques that do not affect FIRST properties; mention them briefly as out-of-scope follow-ups if material.

## FIRST for behavior tests

| Principle | How to apply it |
|---|---|
| Fast | Use the fastest boundary that can expose the defect. Keep slower integration suites independently runnable. Keep real wiring where it is the behavior under test. |
| Independent | Give each test its own mutable state and resources. Clean up even on failure. Check that it works alone and alongside other tests in any order. |
| Repeatable | The same inputs must give the same result across supported environments unless the contract specifies a difference. Control time, randomness and external data. Synchronize on observable events. Investigate intermittent failures even when a retry passes. |
| Self-Validating | Assert the observable result against an independently derived expectation. A failure should identify the scenario, relevant input, expected value and actual outcome without manual inspection of logs. |
| Timely | For new behavior or a fix, prove the intended failure on the unchanged base before combining the implementation. For existing passing tests, identify the behavior they protect and preserve that evidence through refactoring. |

### Check environment assumptions

---

**Identify what could change the result on another machine.**

- **Control incidental inputs**

  - When a test needs files, give it a temporary directory. Build paths with the platform's path API. Check for assumptions about the working directory, file system case sensitivity, directory order and line endings.

  - Supply the home directory, environment variables, locale, time zone and encoding the scenario needs. Isolate changes from parallel tests. Never depend on a developer's personal settings, credentials or undeclared tools.

  - Declare required tools and services for integration tests. Keep these suites independently runnable with isolated resources.

- **Test intentional differences**

  - Keep shared behavior covered on every supported operating system. Isolate platform-specific cases and give each an explicit expected result. Never change the expectation to match the host's observed output.

  - For example, test home discovery in a child process with a temporary home. Set the variable the platform contract specifies. Check the resulting path against the temporary directory.

  - Vary a relevant setting or run the affected platform case where available. Report what ran, what was skipped and why. A local pass establishes only the conditions exercised.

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
