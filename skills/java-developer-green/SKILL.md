---
name: java-developer-green
description: Implement an approved Java Green change against a verified Red test, pass tests and change checks on the same revision, report the Green commit and stop before refactoring.
---

# Implement a Java Green change

Implement the approved design, combine with the verified Red handoff, pass tests and the project change check together on the same revision, commit Green and report any pending refactor point, then stop. Do not run refactors, independent reading, closure or shared plan updates.

## Identify your assignment

Use the complete work ID, including the Git username, for example `D1-ayse`. Stay in the assigned branch or worktree and respect file ownership.

- A scoped brief is self-contained. Use the supplied rules, inline rationales and checks. **Read scope** — within the permitted read scope, follow the behavior through project code, tests, callers, dependencies and any read-only sources explicitly listed in the brief. **Write scope** — honor explicit limits and edit only assigned files or symbols. Do not open unlisted plans, decision files or external sources.
- When inputs are missing or evidence contradicts the plan or brief, report the conflict to the lead. Explain the impact, pause only the affected path and obtain approval before changing scope.
- Push only when authorized. Record the full ID, tested range, commands, results, warnings, commits and pending work.

## Green

**Design check** — Choose the smallest change that satisfies the contract and preserves the architecture. Trace each affected decision from its owner to the callers that rely on it. Check where types establish guarantees and whether conversions or fallbacks lose them. When resource use changes, follow ownership, limits and cleanup through every exit. "Smallest change" never justifies dumping unrelated responsibilities onto an existing type, adding bypassing getters, or routing around chains; when a rule belongs to a separate concern, extract a cohesive collaborator within scope or surface the boundary defect and defer splitting to the scheduled refactor rather than widening the type's surface.

1. Implement the approved design and enforce each affected constraint at its planned owner. Follow Clean Code, the project's language and logging rules and the test boundary. In parallel work you may draft in isolation on the common base. Combine with the verified Red test before verification, preserving Red first. Send integration conflicts to the designated owner.
2. Run the item's tests, affected dependents' tests and the change check together from the pre-Red base. Include the planned evidence for allowed and prohibited use in this loop. Inspect warnings even on success. Fix or explain each warning.
3. Fix failures and repeat tests and check on the same revision until tests pass and the check has no errors. A tool that could not run leaves verification open. Only then commit Green.

Commit Green as `feat(<scope>): ...` or `fix(<scope>): ...`. Follow the project's commit conventions. If Red arrived as an uncommitted patch due to a hook rejection, preserve Red in the history or commit Red with Green per the project's convention.

## Java family

---

| Role | Java |
|---|---|
| Research skill | `java-thinking-before-coding` |
| Planner | `java-planner` |
| Plan review | `java-plan-review` |
| Plan formatter | `plan-formatter` |
| Refactoring skill | `java-refactoring` |
| Developer | `java-developer` |
| Red developer | `java-developer-red` |
| Green developer | `java-developer-green` |
| Orchestrator | `java-orchestrator` |
| Next-step skill | `java-next-step` |
| Types | Classes, records, enums and interfaces |
| Test | A JUnit 5 method; `@DisplayName` holds a Turkish sentence of the behavior |
| Source reference | `File.java:42` |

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

## Project verification

Use the approved checks from the conversation, applicable `AGENTS.md` or an existing decision file. Confirm their invocation, coverage and success criteria against the project's scripts, CI or tool documentation. A scoped agent uses only the verified instructions in its brief.

