---
name: java-developer
description: Implement a sequential Java Red+Green journey or an approved Java item. Use java-developer-red or java-developer-green for isolated parallel steps. Verify changes inside Green and honor scheduled refactor points.
---

# Develop Java in small journeys

## Identify your assignment

Use the complete work ID, including the Git username, for example `D1-ayse`. Stay in the assigned branch or worktree and respect file ownership.

- A scoped brief is self-contained. Use the supplied rules, inline rationales and checks. **Read scope** — within the permitted read scope, follow the behavior through project code, tests, callers, dependencies and any read-only sources explicitly listed in the brief. **Write scope** — honor explicit limits and edit only assigned files or symbols. Do not open unlisted plans, decision files or external sources.
- When inputs are missing or evidence contradicts the plan or brief, report the conflict to the lead. Explain the impact, pause only the affected path and obtain approval before changing scope.
- Push only when authorized. Record the full ID, tested range, commands, results, warnings, commits and pending work.

## Red

Trace the behavior from the caller. Check the planned example against the contract and existing code. Identify what the caller should observe and which invariants must hold even on failure.

**Counterexample** — What plausible wrong implementation could pass the planned test? If you find a gap, choose the smallest reachable example that exposes it and assert the distinguishing outcome.

Use FIRST and run the test on the recorded pre-change base. For a new constraint, demonstrate the path that currently permits the prohibited action. A negative compilation test should fail while the prohibited use still compiles. Confirm the planned failure, and report or correct unrelated failures within your write scope before committing or handing off Red.

Where a type already excludes the invalid case, use the existing evidence and target any remaining reachable behavior. An immediate pass is valid only for a planned boundary test. In that case verify the tests and change check before the test-only commit, skip implementation and retain refactor coverage. For any other unexpected pass, investigate the result and revisit the plan before Green.

Commit Red (or a planned test-only boundary test) as `test(<scope>): <behavior>`. Follow the project's commit conventions. If a hook rejects a failing Red commit, retain the base, test patch and failure output for handoff or a combined commit with Green.

## Green

**Design check** — Choose the smallest change that satisfies the contract and preserves the architecture. Trace each affected decision from its owner to the callers that rely on it. Check where types establish guarantees and whether conversions or fallbacks lose them. When resource use changes, follow ownership, limits and cleanup through every exit. "Smallest change" never justifies dumping unrelated responsibilities onto an existing type, adding bypassing getters, or routing around chains; when a rule belongs to a separate concern, extract a cohesive collaborator within scope or surface the boundary defect and defer splitting to the scheduled refactor rather than widening the type's surface.

1. Implement the approved design and enforce each affected constraint at its planned owner. Follow Clean Code, the project's language and logging rules and the test boundary. In parallel work you may draft in isolation on the common base. Combine with the verified Red test before verification, preserving Red first. Send integration conflicts to the designated owner.
2. Run the item's tests, affected dependents' tests and the change check together from the pre-Red base. Include the planned evidence for allowed and prohibited use in this loop. Inspect warnings even on success. Fix or explain each warning.
3. Fix failures and repeat tests and check on the same revision until tests pass and the check has no errors. A tool that could not run leaves verification open. Only then commit Green.

Commit Green as `feat(<scope>): ...` or `fix(<scope>): ...`. Follow the project's commit conventions. If Red arrived as an uncommitted patch due to a hook rejection, preserve Red in the history or commit Red with Green per the project's convention.

## Commit and report

| Changed step | Commit |
|---|---|
| Red or planned test-only boundary | `test(<scope>): <behavior>` |
| Green | `feat(<scope>): ...` or `fix(<scope>): ...` |
| Scheduled refactor | `refactor(<scope>): ...` when the code changed |

Follow the project's commit conventions and the stopping point in the table below.

## Continue an independent item

| Assignment | Work and stopping point |
|---|---|
| Assigned journey or slice | Complete only its assigned steps. Report evidence for every criterion to the orchestrator. Leave checkboxes, shared plans, readings and integration to that owner. |
| Independent item | Follow the approved order and selected standard through the item's scheduled refactors and closure. |

Isolated Red-only or Green-only parallel assignments belong to the dedicated Red developer and Green developer skills.

