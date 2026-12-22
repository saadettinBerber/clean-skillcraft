---
name: agents-md-dev-launcher
description: Create, update or audit root and nested AGENTS.md guides for projects using the dev-launcher developer toolchain ecosystem (kb, coding-principles, clean-software-concerns, clean-skillcraft, law-of-demeter, check-it, dsh-bridge, notion-page). Report findings without editing during a review.
---

# Author or audit AGENTS.md with dev-launcher tools

This skill extends `agents-md` with verified `dev-launcher` ecosystem discovery and tool-selection rules. Include only tools actually relevant to the target repository, link each tool's own skill or guide instead of duplicating flags, never auto-install or auto-update tools, and stay read-only during a review.

# Author or audit AGENTS.md

Use this skill to create, update or audit a repository's root and nested `AGENTS.md` guides. Workflow selection and harness configuration belong to `development-setup`. Active work items, execution order and merge standards belong to `decision`.

- For a **review or audit**, stay read-only: report findings with locations and proposed fixes, then stop without editing files.
- For **create or update**, research the repository first, clarify unverified policies and defaults in short grouped questions, then edit only the requested `AGENTS.md` file(s) and leave production code, tests, plans and the project's decision file untouched.

## Research the codebase

- Clarify the question, constraints, and unknowns. Read relevant project instructions.
- Find the entry points and responsible modules. Use architecture notes to orient yourself, then verify the code.
- Search filenames, symbols, and domain terms. Read matches in context and let findings guide the next search.
- Trace callers, data flow, dependencies, and configuration to establish which implementation runs.
- For a relevant constraint, follow a concrete invalid action to the code that prevents or detects it. Look for paths around that protection, including alternate callers and concurrent writes where relevant.
- Compare implementation, tests, and documentation. Consider alternate paths and failure cases.
- Challenge assumptions with counterevidence. Trace a concrete case and use the smallest safe check that distinguishes explanations.
- When a search misses, reconsider terms, scope, ignored files, and dynamic references before claiming absence.
- End the investigation when evidence answers the question. In a standalone inquiry, report the conclusion, locations, checks and uncertainty without editing files. For a design or plan, use that evidence in the requested output.

## Write for the reader

---

**Write project documents and agent briefs in plain Markdown. Read and verify the Markdown directly, without rendering or exporting HTML.**

Preserve the existing language and layout when updating a record unless the user asks for a change. For new records or missing conventions, follow the project style first and use these defaults where it leaves a choice.

- Start decision summaries, research notes and item plans with a single `#` title. Put any summary in the body. Keep the required slash command first in agent briefs.
- Omit YAML front matter, renderer-specific directives and embedded HTML. Use ordinary headings, links, lists, tables and fenced code blocks.
- Use concise Turkish. Explain an unfamiliar identifier beside its first use. Preserve commands, conditions, exceptions, evidence and order.
- Use a short heading for a group of related decisions. Put single facts on their own lines with bold labels. Keep all content visible without collapsible sections.
- Use a narrow table when rows share the same fields. Use bullets for independent rules and numbers for ordered actions. Keep each condition with its action.
- State a decision once. Link long reasoning, validation evidence and agent instructions from the relevant step. Omit unused sections and empty placeholders.
- Check that the document still conveys every applicable requirement.

## Project sources

---

**Apply Clean Code principles in every project. Let the user and the project identify the sources.**

- Use names that reveal intent, focused responsibilities and explicit boundaries. Keep related behavior together, dependencies visible and tests readable.
- When a scoped development or refactor brief limits access, use only its supplied rules, evidence and any read-only sources it explicitly lists. Otherwise resolve each topic independently from the current conversation, applicable `AGENTS.md` and the project's decision file (explicit path from the prompt or `AGENTS.md`, otherwise an existing decision file, defaulting to `docs/decision.md` only when creating a new file). Respect explicit task choices and the scope of project rules. Ask about an unresolved conflict only if it affects the decision.
- A decision file, external reference and knowledge bank are all optional. Never create a file just to discover sources. With no specified source, use the code, tests and these principles. Distinguish observations from inferences and state any consequential gaps.
- If a selected source is unavailable, report the gap. Continue independent work without inventing a replacement, citation or bank alias.

**Verify only the selected references.**