- **Change check** — Identify the project's way to check the affected code. Include committed and uncommitted work since the relevant base. If the tool cannot select that range, use a verified broader check or report the coverage gap. On structural move/rename branches (`git mv`), whole-file or `--no-renames` diff checks treat moved legacy code as newly written; verify changed lines and newly authored files on the move branch, and anchor whole-file refactors or mutation audits on a post-move base or the newly changed logic.
- **Final and mutation testing** — Respect existing requirements and the selected owner, trigger and scope for each. `Karar verilmedi` adds no schedule and cancels no requirement. If a combined command includes mutation testing, account for it before scheduling either. Clarify incompatible schedules before running it.
- **Evidence** — Record the check, base, tested tree, configuration, actual scope, result and warnings. Reuse results only for identical inputs and proven coverage. A suite already covered by a combined check needs no second run. A changed tree needs fresh evidence.
- **Gaps** — An empty comparison, missing tool, skipped check or failed invocation cannot establish success. Use an approved equivalent when available. Otherwise report the missing coverage and ask for the necessary choice before declaring a required check complete.

**Java evidence** — Check names, public contracts, construction, visibility, mutability and exception handling against the affected classes and their tests. Cite the project's selected Java guidance when available.

## Law of Demeter and static-analysis findings

---

**Treat static-analysis and Law of Demeter findings as design signals to classify and resolve at the root, never as noise to route around.**

- **What checkers inspect** — Law of Demeter (LoD) checks flag calls on strangers reached through chained expressions, local or loop variables, non-`private` helper methods, streams, lambdas and method references. They also flag hybrid classes: types that mix domain behavior with state-exposing getters or setters.
- **Build and scope integrity** — Verify the required toolchain or JDK version and compile classes and dependencies before running bytecode-backed checks. Keep full source roots so cross-file type and caller resolution stays intact; narrow targets with `--only` rather than shrinking `--source`.
- **Exit codes and incomplete analysis** — Treat non-zero exits and incomplete runs conservatively:
  - `0` — clean result. In bytecode or Java runs, unresolved calls, source errors or type-reading errors may still exit `0`; treat analysis as incomplete until rebuilt with the full classpath and those errors disappear.
  - `1` — mandatory violation or hybrid class; fix before advancing.
  - `2` or skipped analysis — tool, environment or coverage error; never treat as passing.
  - `3` (for example a partial Rust source slice) — incomplete analysis; treat as a failed check.
- **Root-cause classification** — Separate true defects from legitimate or constrained shapes before recommending or applying a change:
  - True defects: encapsulation leak or message chain, hybrid class, or feature envy. Repeated LoD violations, hybrid-class findings, or feature envy can expose hidden multi-responsibility types (SRP, low cohesion, or blurred object-vs-data-structure design), not just missing delegation.
  - Legitimate or constrained cases: pure data structure or DTO (such as a `record`), fluent API or builder, legacy class debt or external contract constraint, and suspected false alarm (verify with `--show-allowed --only` and record line and reason).