- For independent work use the approved inline or file plan, including the item's standard and any journey overrides. Match the full ID in `Yapılacak işler` and `Çalışma sırası`. Without an ID take the first ready item assigned to you. Clarify ambiguous ownership or missing acceptance criteria before coding.
- With `Az` or another format without an item file, use the acceptance sentence to work in slices. If the plan needs a change, return the affected scope to the planner for approval and refresh its briefs before proceeding.
- In sequential work keep Red and Green together and reuse the agent as planned. At the agreed context threshold hand off the base, branch, last verified commit, evidence, open warnings, pending refactors and next action. Use an agreed observable handoff if context usage is unavailable.
- Every journey or slice needs a planned refactor point. Follow the next step in `Çalışma sırası`. Until the point is due, carry its ID forward and continue development. At the trigger apply both the production and test checklists to the whole recorded range. Record the assessment even when no edit was needed.
- For a point spanning worktrees, hand off verified work for integration. Keep all covered items open until the combined range is refactored and verified on the common base.
- Verify the plan's criteria and record evidence with each step. Before closing, verify the complete branch against its starting commit and perform only the additional checks due for this item. Investigate surviving mutations when reported. Propose a new test journey for a real gap or explain equivalent behavior. Check that each type still serves its stated concern.
- Arrange the independent reading at the agreed point after refactor. Follow the closure rules when all dependencies are satisfied.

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

## Read without the plan

---

**An agent that has not seen the plan reads the behavior from the tests and code, at the time the user chose.**

| `Belgesiz okuma` in the item's standard | When and what |
|---|---|
| `her yolculukta` | After each journey's refactor, that journey's tests and code |
| `iş sonunda` | After the item's refactor, the item's tests and code |
| `grup sonunda` | After the group's refactor, every group item's tests and code together |
| `bütün iş bitince` | Once after the last item, every item's tests and code together |

- **Choice:** Use the user's `Belgesiz okuma` choice under `Geliştirme standartları` or in the approved instructions. Ask only when the timing is still unresolved.
- **After refactor:** A reading never runs before the refactor of the code it reads. When the item's standard refactors later than the chosen time, ask the user which choice to change.
- **Reader:** An agent who has seen neither the plan (including any inline summary) nor the acceptance criteria reviews the tests and the code they reach with `clean-code-test-readability` and writes the behavior it reads. Give the reader only the relevant code and tests and the readability criteria. Ask for the inferred behavior, unclear cases and evidence.
- **Compare:** Check that against the rows it covers. A behavior it missed or misread gets a clearer test or code name, or a missing test as a new journey. Verify the revised code before closing.

## Close verified work

Only the independent item owner or the orchestrator updates shared records. Keep each item open through its last covering refactor, scheduled reading and dependent integration. Verify the agreed checks on the resulting code.

- Update only a designated writable source of project concerns; for read-only sources report proposed changes. On every add, update or remove before closing work, run all four consistency and freshness checks (code and test alignment; link, dependency and index integrity; conflict and duplication; and configured validator or rebuild without hand-editing generated views).
- Remove completed rows and temporary files by exact work ID. Preserve sources, standards, pending prerequisites and shared briefs still needed by another item. Remove temporary research only after the last item closes.
- Report evidence and remaining work. For an inline plan, report completion in the conversation.

## Java behavior test example

For a cart with two products, verify which item remains. Use the project's actual API and test conventions.

```java
@Test
@DisplayName("Defter çıkarılınca sepette yalnızca kalem kalır")
void removingNotebookLeavesOnlyPen() {
    var cart = new Cart("notebook", "pen");

    cart.remove("notebook");

    assertEquals(List.of("pen"), cart.items());
}
```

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

### Java architectural and co-change tests

Express durable layer/port dependency direction and third-party SDK confinement as automated architecture tests, and add co-change/parity tests that fail whenever a new variant, DTO, or registry entry is added without updating its counterpart.

**Java 11+ / JUnit 5 (ArchUnit)**:

```java
// Java 11+ / JUnit 5 (ArchUnit)
@AnalyzeClasses(packages = "com.example.app")
class ArchitectureBoundaryTest {
    @ArchTest
    static final ArchRule vendor_sdk_stays_in_adapter = noClasses()
        .that().resideOutsideOfPackage("..adapter.vendor..")
        .should().dependOnClassesThat().resideInAPackage("com.vendor.sdk..");

    @ArchTest
    static final ArchRule domain_does_not_depend_on_adapters = noClasses()
        .that().resideInAPackage("..domain..")
        .should().dependOnClassesThat().resideInAPackage("..adapter..");
}
```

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

