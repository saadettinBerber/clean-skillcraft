---
name: concurrency-clean
description: Perform a read-only concurrency safety, synchronization and lifecycle risk audit (Clean Code Ch. 13) backed by verified primary-source citations. Distinct from clean-code-coding, which implements fixes, and from clean-code-cited-review, which runs a broad critique. Use directly or from an orchestrator or reviewer when auditing shared mutable state, synchronization, atomicity, cancellation or resource lifecycles.
---

# Concurrency & lifecycle Clean Code audit

Audit the requested diff, module or design strictly through the **concurrency safety and lifecycle risk** lens (Clean Code Ch. 13) with verified primary-source citations. Trace every credible overlapping execution path and resource lifetime from acquisition to final release.

## Focused audit questions

- **Shared mutable ownership:** Which mutable resources are shared across threads, tasks or processes, and who owns synchronization or immutability guarantees?
- **Check-then-act & atomicity:** Can two concurrent callers pass the same guard, lose an update or observe partial state—and is a process-local lock erroneously protecting cross-process state?
- **Locking & deadlock risk:** Are critical sections minimal, acquired in a consistent order, and free from external I/O or unknown callbacks while holding locks?
- **Background work & cancellation:** Does every spawned task/worker have a clear owner that observes failures, propagates cancellation and awaits completion before releasing shared state?
- **Lifecycle & resource bounds:** Where can partial failure leave inconsistent data, or where can queues, memory, handles or disk usage grow unbounded under load?
- **Scope focus:** Focus strictly on concurrency, atomicity, partial failure, integrity, resource growth and disposal; skip unrelated naming or formatting findings.

### Concurrency and thread safety

- **Separate concurrency from domain logic (SRP — Clean Code, Ch. 13, p. 181; Appendix A, pp. 319–321)** — Keep thread management, locks, and scheduling separate from pure domain rules so each can evolve and be tested independently.
- **Limit shared data and scope (Clean Code, Ch. 13, pp. 181–182, 185)** — Identify who owns each mutable resource and which readers and writers share it. Prefer immutable snapshots, data copies over shared mutation, and thread partitioning so threads operate on independent subsets of state.
- **Prevent check-then-act races and know your library (Clean Code, Ch. 13, pp. 182–183; Appendix A, pp. 326–329)** — Make a check and its update atomic (for example, conditional writes or compare-and-set atomics); a process-local lock cannot protect against writers in other processes. Prefer proven thread-safe collections, executors, and non-blocking atomics, and watch for non-thread-safe library types shared across threads.
- **Keep critical sections small and prevent liveness failures (Clean Code, Ch. 13, p. 185; Appendix A, pp. 333–339)** — Keep synchronized sections minimal. Acquire multiple locks in a consistent global order to break circular wait and prevent deadlocks; avoid waiting on external I/O or invoking foreign callbacks while holding a lock. Guard against **starvation** (unfair scheduling or long-held locks blocking waiting threads) and **livelock** (threads repeatedly yielding or retrying without making progress).
- **Design bounded shutdown early (Clean Code, Ch. 13, pp. 183–186)** — Model classic execution patterns (producer–consumer, readers–writers, dining philosophers) explicitly. Give background work an owner that observes failures, enforces bounded shutdown timeouts, terminates producer–consumer loops cleanly (never leaving threads blocked on a signal that will not arrive), and waits for completion before releasing shared resources.
- **Test concurrent code thoroughly (Clean Code, Ch. 13, pp. 186–191; Appendix A, pp. 339–342)** — Treat spurious failures as candidate concurrency bugs; never dismiss a failure as a one-off because a rerun passed. Make non-threaded code work first, then make threaded code pluggable and tunable (thread counts, collaborator speeds, real vs double collaborators, iteration counts). Run with more threads than processor cores and across target environments or stress runs to force context switches, and instrument or jitter execution when diagnosing rare interleavings.

## Trace the risks of a change

Within the assigned role, follow the affected operation from acquisition through its last visible effect. Select only credible risks. For each, identify what must stay true, who protects it and what evidence would reveal a regression.

| Risk | Question |
|---|---|
| Partial failure | If step two fails after step one commits, which effects remain? What makes rollback, compensation or a retry safe, even if recovery itself fails? |
| Concurrent access | Can two callers pass the same check, lose an update or observe incomplete state? Where does the operation become atomic? |
| Data integrity | Do imports, updates and recovery preserve the same relationships and values? What prevents a partial write from replacing valid data? |
| Resource growth | What grows with input size, elapsed time or repeated work? What bounds the queue, retained memory, open handles or disk usage under load? |
| Ownership and disposal | Who owns each acquired resource, when does ownership transfer and who releases it exactly once on success, failure or cancellation? Can another caller still be using it? |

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
