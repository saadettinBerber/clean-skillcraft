---
name: clean-code-coding
description: Implement production behavior with focused functions and explicit contracts for state, missing values, failures and concurrent access.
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
| Single responsibility (SRP) | Which decisions cause this component to change? Separate concerns that evolve independently, such as pricing and invoice layout. |
| Open/closed (OCP) | For a known variation, can a new case be added without repeatedly editing stable rules across callers? Localize the variation where it occurs. |
| Liskov substitution (LSP) | Can every implementation accept the contract’s valid inputs and preserve its promised results, failure behavior and side effects? Check any caller forced to special-case a substitute. |
| Interface segregation (ISP) | Which operations does each caller use? Narrow the contract when callers depend on unused operations or implementers must supply meaningless methods. |
| Dependency inversion (DIP) | Does business policy depend on a specific tool? Express what the policy needs in its own terms and let infrastructure supply it. |

## Keep the design simple

- **Avoid duplicated knowledge (DRY)** — Give each decision one owner. Share logic when the same rule must change everywhere. Similar code for independent rules can evolve separately.
- **Keep it simple (KISS)** — Choose the simplest design that preserves the required behavior. Check whether removing a layer makes the path easier to follow without weakening a guarantee.
- **Build for current needs (YAGNI)** — Identify the current requirement for each option, abstraction or extension point. Defer those justified only by imagined future use.
- **Separation of concerns and cohesion** — Keep operations that protect the same rule together. Isolate work that changes for a different reason.
- **Encapsulation and information hiding** — Protect state through the operations that own it. Check whether changing a private representation would force callers to change.
- **Law of Demeter** — Ask a direct collaborator for the decision it owns. Watch for callers that navigate its internal object graph to reconstruct that decision.

## Check dependency boundaries

- **Module direction** — Trace imports and public signatures against the intended dependency direction. Look for cycles, access to internals and unnecessary coupling that spreads a local change across modules.
- **Third-party dependencies** — Identify the vendor types, defaults and errors that callers rely on. Translate them at the integration boundary when they would leak into business rules. Add an adapter only for a concrete need.

For example, if a storage library changes its missing-key error, the storage integration should absorb that change. Callers should still distinguish a missing record from an unavailable store.

## Enforce architectural constraints automatically

Turn durable architectural and design rules into enforced constraints instead of relying on memory. Prefer compile-time structure first, automated boundary tests or static checks second, and record any remaining manual rule as an explicit enforcement gap.

- **Structure over convention (Clean Code, Ch. 17, G27, p. 301)** — Prefer compile-time structures that force compliance over naming or prose conventions that rely on discipline. Enforce boundaries with types, module or crate visibility (for example package-private, `pub(crate)` or internal modules) and narrow abstract contracts rather than comments or style reminders.
- **Guard the boundary with a test (Clean Code, Ch. 8, p. 120)** — A boundary rule that lives only in documentation erodes over time. Express durable dependency and layering rules as automated architecture tests or static checks so the test suite protects the boundary on every run, not memory.
- **Add constraints early** — Introduce the architecture test or boundary gate when the dependency or module boundary is first created, while the reference count is still one. Adding enforcement retroactively after callers scatter costs far more and invites carve-outs.
- **Explicit gaps over silent prose** — When a durable architectural rule has no automated check yet (missing tool, legacy debt or an unverified edge), record it explicitly as a known enforcement gap with its reason and follow-up instead of treating prose alone as sufficient protection.

### Ecosystem examples

Adapt the pattern to the target workspace's build and test runner so violations fail automatically:

- **Java** — Use ArchUnit (`@AnalyzeClasses` / `@ArchTest`) to confine a third-party SDK to its adapter package, and pair it with `law-of-demeter`, Checkstyle (for example `ImportControl` or `IllegalImport`) or Error Prone to catch call-chain leaks, forbidden imports and bug patterns:

  ```java
  @AnalyzeClasses(packages = "com.example.app")
  class ArchitectureBoundaryTest {
      @ArchTest
      static final ArchRule vendor_sdk_stays_in_adapter = noClasses()
          .that().resideOutsideOfPackage("..adapter.vendor..")
          .should().dependOnClassesThat().resideInAPackage("com.vendor.sdk..");
  }
  ```

- **Rust** — Verify workspace crate dependency direction with `cargo tree -p <core-crate> --edges normal` (excluding dev-dependencies from production direction checks) and lock rules down with integration boundary tests such as `tests/architecture_boundaries.rs` (crate/module direction and forbidden imports) and `tests/domain_language.rs` (keeping infrastructure or vendor terms out of domain APIs). Pair them with `law-of-demeter` and the repository's verification runner during verification.