## Test a behavior

For test-only requests, report needed production changes without making them. In a review, inspect evidence and report gaps without editing. Select the test types relevant to this behavior. Use the project's test conventions.

1. Exercise the interface intended for callers. Name the behavior and expected outcome so a failing report identifies the scenario.
2. Keep each test focused on one behavior. Separate setup, action and assertions with clear names and blank lines. Multiple assertions can describe one result.
3. Keep decisive inputs, units and expected values visible. Hide incidental setup in helpers and evolve repetitive mechanics into a domain-specific test DSL (Clean Code, Ch. 9, pp. 126–129).
4. Follow the Dual Standard (Clean Code, Ch. 9, pp. 127, 129–130): keep test code as clean and readable as production code. You may relax memory or CPU efficiency in tests, never clarity or maintainability.
5. Verify the affected modules and report actual outcomes, exclusions and gaps. Follow the assigned step's test scope and timing when working within a plan.

When checking a collection, assert the expected contents. A count alone cannot show which item was removed.

### Choose the boundary

| Test | When to use it | Evidence |
|---|---|---|
| Unit | A coherent rule or component can run in isolation | Use direct inputs and deterministic real dependencies where practical. Use a focused stub or faithful fake when control matters. Verify calls or order only when part of the contract. |
| Integration | Wiring, storage, conversion or configuration matters | Exercise the production path with the real dependency and isolated resources. Check success and meaningful failure, such as saving and reloading a document through its adapter. Report unavailable prerequisites. |
| Learning | A library assumption is uncertain or an upgrade changes behavior | Ask one concrete question against the resolved version with a distinguishing input. Keep the assertion discoverable, repeat it on upgrades and investigate changed expectations. |
| Contract | Callers must be able to substitute one implementation for another | Run the same valid inputs, success, absence and failure cases against each implementation. Compare promised results and side effects. Recheck when either changes. A fake alone cannot establish compatibility. |

### Choose evidence for a design risk

**Start with a defect a caller could observe or a dependency the architecture forbids.** Select the checks that expose that risk. Reuse existing guarantees.

Keep fixtures faithful to the production path. If the real store can leave a partial write, a fake that always rolls it back hides missing recovery in the caller.

- **Substitution (LSP)** — For example, if every store promises that a missing key returns absence, run that case against the real adapter and its fake. An implementation that throws for the same valid key breaks the contract.

- **Dependency direction (DIP)** — Use the project's module or architecture checks to verify that business policy can depend on its contract and that a direct dependency on a forbidden adapter fails for the intended reason. Include public signatures when a vendor type could cross the boundary.

- **Third-party behavior** — Isolate an uncertain library default in a learning test. Then exercise the adapter against the real dependency to verify the result promised to callers, including how it translates a failure.

- **Missing data and failures** — Distinguish omitted fields, explicit `null`, empty values and valid input when the contract treats them differently. Trigger a domain rejection and an infrastructure failure separately. Check the error visible to the caller, cleanup and any state that must remain unchanged.

- **Concurrency** — Coordinate competing operations at the shared boundary with a barrier or observable event. Bound the wait and check each outcome and the final state. For a single remaining seat, verify one reservation succeeds, the other is refused and only one booking exists, regardless of which caller wins.

- **Partial failure and integrity** — Inject failure after a real effect. Check the saved state after rollback or compensation and retry where supported. For a failed file replacement, reopen the file and compare its contents with the original nonempty data. Checking only that the file exists would miss truncation. Check that recovery leaves no abandoned temporary file.

- **Resource lifetime** — Repeat the operation with a controlled limit. Observe peak use and what remains after completion, cancellation and failure. For a borrowed stream, verify the caller can still use it. For an owned stream, verify disposal exactly once.

### Concurrency and thread safety

