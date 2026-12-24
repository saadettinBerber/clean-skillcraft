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