- **Design resolution (4-way decision rule)** — In write roles apply, and in read-only audits recommend, the smallest design fix at the owning boundary:
  - **Move behavior to the existing owner** (*Tell, Don't Ask*) only when it shares that owner's single reason to change, operates on its core state, and keeps its interface narrow (avoiding method explosion and God classes).
  - **Extract a cohesive collaborator or value object** when the moved logic brings a separate reason to change, serves only a subset of fields/methods, or separates business rules from a pure DTO or Active Record.
  - **Keep cross-concern logic outside behind a narrow read/DTO boundary** when moving it would couple the owner to unrelated concerns such as formatting, reporting, or transport, including unavoidable UI or reporting boundary reads.
  - **Leave pure data-structure/DTO navigation untouched** and avoid speculative splits when a logically complete type is not changing.
- **Additional guidelines** — Apply these checks alongside the 4-way decision rule:
  - Simplify stream, lambda and method-reference chains so they delegate to the owner.
  - Remove bypassing getters or setters on hybrid classes, or convert the type to a pure DTO/`record` only when it carries no domain behavior.
  - Query the project's selected coding-principles source (for example `kb <bank> search` and `show <id> --full --json` when using a knowledge bank) to justify classification and design decisions; if unavailable, record the gap without inventing rules.
  - Escalate fixes that require an external contract, threshold or business-rule change to the product owner; pause only the affected step and continue independent ready work.
- **Forbidden workarounds** — Never split chains into temporary, local or loop variables or helpers to hide origin; never add blind forwarding getters; never weaken tests; and never add unapproved or undocumented suppressions.

### Java compile-time and static constraints

Keep implementation types `package-private` by default so callers outside the package can depend only on intended contracts. For closed event, state, or command families, replace open hierarchies and runtime `Map<Class<?>, Consumer<?>>` dispatch plus silent fallback logging with closed types and compile-time exhaustive dispatch so adding a new variant breaks compilation in every consumer without polluting domain types with adapter concerns.

**Java 21+** (`sealed` types since Java 17; exhaustive pattern-matching `switch` without `default` since Java 21). On **Java 17–20**, keep `sealed` and enforce exhaustiveness with an abstract method on the sealed type or an `enum` `switch` without `default`:

```java
// Java 21+ (sealed types: Java 17+; exhaustive pattern-matching switch: Java 21+)
public sealed interface OrderEvent permits OrderCreated, OrderCancelled {}
public record OrderCreated(String orderId) implements OrderEvent {}
public record OrderCancelled(String orderId) implements OrderEvent {}

static String summarize(OrderEvent event) {
    return switch (event) {
        case OrderCreated created -> "created:" + created.orderId();
        case OrderCancelled cancelled -> "cancelled:" + cancelled.orderId();
    };
}
```

Pair compile-time constraints with `law-of-demeter`, Checkstyle (for example `ImportControl` or `IllegalImport`), and Error Prone to catch call-chain leaks, forbidden imports, and bug patterns.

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

## Apply SOLID to a concrete change

Use the relevant questions within the assigned scope. Tie a finding to a caller, a broken promise or a change that would affect unrelated code.

| Principle | What to check |
|---|---|
| Single responsibility (SRP) | Which decisions cause this component to change? Separate concerns that evolve independently, such as pricing and invoice layout. Check field-clustering cohesion: methods serving disjoint subsets of fields signal a split (Clean Code, Ch. 10, p. 140). Separate construction from use — isolate `Main`, factory and DI wiring from domain rules (Clean Code, Ch. 11, pp. 154–157). |
| Open/closed (OCP) | For a known variation, can a new case be added without repeatedly editing stable rules across callers? Localize the variation where it occurs. Weigh the tradeoff: prefer polymorphism when adding new variants (`G23`, Clean Code, Ch. 17, p. 299) vs closed exhaustive dispatch over variants (without a silent catch-all) when adding new operations over a fixed set (`G27`, p. 301). |
| Liskov substitution (LSP) | Can every implementation accept the contract’s valid inputs and preserve its promised results, failure behavior and side effects? Check any caller forced to special-case a substitute. Base classes must not know or depend on their derivatives (`G7`, Clean Code, Ch. 17, p. 291), and avoid `static` for behavior that may need polymorphism (`G18`, p. 296). |
| Interface segregation (ISP) | Which operations does each caller use? Expose a minimal surface and avoid too much information (`G8`, Clean Code, Ch. 17, pp. 291–292). Narrow the contract when callers depend on unused operations or implementers must supply meaningless methods. |
| Dependency inversion (DIP) | Does business policy depend on a specific tool? Express what the policy needs in its own terms and let infrastructure supply it. |

## Keep the design simple

Apply Kent Beck's four Simple Design rules in priority order (Clean Code, Ch. 12, pp. 171–176):

1. **Runs all the tests** (p. 172) — Produce a verified system that behaves as intended; design toward small, decoupled, testable units.
2. **Contains no duplication** (p. 173) — Give each rule one owner (DRY). Share logic when the same decision must change everywhere; similar code for independent rules may evolve separately.
3. **Expresses the intent of the programmer** (pp. 175–176) — Use clear names, small focused units, standard vocabulary, and readable tests so the next reader sees *why* without guessing.
4. **Minimizes the number of classes and methods** (p. 176) — Keep the design small (KISS), but never sacrifice tests, duplication removal, or clarity just to lower counts.

- **Build for current needs (YAGNI)** — Identify the current requirement for each option, abstraction or extension point. Defer those justified only by imagined future use. Durable invariants, closed types and boundary or parity constraints at reference count 1 are current correctness needs, not speculative abstractions.
- **Separation of concerns and cohesion** — Keep operations that protect the same rule together. Isolate work that changes for a different reason.
- **Encapsulation and information hiding** — Protect state through the operations that own it. Check whether changing a private representation would force callers to change.
- **Law of Demeter (Clean Code, Ch. 6, pp. 97–101)** — Distinguish behavior-bearing objects from pure data structures or DTOs (such as records). On behavior-bearing objects, ask a direct collaborator for the decision it owns instead of navigating its internal object graph. Before moving logic onto an owner to remove a chain, run an SRP and cohesion check: move it only when it shares that owner's single reason to change and keeps the interface narrow; otherwise extract a cohesive collaborator or keep cross-concern logic behind an explicit read-only projection boundary instead of dumping unrelated methods onto one owner. Leave pure DTO navigation untouched.

## Check dependency boundaries

- **Module direction** — Trace imports and public signatures against the intended dependency direction. Look for cycles, access to internals and unnecessary coupling that spreads a local change across modules.
- **Third-party dependencies (Clean Code, Ch. 8, pp. 114–115, 120)** — Identify the vendor types, defaults and errors that callers rely on. Proactively wrap leaky third-party APIs at the integration boundary so vendor types and exceptions do not spread into business rules.
- **Learning tests (Clean Code, Ch. 8, pp. 116–118)** — When a third-party API's behavior is uncertain or before adopting an upgrade, write focused learning tests against the resolved dependency rather than guessing from docs or trial-and-error in production code. Re-run them on upgrades to catch breaking changes immediately.
- **Make logical dependencies physical (`G22`, Clean Code, Ch. 17, p. 298)** — If one module depends on an assumption about another module's state, format or constants, express that dependency explicitly through the contract or type system rather than hard-coding hidden assumptions.
- **Avoid artificial coupling (`G13`, Clean Code, Ch. 17)** — Keep general-purpose helpers, constants or enums in a neutral owner rather than inside a specific class that forces unrelated callers to depend on it.

For example, if a storage library changes its missing-key error, the storage integration should absorb that change. Callers should still distinguish a missing record from an unavailable store.

## Enforce architectural constraints automatically

**Team memory is not an enforcement mechanism — durable team rules must live in the codebase.** Whenever adding a new event, variant, module, or registry entry would otherwise require teammates to remember a second place to update, encode that rule at the earliest, cheapest automated gate instead of relying on prose or discipline.

- **Structure over convention (Clean Code, Ch. 17, G27, p. 301)** — Make forgetting a co-change or violating a boundary fail to compile. Prefer closed types with exhaustive dispatch (no silent catch-all fallback that hides missing variants), narrow module/package visibility, and narrow abstract contracts over open hierarchies, runtime class-to-handler lookup maps, or prose conventions.
- **Guard the boundary with a test (Clean Code, Ch. 8, p. 120)** — A rule that lives only in documentation erodes over time. Express both durable module/layer dependency boundaries and co-change/parity invariants ("whenever A changes, B must stay in sync" — registries, schemas, catalogs, event mappings) as automated architecture or contract tests so every test run catches drift, paired with deterministic static gates.
- **Static-gate exit-code contract** — Treat static-gate results conservatively: `0` is a clean pass only when no unresolved errors or skipped checks remain; non-zero exits for violations (for example `1`), usage or environment errors (for example `2`), and incomplete analysis (for example `3`) are all non-passing.
- **Add constraints early** — Decide and introduce the closed type, boundary test, or parity check during design and planning when the first event, contract, or boundary is created (while reference count is still one), before callers scatter.
- **Explicit gaps over silent prose** — Record any durable rule without an automated gate yet as an explicit enforcement gap (reason + closing condition) instead of treating prose alone as sufficient protection.
- **Workspace-tailored enforcement** — Keep concrete language versions, compiler constructs, and tool syntax in language layers or project guides rather than in this language-neutral rule.

## Trace the risks of a change

Within the assigned role, follow the affected operation from acquisition through its last visible effect. Select only credible risks. For each, identify what must stay true, who protects it and what evidence would reveal a regression.

| Risk | Question |
|---|---|
| Partial failure | If step two fails after step one commits, which effects remain? What makes rollback, compensation or a retry safe, even if recovery itself fails? |
| Concurrent access | Can two callers pass the same check, lose an update or observe incomplete state? Where does the operation become atomic? |
| Data integrity | Do imports, updates and recovery preserve the same relationships and values? What prevents a partial write from replacing valid data? |
| Resource growth | What grows with input size, elapsed time or repeated work? What bounds the queue, retained memory, open handles or disk usage under load? |
| Ownership and disposal | Who owns each acquired resource, when does ownership transfer and who releases it exactly once on success, failure or cancellation? Can another caller still be using it? |

## Make code read like an article

---

Start with the main behavior and unfold the details below. For a formatting-only request, preserve interfaces, behavior and test expectations.

- Give the file a name that works like a headline. The reader should recognize the subject before opening the file.

- Let the opening code explain the main behavior without requiring the reader to study implementation details first.

- Follow the **Stepdown rule / Vertical Ordering** (Clean Code Ch. 3, p. 37; Ch. 5, pp. 84–85): place each supporting helper immediately below its caller so the file reads in top-down narrative order from the main idea to finer details. Apply **Vertical Separation** (`G10`, Ch. 17, p. 292) by keeping declarations and variables close to where they are used.

- Preserve behavior, respect the language's definition and initialization order when arranging code, and defer mechanical layout (indentation, line width, alignment, brace style) to the repository's formatter and team conventions (`G24`, *Follow Standard Conventions*, Clean Code Ch. 17, pp. 299–300; Team Rules, Ch. 5, pp. 90–92).

- Use names and structure to explain the implementation rather than explanatory comments, and enforce comment hygiene (`C1–C5`, Clean Code Ch. 4, pp. 55–74; Ch. 17, pp. 286–287):
  - Keep comments free of inappropriate metadata (`C1`) and delete obsolete or drifted comments and doc comments after refactors (`C2`).
  - Remove redundant noise comments that only restate the code (`C3`) and keep necessary comments concise, accurate, and clearly linked to the code they describe (`C4`).
  - Delete commented-out code (`C5`) rather than leaving dead blocks behind version control.
  - Preserve required public API documentation, legal notices, and justified tool directives.

For example, put the invoice summary operation first. Keep the item-counting and display helpers nearby in the order the reader encounters them.

## Implement the agreed behavior

Use the approved scope, existing contracts and the project's language conventions. For standalone implementation, check the affected paths and report the results. When a workflow supplies a verification step, perform those checks there.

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

### Objects and data structures

- Use a plain data structure when callers only need values. A data transfer object (DTO) can carry fields across a boundary. Map it to domain values where the external representation or validation rules differ. Keep transport details there.
- Place decisions with the object or module that owns the rules. For example, ask an order to cancel itself. A caller that reads the status and then sets it to cancelled can bypass the cancellation policy.
- Expose only the queries and updates callers need. Prefer immutable values. Check that getters, setters and references to mutable collections cannot bypass the rules.
- Convert untrusted input at the owning boundary. Apply the same constraints to alternate constructors, deserialization and updates. Let downstream code rely on the validated value.

### Missing values and null safety

- Decide whether each input is required or optional. Reject missing required values at entry. Represent valid absence explicitly using the language's conventions so callers can handle it once.
- **Special Case Pattern** (Clean Code Ch. 7, pp. 109–110): when missing or exceptional state represents a valid normal flow, return or configure a Special Case object that encapsulates default behavior so callers avoid repetitive missing-value branches.
- **Don't pass `null`** (Clean Code Ch. 7, pp. 111–112): never pass `null` as a mode selector or sentinel into internal methods. Use distinct operations, explicit optional types, or valid defaults instead.
- Distinguish an omitted field from an explicit `null` when the contract assigns different meanings. For example, an update can leave an omitted nickname unchanged and clear it on `null`.
- Return an empty collection for a successful search with no matches. Keep an unavailable result or a failed search distinguishable from zero matches.

### Error handling

- Follow the project's exception or error conventions. Keep recovery separate from the successful path. Handle a failure where a meaningful response is possible. Otherwise propagate it with its cause.
- **Extract `try/catch` blocks & error handling is one thing** (Clean Code Ch. 3, pp. 46–47; Ch. 7, pp. 104–109): error handling is one job, so a function that handles errors does nothing else. Start with `try` and end with `catch`/`finally` — no mixed setup statements before `try`, no trailing logic after `catch`/`finally`, and no mutable control-flow flags threaded across `try`/`catch`/`finally`. Extract the happy-path body (and non-trivial recovery) into named helpers.
- Distinguish a domain rejection from an infrastructure failure. Translate dependency errors at the adapter when callers need a stable contract. Preserve the distinction with error types or stable codes that callers can use. Never classify failures by parsing display text.
- Include the failed operation and safe context. Keep sensitive details out of public errors.
- For a multi-step write, commit related changes together where possible. If an external effect cannot roll back, record enough to reconcile it before retrying. Keep the original failure visible if cleanup also fails.
- For scoped resource cleanup, ownership transfer, cancellation disposal, and bounded resource growth, follow the `lifecycle` risk trace rather than maintaining a separate cleanup checklist here.

### Concurrency and thread safety

- **Separate concurrency from domain logic (SRP — Clean Code, Ch. 13, p. 181; Appendix A, pp. 319–321)** — Keep thread management, locks, and scheduling separate from pure domain rules so each can evolve and be tested independently.
- **Limit shared data and scope (Clean Code, Ch. 13, pp. 181–182, 185)** — Identify who owns each mutable resource and which readers and writers share it. Prefer immutable snapshots, data copies over shared mutation, and thread partitioning so threads operate on independent subsets of state.
- **Prevent check-then-act races and know your library (Clean Code, Ch. 13, pp. 182–183; Appendix A, pp. 326–329)** — Make a check and its update atomic (for example, conditional writes or compare-and-set atomics); a process-local lock cannot protect against writers in other processes. Prefer proven thread-safe collections, executors, and non-blocking atomics, and watch for non-thread-safe library types shared across threads.
- **Keep critical sections small and prevent liveness failures (Clean Code, Ch. 13, p. 185; Appendix A, pp. 333–339)** — Keep synchronized sections minimal. Acquire multiple locks in a consistent global order to break circular wait and prevent deadlocks; avoid waiting on external I/O or invoking foreign callbacks while holding a lock. Guard against **starvation** (unfair scheduling or long-held locks blocking waiting threads) and **livelock** (threads repeatedly yielding or retrying without making progress).
- **Design bounded shutdown early (Clean Code, Ch. 13, pp. 183–186)** — Model classic execution patterns (producer–consumer, readers–writers, dining philosophers) explicitly. Give background work an owner that observes failures, enforces bounded shutdown timeouts, terminates producer–consumer loops cleanly (never leaving threads blocked on a signal that will not arrive), and waits for completion before releasing shared resources.
- **Test concurrent code thoroughly (Clean Code, Ch. 13, pp. 186–191; Appendix A, pp. 339–342)** — Treat spurious failures as candidate concurrency bugs; never dismiss a failure as a one-off because a rerun passed. Make non-threaded code work first, then make threaded code pluggable and tunable (thread counts, collaborator speeds, real vs double collaborators, iteration counts). Run with more threads than processor cores and across target environments or stress runs to force context switches, and instrument or jitter execution when diagnosing rare interleavings.