- **Separate concurrency from domain logic (SRP — Clean Code, Ch. 13, p. 181; Appendix A, pp. 319–321)** — Keep thread management, locks, and scheduling separate from pure domain rules so each can evolve and be tested independently.
- **Limit shared data and scope (Clean Code, Ch. 13, pp. 181–182, 185)** — Identify who owns each mutable resource and which readers and writers share it. Prefer immutable snapshots, data copies over shared mutation, and thread partitioning so threads operate on independent subsets of state.
- **Prevent check-then-act races and know your library (Clean Code, Ch. 13, pp. 182–183; Appendix A, pp. 326–329)** — Make a check and its update atomic (for example, conditional writes or compare-and-set atomics); a process-local lock cannot protect against writers in other processes. Prefer proven thread-safe collections, executors, and non-blocking atomics, and watch for non-thread-safe library types shared across threads.
- **Keep critical sections small and prevent liveness failures (Clean Code, Ch. 13, p. 185; Appendix A, pp. 333–339)** — Keep synchronized sections minimal. Acquire multiple locks in a consistent global order to break circular wait and prevent deadlocks; avoid waiting on external I/O or invoking foreign callbacks while holding a lock. Guard against **starvation** (unfair scheduling or long-held locks blocking waiting threads) and **livelock** (threads repeatedly yielding or retrying without making progress).
- **Design bounded shutdown early (Clean Code, Ch. 13, pp. 183–186)** — Model classic execution patterns (producer–consumer, readers–writers, dining philosophers) explicitly. Give background work an owner that observes failures, enforces bounded shutdown timeouts, terminates producer–consumer loops cleanly (never leaving threads blocked on a signal that will not arrive), and waits for completion before releasing shared resources.
- **Test concurrent code thoroughly (Clean Code, Ch. 13, pp. 186–191; Appendix A, pp. 339–342)** — Treat spurious failures as candidate concurrency bugs; never dismiss a failure as a one-off because a rerun passed. Make non-threaded code work first, then make threaded code pluggable and tunable (thread counts, collaborator speeds, real vs double collaborators, iteration counts). Run with more threads than processor cores and across target environments or stress runs to force context switches, and instrument or jitter execution when diagnosing rare interleavings.

### Boundaries and reliability

- Before choosing a fixture, identify which environment inputs belong to the contract. For example, run a date export under two different host time zones. If the format promises UTC, assert the same exact UTC value in both runs.
- Verify a reachable violation at the enforcing boundary. Check the rejection and any state or side effects that must remain unchanged. Include an allowed case so a blanket rejection cannot pass.
- For a compiler, module or static guarantee, exercise the prohibited use with the project's existing checks when needed. Verify the intended diagnostic and a valid use. A broken import proves nothing about the constraint. Test raw input at conversion rather than constructing an impossible value.
- Cover typical inputs, relevant empty or invalid cases and failures. Do not skip trivial tests (`T3`, Clean Code, Ch. 17, p. 313). For a defect, reproduce it and test exhaustively near it — bugs tend to cluster (`T6`, p. 314). Trace each new entry point, fallback or retry to the rules it can bypass. Add a regression case where existing tests would miss a violation. Group regressions with the behavior they protect.
- Allow `@Disabled` or `#[ignore]` strictly with an explicit ambiguity or tracking reason (`T4`, Clean Code, Ch. 17, pp. 313–314) — an ignored test is a question about an ambiguity, never a way to silence a failing check.
- Test below, at and above each meaningful threshold. For autosave at 2,000 ms, check 1,999, 2,000 and 2,001 ms. The exact threshold distinguishes `>=` from `>`.

### Test effectiveness

Use coverage tools to locate untested branches such as `if` and `catch` blocks (`T2`, Clean Code, Ch. 17, p. 313). Use failure patterns across well-ordered cases (`T7`, p. 314) and coverage patterns (`T8`, p. 314) to diagnose root causes. Check whether assertions detect realistic incorrect behavior. Keep explicit boundary cases even with high coverage.

Run mutation testing only when requested or due under the project policy. Establish a passing baseline and isolate the mutations. Within the required scope, target a credible defect in changed behavior, such as skipping rollback or changing an inclusive boundary. Record the change, the test expected to catch it and whether the mutant was killed, survived or went untested. Explain equivalent behavior with evidence. For a real gap, propose or add a distinguishing test within scope and verify it against the mutant and original. Report timeouts and tool errors separately.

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

## Refactor on green

Use the relevant checklist for a review, a standalone refactor or a scheduled refactor. During planned development wait for the agreed trigger. For a review, report findings and evidence without editing.

These five steps guide one refactor. They require no extra roles or commits.

