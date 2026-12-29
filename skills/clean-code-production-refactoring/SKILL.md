---
name: clean-code-production-refactoring
description: Review or refactor production code while keeping tests fixed. Diagnose code smells and complexity. Preserve behavior when improving names, functions, types, business rules, dependencies and logging.
---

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