- **Enduring software concerns (any store)** — Treat the project's software-concerns store (Markdown, ADR, wiki, knowledge bank or custom store) as read-only by default during normal tasks: report staleness or code contradictions without editing it. Only authorized maintenance updates the store, and every add, update or remove must pass four checks: (1) code and test alignment (remove or update orphaned references on delete/rename), (2) link, dependency and index integrity (no broken links, missing nodes or dangling references; index kept in sync), (3) conflict and duplication check against existing concerns, and (4) running any configured validator or rebuild step without hand-editing derived views.
- **Markdown, ADR, wiki or URL** — Read the relevant section and linked definitions. Cite the actual path or URL, heading and revision where relevant. Follow incoming references to assess impact.
- **Knowledge bank** — For a selected `kb` source, verify the actual registered `<bank>` name in the host environment or repository; never invent or guess bank aliases.
  - Use the exact read and impact commands: `kb <bank> top --json`, `search "<text>" --json`, `list --json`, `show <id> --full --json` (`--full` is required to read the rule text, not just metadata), `depends-on <id> --json`, `dependents <id> --json` (repeat for transitive impact), `stale --json` and `missing --json`. Parse stdout JSON, and set `KB_NO_UPDATE_CHECK=1` if stderr update notices interfere.
  - Follow the three-tier split: (1) concise principle bank for day-to-day Clean Code, SOLID, naming, LoD, test and refactoring rules; (2) project software-concerns bank (paired with its in-repo Markdown `index.md` when present) for enduring domain rules, cross-module contracts and concurrency or lifecycle invariants — map the four-point gate to `kb`: run `kb <bank> stale --json` and `show <id> --full --json` against current code and tests (1), check `missing --json`, `depends-on <id> --json` and `dependents <id> --json` plus index sync (2), check `search "<text>" --json` for conflicts/duplication (3), and regenerate via `kb <bank> render` without hand-editing `html/` (4); cite `<bank>/<id>`; (3) full books or specifications only when deeper rationale is needed.
  - Keep normal tasks read-only: report `stale` nodes or code contradictions without editing the bank, and never edit generated `html/`. Authorized bank maintenance follows the bank's maintenance rules and regenerates with `kb <bank> render`.
  - For enduring software concerns, the project's decision file (explicit path from the prompt or `AGENTS.md`, otherwise an existing decision file, defaulting to `docs/decision.md` only when creating a new file) may point to the bank under `Kaynaklar`. Keep rule text, enforcement choices and evidence out of the decision summary.

## Local CLI and launcher contract

---

**Document every project-local launcher or CLI runner in `AGENTS.md` so agents invoke it safely without guessing flags or bypassing guardrails.**

- **Purpose and commands by job** — State what the tool owns and why agents must prefer it over raw commands (such as manual `java -jar` or `docker`). Group concise, verified commands by job and point to `--help` or a linked reference guide for the full flag surface.
- **Agent flags and non-interactive guardrails** — Specify machine-readable output flags (such as `--json`), global flag placement rules (before or after the subcommand), and an explicit ban on human-only interactive TUIs or pagers.
- **Safety modes and mutation gates** — Distinguish local, read-only remote and read-write remote modes. For remote mutations, enforce the gate: preview (`--dry-run`) → user confirmation → explicit confirmation flag. List permanently blocked remote actions explicitly.
- **Exit codes and missing-tool rule** — Record each tool's verified exit-code meanings (for example: `0` success, `1` runtime or check failure, `2` invalid input, configuration or environment; safety-gated CLIs may use `3` for policy, confirmation or safety denial, while static analyzers may use `3` for incomplete analysis). If a documented tool is missing or unavailable, report the gap; never invent rules or fake outputs, and ask before self-updating when update notices appear.

| Symptom / Code | Fix |
|---|---|
| `<recurring non-obvious error or exit code>` | `<verified recovery step or escalation>` |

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
- **Root-cause classification before editing** — Separate true defects from legitimate or constrained shapes before changing code:
  - True defects: encapsulation leak or message chain, hybrid class, or feature envy.
  - Legitimate or constrained cases: pure data structure or DTO (such as a `record`), fluent API or builder, legacy class debt or external contract constraint, and suspected false alarm (verify with `--show-allowed --only` and record line and reason).