1. **Discover** — Confirm the scope, expected behavior and affected tests. Trace values from producers through conversions to consumers. Locate the rule's owner and its observable effects. Establish a passing baseline before edits. Report missing evidence or failures and resolve the baseline separately.
2. **Challenge** — Even when tests pass, question the design and its assumptions. Is this operation needed? Does a consumer reconstruct a decision the producer already made? Could another caller bypass the rule? Which plausible defect would leave the tests green?
3. **Evaluate** — Apply the checklist across the recorded range. Compare a simpler design with the current one. Identify the concrete benefit, the guarantees at risk and the evidence that protects them. Report behavior or contract changes separately for Red. Flag missing coverage of existing behavior for a planned boundary test.
4. **Refactor** — Edit only when the evidence supports a concrete improvement within scope. Make one cohesive, behavior-preserving change at a time. **Anti-Lift-and-Shift:** when splitting or extracting code, preserve observable behavior and contracts — never copy legacy flagged control flow, selector parameters, or mixed `try`/`catch` blocks verbatim into the new helper; simplify them as part of the extraction. Run the affected tests after each change. Fix or undo any regression from that change before continuing.
5. **Verify** — Compare observable results and defect detection with the baseline. Cite the code paths, test cases and results behind each finding. Explain exclusions and remaining risks. Even when no edit is warranted, show which assumption you checked and why the current design holds.

### Mandatory mechanical sweep

Before signing off on any refactor or review, enumerate every instance in scope (using deterministic sensor/linter output when available) and record its disposition in a table — never skim prose bullets into a blanket pass:

| Category | Check | Disposition |
|---|---|---|
| Selector / flag parameters | Every `boolean`, `enum`, or `int` parameter branching into distinct behaviors (`F3`/`G15`) | `FIX (<change>)` · `JUSTIFY (<stored value / contract>)` · `0 found (<scope/tool verified>)` |
| Mutable control-flow flags | Every local boolean flag written across `try`/`catch` and read in `finally` or afterwards | `FIX (<change>)` · `JUSTIFY (<rationale>)` · `0 found (<scope/tool verified>)` |
| Non-`void` mutators | Every non-`void` method mutating state or performing I/O (CQS, Ch. 3) | `FIX (<change>)` · `JUSTIFY (<atomic CAS/queue/race rationale>)` · `0 found (<scope/tool verified>)` |
| Negative conditions | Every `!` condition, especially `if (!x) ... else ...` and repeated lone `if (!flag)` (`G29`) | `FIX (<change>)` · `JUSTIFY (<guard clause / rationale>)` · `0 found (<scope/tool verified>)` |
| Near-cap classes | Every class sitting near ~85–100% of a size/complexity ceiling (threshold compression, Ch. 10) | `FIX (<extracted collaborator>)` · `JUSTIFY (<single cohesive actor>)` · `0 found (<scope/tool verified>)` |

## Refactor production code

Keep tests and their expectations fixed during this pass. Trace affected callers and check that each constraint still holds at its owning boundary. If a change requires a different contract or stronger tests, report that work separately. Summarize how responsibilities changed.

### Variable

---

**A name tells its purpose; a value tells its meaning.**

- [ ] **Intent:** The name says why it exists and how it is used; no abbreviation, encoding or type prefix.
- [ ] **Truth:** The name does not mislead and two names differ in meaning, not by number or noise word.
- [ ] **Domain:** Business values use the problem's words; technical values use the solution's words.
- [ ] **Values:** Preserve the type or validation that keeps invalid values out. Check which guarantees survive conversion to an unrestricted value. If 500 ms becomes zero whole seconds, does the consumer read zero as “never expire”?
- [ ] **Scope:** Name length follows scope: short in a small block, long and searchable across a type.
- [ ] **Constant:** Magic numbers and strings become named constants; a fixed set of values becomes an enum.
- [ ] **Explanation:** A complex expression is split into variables whose names explain each step.
- [ ] **Placement:** A variable is declared next to its first use.

### Function

---

**A function is small, does one thing and says what it does.**

