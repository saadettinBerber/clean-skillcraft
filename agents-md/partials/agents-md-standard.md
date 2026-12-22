## Structure root and nested `AGENTS.md`

---

**Ground every rule, path, command and tool in verified repository evidence. Omit irrelevant sections and never invent commands or policy.**

### Root `AGENTS.md` sections

Include only sections backed by the project. Keep deep procedures in linked guides rather than pasting full skill bodies or long prose.

1. **Documents and decisions** — Link the project's decision file (verified path, defaulting to `docs/decision.md` only when new), active plans, the domain glossary/dictionary and the software concerns bank paired with its in-repo `index.md` when present. Use approved glossary terms consistently; never edit the glossary silently, and propose a one-line definition at task end for missing terms. Distinguish autonomous behavior-preserving technical choices within scope from changes requiring product-owner confirmation (business rules, thresholds, defaults, permissions or error behavior). Link each nested module `AGENTS.md`.
2. **Architecture, language and module boundaries** — Name the language version, encoding and build guide. State who owns business rules versus UI, transport or I/O adapters. Mirror production packages in tests and forbid tests or ad-hoc `main()` files in production source trees. Record FIRST expectations, the fake/lambda-before-mock hierarchy and failure handling (investigate root cause first; pause only affected work and continue independent ready work).
3. **Development sources and local tools** — Point to the **Project sources** (`kb`) contract and the **Local CLI and launcher contract** rather than duplicating them. Require verified `<bank>` names paired with in-repo source paths in a narrow table (`Source or tool | Access / command | When to use`) covering `kb` banks, local launchers/CLI runners and troubleshooting or tech-stack guides. State what each included tool serves and at which stage it is used, and link detailed flags to the tool's own skill or guide instead of duplicating them. Never auto-install or auto-update missing tools; record them as gaps and suggest installation to the user without inventing rules or fake results.
4. **Skill workflow** — Use a narrow table (`Stage | Skill | What it does`) covering the active stages: research, planning, plan review, plan formatting (`plan-formatter`), orchestration, isolated Red (`*-developer-red`), isolated Green (`*-developer-green`), sequential Red+Green (`*-developer`), refactoring (`*-refactoring`) and blind reading (`clean-code-test-readability`). Note session-start skill selection and language separation (for example English sub-agent prompts versus the project's user/document language).
5. **Sub-agent brief rules** *(optional when sub-agents are used)* — State the `/` first-character rule (`/<skill> <id> — <English title>`), self-contained briefs, isolation from plans and the project's decision file, read vs write scope separation, concise unbiased Refactor briefs (`Intent`, `Changes`, optional `Constraints`, optional read-only `Sources`/`kb`, `Scope`, `Verification`), and blind reading using tests and code only. Name the prompt composer or validator command if the repository uses one.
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
- **Read-only audit:** When asked to review or audit `AGENTS.md`, report concrete findings with exact locations, impact and proposed fixes, then stop without editing files. Check for: missing sections, stale commands or paths, duplicated root rules in nested modules, contradictions with code, unverified or guessed `kb` bank aliases, missing `--full`/`stale`/`dependents` or read-only/contradiction rules, missing CLI non-interactive/safety-mode/exit-code guardrails, and missing LoD or incomplete-analysis rules.
