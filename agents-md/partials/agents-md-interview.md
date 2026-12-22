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