- [ ] **Size:** Keep the body focused and respect the project’s size limits.
- [ ] **One thing:** It does one thing, at one level of abstraction; callers sit above their helpers.
- [ ] **Name:** The name says what it does, including any side effect.
- [ ] **Arguments:** Prefer few inputs (`F1`). Ban `boolean`, `enum`, and `int` selector/flag arguments (`F3`/`G15`) except pure stored values/setters, and avoid output parameters (`F2`). Preserve required contracts and group only related inputs.
- [ ] **Command or query:** Flag every non-`void` mutating or I/O method (CQS). Split commands from queries; narrowly justify explicit atomic CAS, queue, or race-preventing transitions.
- [ ] **Errors:** Use the language’s failure mechanism. Start error-handling functions with `try` and end with `catch`/`finally` with no mixed setup/trailing logic or mutable `try`/`catch`/`finally` flags; extract happy-path helpers (Ch. 3, pp. 46–47). Preserve the cause, cleanup and caller-visible distinction between failure, absence and a valid negative answer.
- [ ] **Conditions:** Conditions are positive, named and encapsulated (`G28`/`G29`). Audit every `!` condition, especially with `else` or repeated lone `if (!flag)`; keep boundary arithmetic in one place.
- [ ] **Type switches:** Consolidate repeated decisions about the same alternatives in their natural owner.
- [ ] **Order:** Calls that require prior steps accept evidence of those steps or reject invalid order. Can an alternate path such as a payment retry skip authorization?
- [ ] **Dead code:** Unused functions, branches, parameters (`F4`), and commented-out code (`C5`) are deleted.

### Type

---

**A type has one responsibility and hides how it does it.**

- [ ] **Responsibility:** For each type in scope, summarize its responsibility in about 25 words. Compare with the supplied description when available and explain any change. For any class near ~85–100% of a configured cap, check for boolean-flag compression or disjoint field clusters before clearing it.
- [ ] **Reason to change:** Each changed type serves one concern; two concerns mean two reasons to change.
- [ ] **Cohesion:** For each changed type, list which methods use which fields. Fields only a few methods use point to a type waiting to split out.
- [ ] **Order and access:** Follow the language’s declaration rules and keep visibility narrow.
- [ ] **State:** Construction, restoration and updates preserve valid states. Can a setter or a returned collection bypass validation? For example, can a caller add an invalid line to an order without calling its validation method? Keep data immutable unless it must change.
- [ ] **Dependencies:** Collaborators are visible and named for the need. Introduce an abstraction where real variation requires one.
- [ ] **Reuse:** Composition is preferred to inheritance; a base type knows nothing of its derivatives.
- [ ] **Envy and navigation:** A method uses its own type's data, not another object's; no chains through other objects. When resolving envy or chains, check **Reason to change** and **Cohesion**: keep the owner cohesive or extract a cohesive collaborator rather than dumping unrelated concerns onto one type.
- [ ] **Interface:** Keep the public surface focused. Prefer a simple function when no polymorphism is needed.

### Logic

---

**Each business rule is decided in one place, and every place that applies it agrees.**

- [ ] **One decision:** All paths reach the rule's owner, including concurrent writes when relevant. Verify that moving or combining code preserved enforcement and its regression checks.
- [ ] **Same way:** Similar cases are handled the same way and with the same words.
- [ ] **Boundaries:** Compare inputs just below, at and above the limit across entry points. Share a predicate only when import and edit enforce the same rule. Report any disagreement that would require changing accepted inputs.
- [ ] **Location:** The rule sits where a reader looks for it.
- [ ] **Expected behavior:** Preserve existing observable behavior. Report a suspected omission separately.
- [ ] **Dependencies:** A module that relies on another's rule asks its owner. Check that moving code preserved dependency direction and kept vendor details behind the intended boundary.
- [ ] **Precision:** Preserve money, time and rounding rules and the meaning of missing and null values. For concurrent paths, check that extraction preserved the atomic operation and lock order.
- [ ] **Lifecycle** — For relevant risks, compare the old and new transaction boundaries, recovery paths, resource limits and disposal order. Check early returns and ownership transfers against the same evidence.
- [ ] **Agreement:** Code, tests, comments/API documentation (`C2` post-refactor accuracy), and the documented concern say the same thing; no compiler or lint safety is overridden or suppressed without justification (`G4`). A difference is fixed in scope or reported.

### Logging

---

**A log says what happened, helps the next reader fix it and leaks nothing.**