- **Required fixes** — Apply the smallest design fix at the owning boundary:
  - Move behavior to the rule owner (*Tell, Don't Ask*).
  - Simplify stream, lambda and method-reference chains so they delegate to the owner.
  - Remove bypassing getters or setters on hybrid classes, or convert the type to a pure DTO/`record` only when it carries no domain behavior.
  - Keep a narrow read interface only for unavoidable UI or reporting boundary reads.
  - Query the project's selected coding-principles source (for example `kb <bank> search` and `show <id> --full --json` when using a knowledge bank) to justify classification and design decisions; if unavailable, record the gap without inventing rules.
  - Escalate fixes that require an external contract, threshold or business-rule change to the product owner; pause only the affected step and continue independent ready work.
- **Forbidden workarounds** — Never split chains into temporary, local or loop variables or helpers to hide origin; never add blind forwarding getters; never weaken tests; and never add unapproved or undocumented suppressions.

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

## Structure root and nested `AGENTS.md`

---

**Ground every rule, path, command and tool in verified repository evidence. Omit irrelevant sections and never invent commands or policy.**

### Root `AGENTS.md` sections

Include only sections backed by the project. Keep deep procedures in linked guides rather than pasting full skill bodies or long prose.

1. **Documents and decisions** — Link the project's decision file (verified path, defaulting to `docs/decision.md` only when new), active plans, the domain glossary/dictionary and enduring software concerns or living engineering records regardless of store (plain Markdown, ADRs, wiki, knowledge bank or custom store, paired with an entry-point/index when present). Use approved glossary terms consistently; never edit the glossary silently, and propose a one-line definition at task end for missing terms. Distinguish autonomous behavior-preserving technical choices within scope from changes requiring product-owner confirmation (business rules, thresholds, defaults, permissions or error behavior). Link each nested module `AGENTS.md`.
   - **Concerns authority and location** — Declare the canonical store/path, keep it read-only by default during normal work (report staleness or code contradictions without mutating), and state who/when may mutate it.
   - **Four-point add/update/remove consistency & freshness gate** — Require every authorized add, update or remove to verify: (1) code and test alignment (every cited file, symbol, config or behavior matches current code/tests; remove or update orphaned references on delete/rename), (2) link, dependency and index integrity (no broken links, missing nodes or dangling incoming/outgoing references; index/taxonomy kept in sync), (3) conflict and duplication check (no silent contradiction or duplicate rule with existing concerns), and (4) configured validator/rebuild step (run any configured validator or derived-view generator and verify clean output; never hand-edit generated outputs).
2. **Architecture, language and module boundaries** — Name the language version, encoding and build guide. State who owns business rules versus UI, transport or I/O adapters. For durable boundary and dependency rules, document **executable architectural constraints** (prefer structure and automated architecture tests or static gates over prose-only conventions; add or update the gate when a boundary is introduced), include 1–2 concise **few-shot workspace examples** tailored to the repository's actual stack and modules, and record an explicit gap whenever a rule has no automated check yet. Mirror production packages in tests and forbid tests or ad-hoc `main()` files in production source trees. Record FIRST expectations, the fake/lambda-before-mock hierarchy and failure handling (investigate root cause first; pause only affected work and continue independent ready work).
3. **Development sources and local tools** — Point to the **Project sources** contract and the **Local CLI and launcher contract** rather than duplicating them. Record verified source locations, commands and tool/bank aliases (verified in the environment when used) in a narrow table (`Source or tool | Access / command | When to use`) covering project concerns/principle stores, local launchers/CLI runners and troubleshooting or tech-stack guides. State what each included tool serves and at which stage it is used, and link detailed flags to the tool's own skill or guide instead of duplicating them. Never auto-install or auto-update missing tools; record them as gaps and suggest installation to the user without inventing rules or fake results.
4. **Skill workflow** — Use a narrow table (`Stage | Skill | What it does`) covering the active stages: research, planning, plan review, plan formatting (`plan-formatter`), standalone sub-agent brief drafting (`sub-agent-brief` / `sub-agent-brief-development`, alongside `plan-formatter` when used), orchestration, isolated Red (`*-developer-red`), isolated Green (`*-developer-green`), sequential Red+Green (`*-developer`), refactoring (`*-refactoring`) and blind reading (`clean-code-test-readability`). Note session-start skill selection and language separation (for example English sub-agent prompts versus the project's user/document language).
5. **Sub-agent brief rules** *(optional when sub-agents are used)* — State the `/` first-character rule (`/<skill> <id> — <English title>`), self-contained briefs with inline rationale drawn from all applicable selected sources, a placeholder-free dispatch gate, explicit `local` vs `push` delivery boundaries, isolation from plans and the project's decision file, read vs write scope separation, concise unbiased Refactor briefs (`Intent`, `Changes`, optional `Constraints`, optional read-only `Sources`, `Scope`, `Verification`), and blind reading using tests and code only (no plans, decision files or hidden rationales). Name the prompt composer or validator command if the repository uses one.
6. **Development workflow, Git discipline and verification** — Record branch naming (ban tool-name branch prefixes), staging verification (`git diff --cached`), commit hooks and limits, atomic Conventional Commits (Red `test` before Green `feat`/`fix`), author/committer checks (`git var GIT_AUTHOR_IDENT` / `git var GIT_COMMITTER_IDENT`; never rewrite to an agent identity), push verification (`git ls-remote` vs `git rev-parse HEAD`), branch protection (no force-push; protect `main` and shared branches) and worktree cleanup. Document inner-loop checks, scope flags (such as `--since`, `--class --since`, `--strict`), short offline fallback wrappers, the **Law of Demeter and static-analysis findings** rules and explicit verified-versus-unverified reporting.

### Nested module `AGENTS.md`

For multi-module repositories, keep module guides short and link back to the root `AGENTS.md` in the opening line instead of duplicating shared language, encoding, Git or verification rules.

- **Project Structure & Module Organization** — source layout, packages, entry point and build outputs.
- **Build, Test, and Run** — verified module-local commands and runtime arguments.
- **Coding Style & Naming Conventions** — indentation, naming, logger convention and module boundaries.
- **Testing Guidelines** — test directory, naming, determinism, fixtures and critical scenarios.
- **Commit & PR Guidelines** *(only when module-specific)* — extra review, screenshot or operational notes beyond the root rules.
- **Security & Configuration Tips** — secrets, private registry credentials, local runtime configs and log redaction.

### Authoring and read-only audit

- **Verify before writing:** Confirm every file path, script, command, flag and local tool against the repository. Mark unverified or unavailable tools explicitly.
- **Preserve what works:** When updating an existing `AGENTS.md`, keep valid local rules, language and layout. Flag contradictions with code, build manifests or CI before changing policy.
- **Keep scope tight:** Edit only the requested `AGENTS.md` file(s). Leave production code, tests, plans and the project's decision file untouched.
- **Read-only audit:** When asked to review or audit `AGENTS.md`, report concrete findings with exact locations, impact and proposed fixes, then stop without editing files. Check for: missing sections, stale commands or paths, duplicated root rules in nested modules, contradictions with code, unverified or guessed source paths or tool aliases, prose-only architectural or dependency rules that lack an automated structural/test gate (and lack an explicit gap note), missing concerns authority rule (read-only default vs authorized mutation), missing 4-point add/update/remove consistency and freshness gate, missing contradiction-reporting rule, missing CLI non-interactive/safety-mode/exit-code guardrails, and missing LoD or incomplete-analysis rules.

## Interactive setup interview (create or update)

---

**Run this workflow only when creating or updating `AGENTS.md`. Skip it completely in read-only review or audit mode.**

### Step 1 — Silent evidence scan first

Inspect the repository before asking the user anything:

- Read build manifests, module layout, scripts, CI workflows, existing `AGENTS.md` files, `docs/` entries and representative tests.
- Never ask for facts already verified in the repository (such as language version, existing module names, scripts or tool configs).
- During an update, list verified contradictions, stale rules or gaps before asking which policy to keep or change.

### Step 2 — 3 short grouped Q&A rounds with recommended defaults

Ask concise grouped questions with a recommended default for each item so the user can accept or override quickly. Skip any group already settled by the request or verified repository evidence.

#### Group 1 — Scope, `docs/` layout & language

- **Mode and preservation:** Create new guide(s) or update existing one(s); during an update, state which existing rules are preserved versus fixed *(default: preserve valid local rules, fix only verified stale or contradictory items)*.
- **File scope:** Single root `AGENTS.md` or root plus nested module `AGENTS.md` files *(default: match verified single-module vs multi-module layout; link back to root from nested files)*.
- **`docs/` artifacts and authority:** Confirm verified paths (or opt-out) for the project decision file *(default when new: `docs/decision.md`)*, active plans (`docs/plans/`, temporary vs kept), enduring software concerns store and mutation authority *(default: read-only during normal work; authorized edits only in approved maintenance/closure steps)*, domain glossary *(default when new: `docs/DICTIONARY.md`)*, and build, architecture or tech-stack guides.
- **Language split:** Confirm prose language for user replies and project docs versus code, branch names and sub-agent prompts *(default: match existing repo language; if mixed, keep project docs/user replies in the project's human language and code, branch names and sub-agent prompts in English)*.

#### Group 2 — Knowledge sources, deterministic tools & architectural constraints

- **Active knowledge tiers:** Confirm which sources are active and verified (principle bank, software-concerns catalog/store, primary books, language or UI guides) *(default: include only verified sources; mark unavailable ones as gaps)*.
- **Deterministic coding and verification tools:** Confirm each relevant tool's status as mandatory, optional or recorded gap — change-focused multi-tool runner, Law of Demeter analyzer, brief validator, project-local CLIs, and coverage or mutation gates *(default: keep verified local checks mandatory where already wired, optional otherwise, and never auto-install missing tools)*.
- **Architectural constraints:** Confirm which durable architectural and dependency rules are already enforced mechanically (architecture tests, crate/module boundary checks, static linters) versus currently prose-only *(default: cite verified automated gates; record every prose-only durable rule as an explicit gap rather than presenting it as enforced)*.

#### Group 3 — Parallel workflow, Git discipline & decision boundaries

- **Execution and parallelism:** Solo/sequential work versus parallel worktrees with sub-agent orchestration, isolated Red/Green versus sequential developer roles, conflict policy *(default: stop-and-report on conflicts)*, and concurrency or delivery boundaries (`local` vs `push`).
- **Git and push policy:** Direct push to target branch versus feature branches and pull requests, branch naming convention, active hooks, and private-repo or log-redaction rules *(default: match verified repo protection and hook setup; no force-push, no tool-name branch prefixes, verify author/committer identity)*.
- **Decision boundaries:** Confirm autonomous behavior-preserving technical choices versus changes requiring product-owner approval *(default: autonomous within scope for behavior-preserving engineering choices; ask for business rules, thresholds, defaults, permissions, error behavior or doc-code contradictions)*.

### Step 3 — Brief confirmation & scoped write

- Summarize the selected sections, defaults and recorded gaps concisely for quick confirmation when any policy choice was uncertain or changed.
- Edit only the requested `AGENTS.md` file(s); leave production code, tests, plans and the project's decision file untouched.
- Route active work items, execution order and merge standards to `decision`, and workflow selection or harness configuration to `development-setup`.

## dev-launcher toolchain ecosystem

---

**Use `dev-launcher-cli` in read-only mode to discover installed ecosystem tools; document only the tools relevant to the target repository and never install or update tools automatically.**

### Discovery and non-mutation rule (`dev-launcher-cli`)

- `dev-launcher` is a cross-platform developer toolchain manager. The desktop app (`launcher-app`) is human-only; agents use headless `dev-launcher-cli` with `--json`.
- Read-only discovery commands: `dev-launcher-cli list --json`, `dev-launcher-cli show <id> --json`, `dev-launcher-cli status --json`, `dev-launcher-cli doctor --json`, and `dev-launcher-cli config get --json`.
- Never rely solely on `dev-launcher-cli` status flags. Pair `dev-launcher-cli list --json` and `dev-launcher-cli status --json` with actual `PATH` verification (`command -v <binary>`), because `external` entries may report as installed without a runnable binary on `PATH` (for example, a local checkout of `check-it` not yet on `PATH`), and some tool IDs differ from executable names (for example, `dsh-bridge` → `dshctl`).
- Verify registered `kb` bank aliases directly from `${XDG_DATA_HOME:-$HOME/.local/share}/knowledge-bank` (`kb` has no list-banks subcommand); never guess bank aliases.
- Mutating commands (`install`, `update`, `uninstall`, `tool add|edit|reset|remove`, `config set`) require explicit user approval. Never auto-install or auto-update tools during `AGENTS.md` authoring or auditing; report missing or outdated tools instead.

### Ecosystem tools

| Tool ID | Purpose / What it serves | When to include in a project's `AGENTS.md` | Detailed contract |
|---|---|---|---|
| `kb` (`knowledge-bank`) | Query and maintain Markdown knowledge banks (`top`, `search`, `list`, `show --full`, `depends-on`, `dependents`, `stale`, `missing`, `render` with `--json`; set `KB_NO_UPDATE_CHECK=1` in agent calls) | Include when the project uses a principle or software-concerns bank | `kb` skill / `--help` |
| `coding-principles` | Day-to-day Clean Code, SOLID, naming, LoD, testing and refactoring principle bank linked into `kb` (verify registered host bank alias, e.g. `principles` or `coding-principles`) | Include as Tier 1 design/review/refactor reference | `kb` queries |
| `clean-software-concerns` | Shared software-concerns taxonomy (`catalog` bank) and maintenance rules (`rules.md`) | Include when maintaining or cross-checking project concerns | `kb` + `rules.md` |
| `clean-skillcraft` | Composable Clean Code, Java/Rust development, Markdown writing and `AGENTS.md` skills CLI (`generate`, `install`, `update`) | Include when the project uses the Java/Rust or writing skill workflow | `clean-skillcraft` CLI & installed `SKILL.md`s |
| `law-of-demeter` | Law of Demeter and hybrid-class static analyzer for Java (with compiled classes/classpath) and supported Rust slices (`0` clean, `1` violation, `2` error, `3` Rust incomplete) | Include for Java or supported Rust codebases | `law-of-demeter` skill / `--help` |
| `check-it` | Change-focused multi-tool code check CLI orchestrator (`--since`, `--class`, `--strict`; `0` clean, `1` mandatory violation, `2`/skipped tool error) | Include when the project configures a `.check-it` verification gate | repo config + `--help` |
| `dsh-bridge` (`dshctl`) | DeepSeek Harness session bridge CLI (`health`, `sessions`, `new`, `send`, `wait`, `approvals`, `read`) | Include only when the project runs orchestrated sub-agent sessions through DSH | linked handoff guide / `--help` |
| `notion-page` | Standalone offline Notion-style HTML renderer for Markdown notes | Include when rendering `kb` banks (`kb <bank> render`) or Notion-style HTML documentation | `notion-page` skill / `--help` |

### Binding ecosystem concerns tools to the 4-point gate

- When a project tracks enduring software concerns with `clean-software-concerns` (`rules.md`), `kb` and `notion-page`, bind the 4 generic add/update/remove consistency and freshness checks to the optional `Knowledge bank` adapter in **Project sources** (do not duplicate its full `kb` flag reference here).
- Keep `kb` banks read-only during normal tasks; run authorized rebuilds via `kb <bank> render` (backed by `notion-page` when configured) and never hand-edit generated `html/`.

### Interview profile (Group 2 — knowledge sources, deterministic tools & architectural constraints)

- In create or update mode (skip in read-only review or audit mode), during the inherited interview's **Group 2 (knowledge sources, deterministic tools & architectural constraints)**, present the verified ecosystem tools (`kb`, `coding-principles`, `clean-software-concerns`, `clean-skillcraft`, `law-of-demeter`, `check-it`, `dsh-bridge`/`dshctl`, `notion-page`) together with their `dev-launcher-cli`, `command -v <binary>` and `${XDG_DATA_HOME:-$HOME/.local/share}/knowledge-bank` verification state as a concise default profile.
- Have the user confirm which subset is **mandatory**, **optional**, **recorded as a gap** (for example, expected by the repository but missing from `PATH`), or **excluded** for this repository before writing `AGENTS.md`.
- Document `check-it` and `law-of-demeter` as deterministic architectural and quality constraint gates alongside mechanically enforced workspace boundary tests (for example, crate/module dependency checks or architecture boundary tests), keeping prose-only rules marked as gaps and keeping exit codes and incomplete-analysis rules distinct rather than treating skipped or partial runs as passes.

### Authoring and audit rules for `dev-launcher` projects

- Pair `dev-launcher-cli list --json` and `dev-launcher-cli status --json` with `command -v <binary>` (accounting for `external` entries such as a local checkout of `check-it` and differing executable names such as `dsh-bridge` → `dshctl`) and inspect `${XDG_DATA_HOME:-$HOME/.local/share}/knowledge-bank` for registered `kb` bank aliases (also as the fallback when `dev-launcher-cli` is unavailable); include **only** the subset confirmed for the target repository.
- When `kb` is used, verify registered `<bank>` aliases from `${XDG_DATA_HOME:-$HOME/.local/share}/knowledge-bank` (never guessed; `kb` has no list-banks subcommand), ensure `KB_NO_UPDATE_CHECK=1` is noted for agent calls, enforce the read-only default versus authorized `kb <bank> render` and never-hand-edit-`html/` rules, and confirm `AGENTS.md` maps the 4 generic concerns checks to the `Knowledge bank` adapter.
- State each included tool's purpose, when to use it, and link to its own skill or CLI contract instead of pasting its full flag reference into `AGENTS.md`.
- For any required tool that is not installed, missing from `PATH`, or outdated, record the gap and suggest installing or updating it via `dev-launcher` without running mutating commands automatically. During a read-only audit, report status-vs-`PATH` mismatches, guessed `kb` aliases, missing status classifications, and missing constraint gates, then stop without editing files.