- **Python / JS-TS** — Confine external libraries and UI/IO layers with `import-linter` contracts in Python or ESLint `no-restricted-imports` rules in JS/TS:

  ```toml
  [tool.importlinter]
  root_package = "app"

  [[tool.importlinter.contracts]]
  name = "Vendor SDK stays in adapters"
  type = "forbidden"
  source_modules = ["app.domain", "app.use_cases"]
  forbidden_modules = ["vendor_sdk"]
  ```

  ```json
  {
    "rules": {
      "no-restricted-imports": [
        "error",
        {
          "patterns": [
            {
              "group": ["vendor-sdk", "vendor-sdk/*", "../ui/*", "../io/*"],
              "message": "Keep external SDKs and UI/IO layers outside domain modules."
            }
          ]
        }
      ]
    }
  }
  ```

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

- Place supporting functions near and preferably below their callers, moving from the main idea to finer details.

- Preserve behavior and respect the language's definition and initialization order when arranging code.

- Use names and structure to explain the implementation. Do not add explanatory implementation comments. Preserve required public API documentation, legal notices and tool directives.

For example, put the invoice summary operation first. Keep the item-counting and display helpers nearby in the order the reader encounters them.

## Implement the agreed behavior

Use the approved scope, existing contracts and the project's language conventions. For standalone implementation, check the affected paths and report the results. When a workflow supplies a verification step, perform those checks there.

### Names and responsibilities

- Use domain vocabulary and meaningful units. Prefer `timeoutSeconds` to `timeout` when the unit would be ambiguous. Let context carry its share of the name, as in `customer.address`.
- Name operations for their effects and constants for their meaning. For example, `sendInvoices(pendingInvoices)` and `MAX_DELIVERY_ATTEMPTS` explain what changes and what limits it.
- Keep a function at one level of detail. When branches multiply or nest, separate independent decisions, name complex conditions such as `isEligibleForDiscount(order)` and use early returns where they clarify the flow. Prefer positive conditions.
- Before adding another branch for the same alternatives, find the owner of that decision. Share behavior that changes for the same reason. Keep independent concepts separate even when they currently look alike.
- Extract a helper when it names a useful concept. Use a strategy, factory or other pattern only when it clarifies a concrete variation.

### Inputs and effects

- Prefer no arguments for an operation on owned state, one for a transformation and two for a natural pair. Reconsider the responsibility at three inputs. Keep a longer signature only for a compelling contract or project requirement.
- Group a circle's coordinates into a center point and pass the radius separately. Avoid bundles of unrelated values and hidden global dependencies.
- Replace ambiguous flags for distinct actions with named operations. Return transformation results directly when the language and contract allow.
- Separate queries from commands. Preserve required atomic operations and expose their effects. Express necessary ordering by passing one result into the next operation.

### Objects and data structures

- Use a plain data structure when callers only need values. A data transfer object (DTO) can carry fields across a boundary. Map it to domain values where the external representation or validation rules differ. Keep transport details there.
- Place decisions with the object or module that owns the rules. For example, ask an order to cancel itself. A caller that reads the status and then sets it to cancelled can bypass the cancellation policy.
- Expose only the queries and updates callers need. Prefer immutable values. Check that getters, setters and references to mutable collections cannot bypass the rules.
- Convert untrusted input at the owning boundary. Apply the same constraints to alternate constructors, deserialization and updates. Let downstream code rely on the validated value.

### Missing values and null safety

- Decide whether each input is required or optional. Reject missing required values at entry. Represent valid absence explicitly using the language's conventions so callers can handle it once.
- Distinguish an omitted field from an explicit `null` when the contract assigns different meanings. For example, an update can leave an omitted nickname unchanged and clear it on `null`.
- Return an empty collection for a successful search with no matches. Keep an unavailable result or a failed search distinguishable from zero matches.

### Error handling

- Follow the project's exception or error conventions. Keep recovery separate from the successful path. Handle a failure where a meaningful response is possible. Otherwise propagate it with its cause.
- Distinguish a domain rejection from an infrastructure failure. Translate dependency errors at the adapter when callers need a stable contract. Preserve the distinction with error types or stable codes that callers can use. Never classify failures by parsing display text.
- Include the failed operation and safe context. Keep sensitive details out of public errors.
- For a multi-step write, commit related changes together where possible. If an external effect cannot roll back, record enough to reconcile it before retrying. Keep the original failure visible if cleanup also fails.
- Pair acquisition with scoped cleanup on every exit, including cancellation. Release only what the operation owns. For a transfer, make the point where the recipient assumes cleanup explicit. Stream large inputs or limit outstanding work when accumulation can exhaust resources.

### Concurrency and thread safety

- When work can overlap, identify who owns each mutable resource and which readers and writers can share it. Prefer immutable snapshots or a single owner where practical.
- Prevent a race between a check and its update. For example, reserve the last seat with a conditional write and check its outcome. A process-local lock cannot protect against writers in other processes.
- Keep critical sections small. If multiple locks are necessary, acquire them in a consistent order to prevent deadlocks. Avoid waiting on external work or invoking unknown callbacks while holding a lock.
- Give background work an owner that observes failures, handles cancellation and waits for completion before releasing shared resources.