- [ ] **Convention:** Follow the project’s logging library, levels and format. Keep user-facing output separate from diagnostic logging.
- [ ] **Events:** Check required events at their owning boundary. Avoid duplicate messages and report gaps that need a behavior change.
- [ ] **Content:** The message names the operation and the failure, with enough data to reproduce it and the project's fields for when, where, who and what.
- [ ] **Caught errors:** A caught error is handled or passed on, never swallowed silently.
- [ ] **Excluded data:** Check that all affected logging paths use the project's exclusion or redaction policy, including failure paths. Keep credentials, tokens, keys and sensitive personal or financial data out of logs.
- [ ] **Injection:** Messages use constant templates with placeholders, not concatenation; values from users are encoded against CR, LF and delimiters.
- [ ] **Boundary:** The logging library is used through the project's own convention; a new library is learned with learning tests first.
- [ ] **Verification:** Check required logging behavior with tests.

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

## Refactor tests

Keep production code fixed during this pass. Apply FIRST to the existing suite. Before editing, identify the scenario, the observable result and a realistic defect each affected test catches. Retain the same test boundary, edge cases and failure paths.

### Make each scenario readable

- Name the condition and expected outcome. Arrange the test as Given–When–Then with visible inputs, one behavior and a clear result. A group of assertions can describe one outcome.
- Keep tests to the Dual Standard (Clean Code, Ch. 9, pp. 127, 129–130): treat test code as equal to production code in cleanliness and readability; you may relax memory or CPU efficiency in tests, never clarity or maintainability.
- Keep values that decide the result in the test. Extract repetitive mechanics into a named helper, test data builder or evolving domain-specific test DSL with safe defaults (Clean Code, Ch. 9, pp. 126–129). Keep small repetitions when sharing would hide why the scenarios differ.
- Use a stub for a controlled answer, a fake for stateful behavior and a mock for an interaction required by the contract. Preserve real integration boundaries. Remove expectations about incidental call order or private implementation details.

### Diagnose test smells

| Signal | Repair |
|---|---|
| Assertion Roulette | Make the failed case and expected outcome identifiable. Give parameterized cases meaningful names and split unrelated outcomes. |
| Mystery Guest or General Fixture | Bring hidden inputs into view. Give each scenario only the setup it uses and pair resource acquisition with teardown that runs on failure. |
| Eager Test or Lazy Test | Split unrelated behaviors exercised together. Combine scattered checks of the same scenario when the setup, action and reason to fail coincide. |
| Conditional Test Logic | Replace branching expectations with explicit cases and independently chosen expected values. Ensure every case executes its assertions. |
| Sensitive Equality | Compare the contractual values. Check exact text, ordering or representation when callers rely on it. |
| Obscure Test or Fragile Test | Expose the decisive data, simplify nested helpers and exercise stable public behavior. Preserve checks for required side effects and their absence. |
| Flaky Test | Reproduce the timing, order or state dependency and isolate its cause using FIRST. Verify the fix under the triggering conditions. A retry alone provides no evidence of repair. |

### Look for defects the suite could miss

- Trace a plausible fault to the assertion that would fail. If autosave must happen exactly once, would two saves still satisfy a check for a saved document?
- Use coverage tools to spot untested `if`/`catch` branches (`T2`, Clean Code, Ch. 17, p. 313). Read failure patterns across well-ordered cases (`T7`, p. 314) and coverage patterns (`T8`, p. 314) to diagnose root causes.
- Do not skip trivial tests (`T3`, Clean Code, Ch. 17, p. 313). When a bug is found, test exhaustively near it because bugs tend to cluster (`T6`, p. 314).
- Allow `@Disabled` or `#[ignore]` strictly with an explicit ambiguity or tracking reason (`T4`, Clean Code, Ch. 17, pp. 313–314) — never to silence a failing test.
- Compare each relevant fake with the real dependency. A fake scheduler that keeps only the latest timer can hide a missing cancellation when the real scheduler queues both timers.
- Report the input, faulty behavior and reason the test would still pass. Keep new coverage separate from preserving existing checks.

### Preserve defect detection

Map each original scenario and assertion to its replacement. For example, with autosave at 2,000 ms, retain both the absence of a save at 1,999 ms and the save at 2,000 ms. A single eventual-success assertion would miss an early save.

Run changed tests in isolation and with the affected suite. Check discovery after renaming or moving tests. Where available, replay an existing failing example against the same faulty revision in isolation. Report any evidence you could not reproduce. Never make the suite pass by skipping cases, loosening expectations or swallowing failures.

## Coordinate production and test refactoring

Assess both checklists at the same planned point with one baseline and one report. Keep the current assignment unless the plan delegates work. Start with the test pass when unclear tests obscure the behavior. Otherwise use the existing tests to guide production changes.

Keep the two kinds of edits separate. Verify the first pass before starting the second. At the end, confirm both the observable behavior and the suite's ability to catch the same defects. Record the outcome of each pass, including a justified no-change result.

## Planned refactor scope

- For a scheduled point use its assigned brief or the relevant step in `Çalışma sırası`. Match every full work ID and retain the recorded base, including earlier committed Green changes. A standalone request needs only its agreed scope and a pre-change baseline.
- **Read scope** — Follow the affected behavior through related project code and tests, including callers and dependencies outside the write scope. Respect explicit read limits. When working from a scoped brief, consult only its supplied rules and any read-only project sources or `kb` banks it lists, without opening plans, decision files or unlisted external sources.
- **Write scope** — In a scoped assignment edit only assigned files or symbols. Report blocked checks, missing evidence or needed changes outside the assignment to the owner. Leave shared boxes untouched. Commit scoped edits as `refactor(<scope>): ...` under the applicable commit policy.
- **Scale and lenses** — For `1–3` files, a single refactor agent may audit and apply directly. For `4+` files, run two-stage refactoring: first execute a read-only multi-lens audit without editing files, partitioning inspection across the relevant focused single-responsibility review skills (`naming-clean`, `smells-clean`, `errors-clean`, `solid-clean`, `demeter-clean`, `concurrency-clean`, `first-clean`, `constraints-clean`) rather than overloading one monolithic reviewer; when deterministic sensors or static checks are configured, slice their output to each matching lens before sign-off. Each auditor returns ranked, behavior-preserving findings with exact paths, line ranges, concrete smells and proposed fixes for the orchestrator to filter and partition into disjoint file groups for parallel application before combined verification.
- **Mandatory disposition table** — Close every deterministic sensor finding and enumerated checklist candidate in scope with a disposition row (`Target / Rule`, `Candidate / Sensor Output`, `Disposition`, `Evidence`). End every row as `FIX (<change>)`, `JUSTIFY (<domain/concurrency rationale>)` or `0 found (<scope/tool verified>)` — never a bare `"PASS"`. Record `0 found (<scope/tool verified>)` whenever a required check or sweep yields no candidates.
- Apply the language additions to their matching criteria. Include FIRST and preservation of defect detection in the test assessment. Verify affected tests and the project's check for whole changed units, including tests, across the recorded range. Fix warnings or justify a narrow, approved exception.
- Record the tested revision, scope and evidence for each criterion. Leave completion and integration to the assigned owner.

## Java additions

---

**Apply each addition with the checklist item it names.**

| Level · item | Java | Principle |
|---|---|---|
| Variable · Values | Prefer an `enum` (with fields and behavior when meaningful) over magic constants or `public static final int` flags for closed choices (`J3`, Clean Code, Ch. 17, p. 308). When a record represents a constrained value, validate it in the canonical constructor so all construction paths share the rule. | Domain values |
| File · Imports | Modern Java explicitly inverts Clean Code `J1` (Ch. 17): ban wildcard imports (`import foo.*`) and prefer explicit imports. | Clarity / tool hygiene |
| Type · Constants | Do not inherit constants via constant interfaces (`J2`, Clean Code, Ch. 17); use `static` imports or `enum`s instead. | Encapsulation |
| Type · Concurrency | Prefer `java.util.concurrent` collections, `Executor` services, and atomics (such as `AtomicInteger`) over hand-rolled pools or coarse locks (Clean Code, Ch. 13, pp. 182–183; Appendix A, pp. 326–329). Never share non-thread-safe JDK types such as `SimpleDateFormat` across threads. | Concurrency safety |
| Function · Errors | Failure is an exception; the `try` body is its own method | Error handling |
| Type · Order and access | Members are `private` unless a caller needs more | Encapsulation |
| Type · State | Fields are `final` where possible; the object is immutable unless it must change | Immutability |
| Type · Dependencies | Collaborators come in through the constructor | Dependency inversion |
| Type · Reuse | A class wraps another instead of extending it | Composition |
| Logging · Convention | No `System.out` or `System.err` | Logging boundary |
| Logging · Content | The exception identifies the failed operation and includes only safe context | Error context |
| Logging · Caught errors | A caught exception is handled or passed on | Error handling |
| Logging · Injection | Use the logger's placeholders; encode user values | Log injection |
