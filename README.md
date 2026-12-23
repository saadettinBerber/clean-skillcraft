# clean-skillcraft

Composable Clean Code, language-family development and Markdown writing skills with a generator and local installer CLI.

## Skill Families

- **Skill authoring** — [`skill-crafting`](skills/skill-crafting/SKILL.md)
- **Project setup and decisions** — [`development-setup`](skills/development-setup/SKILL.md), [`agents-md`](skills/agents-md/SKILL.md), [`agents-md-dev-launcher`](skills/agents-md-dev-launcher/SKILL.md), [`decision`](skills/decision/SKILL.md), [`plan-formatter`](skills/plan-formatter/SKILL.md)
- **Sub-agent briefs** — [`sub-agent-brief`](skills/sub-agent-brief/SKILL.md), [`sub-agent-brief-development`](skills/sub-agent-brief-development/SKILL.md)
- **Research & design:** `codebase-research`, `thinking-before-coding`
- **Clean Code foundations:** `clean-code-principles`, `clean-code-formatting`, `clean-code-test-readability`, `clean-code-tests`, `clean-code-coding`
- **Refactoring** — `clean-code-production-refactoring`, `clean-code-test-refactoring`, `clean-code-refactoring`
- **Java family:** `java-thinking-before-coding`, `java-planner`, `java-plan-review`, `java-developer`, `java-developer-red`, `java-developer-green`, `java-refactoring`, `java-orchestrator`, `java-next-step`
- **Rust family:** `rust-thinking-before-coding`, `rust-planner`, `rust-plan-review`, `rust-developer`, `rust-developer-red`, `rust-developer-green`, `rust-refactoring`, `rust-orchestrator`, `rust-next-step`
- **Writing** — `simple`, `readable`, `basic-make-notes`, `turkish-writing`
- **Markdown documents** — `markdown-page`, `generate-markdown`, `generate-markdown-with-review`, `visual-verification`
- **Source verification** — `verified-notes`, `verified-notes-reviewer`
- **Human-only shortcuts** — [`confirm-understanding`](skills/confirm-understanding/SKILL.md), [`verify-and-ship`](skills/verify-and-ship/SKILL.md), [`clean-code-cited-review`](skills/clean-code-cited-review/SKILL.md), [`review-recent-work`](skills/review-recent-work/SKILL.md), [`swarm-dispatch`](skills/swarm-dispatch/SKILL.md), [`audit-concerns`](skills/audit-concerns/SKILL.md), [`ask-ss`](skills/ask-ss/SKILL.md) (explicitly invoked only; `disable-model-invocation: true`)
- **Focused Clean Code cited audits (`<topic>-clean`)** — [`first-clean`](skills/first-clean/SKILL.md), [`constraints-clean`](skills/constraints-clean/SKILL.md), [`solid-clean`](skills/solid-clean/SKILL.md), [`demeter-clean`](skills/demeter-clean/SKILL.md), [`errors-clean`](skills/errors-clean/SKILL.md), [`smells-clean`](skills/smells-clean/SKILL.md), [`concurrency-clean`](skills/concurrency-clean/SKILL.md), [`naming-clean`](skills/naming-clean/SKILL.md), [`decision-clean`](skills/decision-clean/SKILL.md) (explicitly invoked only; `disable-model-invocation: true`; read-only cited audits deriving from `clean-code-cited-review`)

The [skill review](docs/skill-review.md) maps all 62 skills (2 direct sources and 60 generated) to their responsibilities and handoffs.

## Writing in plain Markdown

Use [`simple`](skills/simple/SKILL.md) to shorten an explanation while preserving meaning. [`readable`](skills/readable/SKILL.md) adds grouping and ordering for instructions. For example, “Explain why the export failed” calls for `simple`. “Turn the recovery steps into a checklist” calls for `readable`.

To select a skill in ChatGPT, type `@` and search for its name. In Codex CLI and the IDE extension, type `$simple` or open `/skills`. See [OpenAI’s guide to invoking skills](https://learn.chatgpt.com/docs/build-skills).

The [ten writing skills](docs/skill-review.md#markdown-ve-yazım) adapt the [Notion Styles workflows](https://github.com/saadettinBerber/notion-styles-page/tree/f9f2958/skill) to ordinary Markdown. The document is ready to use as a `.md` file. A preview is optional for layout checks. Source review belongs to the two verification skills.

## Writing skills for this repository

Use `skill-crafting` to create, revise or review a skill. Explain why its name matches the task, what it inherits and what the Decorator adds. For example, a request to review a test should make clear whether the agent may edit it.

The [skill design core](skill-sources/cores/skill-design.md) defines naming and responsibility boundaries. The [Decorator template](skill-sources/templates/skill-crafting.template.md) adds this repository’s workflow and includes the [verification steps](skill-sources/partials/crafting/skill-verification.md). The [architecture tests](src/generate/architecture.rs) check generated names and paths, ordering, ownership and composition.

## Design and implementation

[Clean Code principles](skills/clean-code-principles/SKILL.md) combine the [core](skill-sources/cores/clean-code-principles.md) with [SOLID](skill-sources/partials/clean-code/solid.md), [design simplicity](skill-sources/partials/clean-code/design-principles.md), [dependency boundaries](skill-sources/partials/clean-code/dependency-boundaries.md), language-neutral [architectural constraints](skill-sources/partials/clean-code/architectural-constraints.md) and [lifecycle risks](skill-sources/partials/clean-code/lifecycle.md). Generate this skill before formatting and its descendants.

For example, consider two customers trying to book the last seat.

- [Design](skills/thinking-before-coding/SKILL.md) identifies which operation must be atomic and who owns the seat count.
- [Implementation](skills/clean-code-coding/SKILL.md) makes the outcome explicit and protects the update against competing writers.
- [Test selection](skill-sources/partials/clean-code/design-tests.md) checks both responses and the final number of bookings.
- [Production refactoring](skills/clean-code-production-refactoring/SKILL.md) preserves that guarantee. Use [code smells](skill-sources/partials/clean-code/code-smells.md) and [complexity](skill-sources/partials/clean-code/complexity.md) to investigate concrete risks. Apply the project's own thresholds when available.

## Test writing and refactoring

[Writing behavior tests](skills/clean-code-tests/SKILL.md), [refactoring tests](skills/clean-code-test-refactoring/SKILL.md) and the cited read-only audit [`first-clean`](skills/first-clean/SKILL.md) share [FIRST](skill-sources/partials/clean-code/first.md). The [independent readability review](skills/clean-code-test-readability/SKILL.md) stays separate.

Test the same behavior across supported environments. Control machine-specific inputs such as home directories and time zones. Where the contract varies by platform, state the expected difference and report which cases actually ran.

Use [production refactoring](skills/clean-code-production-refactoring/SKILL.md) to simplify code with the tests fixed. Use [test refactoring](skills/clean-code-test-refactoring/SKILL.md) to improve existing tests with production code fixed. [Combined refactoring](skills/clean-code-refactoring/SKILL.md) covers both at one planned point with one baseline and one report.

For example, a local file named `HTTP 429.pdf` can fail to open. In [Red](skill-sources/partials/development/developer-red.md#red), contrast this failure with an actual rate limit. In [Green](skill-sources/partials/development/developer-green.md#green), preserve the error kind through the event that the UI receives. During [refactoring](skill-sources/partials/clean-code/refactor-common.md), trace both paths and check whether the UI can still distinguish them when the wording changes.

The [development brief](sub-agent-templates/partials/development-brief.md#prepare-an-assigned-brief) covers a journey, a slice or the assigned Red or Green step. [`sub-agent-brief`](skills/sub-agent-brief/SKILL.md) prepares general-purpose sub-agent briefs under the shared [brief contract](sub-agent-templates/partials/brief-contract.md), while [`sub-agent-brief-development`](skills/sub-agent-brief-development/SKILL.md), [`plan-formatter`](skills/plan-formatter/SKILL.md) and orchestrators share the [refactor brief](sub-agent-templates/partials/agent-prompts.md#refactor-brief) for Java and Rust. It stays concise and unbiased, giving the domain intent, change range, optional constraints and opt-in read-only project sources (such as `kb` banks) rather than preconceived traces or assumptions. A reviewer can follow a dependency beyond the files assigned for editing, subject to the stated read limits. [Independent reading](skill-sources/partials/development/plan-free-reading.md) stays blind to the plan.

## Source Structure

- `skill-sources/cores/` — language-neutral cores (`clean-code-principles`, `decision-management`, `plan-formatting`, `sub-agent-brief`, `skill-design`, `plan-review`, `orchestrator`, `next-step`, `verify-and-ship`, `swarm-dispatch`)
- `skill-sources/partials/`, `sub-agent-templates/partials/`, `agents-md/partials/`, `dev-launcher/partials/` — shared fragments (`research`, `planner`, `plan-templates`, `developer-scope`, `developer-red`, `developer-green`, `developer-sequential`, `refactoring`, `brief-contract`, `agent-prompts`, `development-brief`, `plan-free-reading`, `agents-md-standard`, `agents-md-interview`, `local-cli-contract`, `dev-launcher-tools`, `law-of-demeter`, `architectural-constraints`, `sources`, `closure`) and language family tables/additions (`java-*`, `rust-*`)
- `skill-sources/partials/clean-code/architectural-constraints.md` — language-neutral core embodying "team rules live in the codebase, not memory": compile-time structure and exhaustiveness (G27 — closed types + exhaustive dispatch without silent catch-all fallbacks), automated architectural boundary and co-change/parity tests (Ch. 8), deterministic static gates, adding constraints early during design/planning, and recording explicit gaps. Consumed by `clean-code-principles` (and all descendants), `thinking-before-coding` (and descendants `java-thinking-before-coding`, `java-planner`, `rust-thinking-before-coding`, `rust-planner`), `agents-md` (and `agents-md-dev-launcher`), and `constraints-clean`.
- Language-edge ISP split (production/static constraints vs test-side boundary and co-change/parity tests):
  - `skill-sources/partials/java/`: [`java-architectural-constraints.md`](skill-sources/partials/java/java-architectural-constraints.md) (compile-time exhaustiveness with Java 21+ `sealed` + `default`-less pattern-matching `switch` and Java 17–20 note, `package-private` visibility, and static gates: `law-of-demeter`, Checkstyle, Error Prone; for `java-developer-green`, `java-developer`, `java-refactoring` — Red-only excluded) and [`java-boundary-tests.md`](skill-sources/partials/java/java-boundary-tests.md) (Java 11+ / JUnit 5 ArchUnit boundary tests and co-change/parity tests; for `java-developer-red`, `java-developer`, `java-refactoring`)
  - `skill-sources/partials/rust/`: [`rust-architectural-constraints.md`](skill-sources/partials/rust/rust-architectural-constraints.md) (compile-time exhaustiveness with Rust `enum` + wildcard-less `match`, private/`pub(crate)` visibility, `cargo tree`, and static gates: `law-of-demeter`; for `rust-developer-green`, `rust-developer`, `rust-refactoring` — Red-only excluded) and [`rust-boundary-tests.md`](skill-sources/partials/rust/rust-boundary-tests.md) (integration boundary tests `tests/architecture_boundaries.rs` and `tests/domain_language.rs`, co-change/parity tests, and `cargo tree`; for `rust-developer-red`, `rust-developer`, `rust-refactoring`)
- `skill-sources/templates/`, `sub-agent-templates/templates/`, `agents-md/templates/`, `dev-launcher/templates/` — decorator templates combining cores and partials (`sub-agent-templates/examples/`, `agents-md/examples/`, and `dev-launcher/examples/` hold reference examples)
- Storage-agnostic 4-point software-concerns consistency & freshness gate — shared across `agents-md/`, `sources.md`, `closure.md` and `law-of-demeter.md`, with the `kb` binding owned once in `sources.md` and referenced/demonstrated in `dev-launcher/`
- `docs/skill-decorator.md` — decorator layering guide

## Planning a change

Use [`development-setup`](skills/development-setup/SKILL.md) to choose a workflow for a project. It extends [codebase research](skills/codebase-research/SKILL.md) with a read-only assessment of project checks, [development standards](skill-sources/partials/development/development-standards.md) and [resource limits](skill-sources/partials/development/resource-guidance.md). On explicit request it also configures supported project settings and verifies which agents load them.

Use [`agents-md`](skills/agents-md/SKILL.md) to create, update or audit root and nested `AGENTS.md` guides grounded in verified repository evidence, including executable language-neutral [architectural constraints](skill-sources/partials/clean-code/architectural-constraints.md) (with explicit gaps for prose-only rules), local tools (such as a project-local CLI runner), skill workflows, Git discipline and verification exit codes; create and update runs clarify unverified policies through the [3-group setup interview](agents-md/partials/agents-md-interview.md). See the [example `AGENTS.md` template](agents-md/examples/agents-md-example.md). Use [`agents-md-dev-launcher`](skills/agents-md-dev-launcher/SKILL.md) when the repository uses the `dev-launcher` tool ecosystem (pairing `dev-launcher-cli` with `PATH` and `kb` bank verification, and presenting a Group 2 default profile); see the [example `dev-launcher` `AGENTS.md`](dev-launcher/examples/agents-md-dev-launcher-example.md).

Use [`decision`](skills/decision/SKILL.md) to create, update or validate the project’s choices. It extends the [decision management core](skill-sources/cores/decision-management.md) with the project summary, ID rules and development standards. Validation is read-only.

The [example decision file](docs/decision-example.md) shows the target, selected sources, development standards, open work, execution order and merge rules. The usernames, bank names and context limit are examples. New work uses `D<number>-<git-username>`. Each contributor numbers their own items. For example, `D1-ayse` and `D1-mert` have separate plans and briefs. Refactors appear alongside the work they cover.

[`plan-formatter`](skills/plan-formatter/SKILL.md) renders approved free-form engineering plans and agent briefs using the repository’s templates. A planning run follows: free-form planner (`java-planner` / `rust-planner`) → plan review (`java-plan-review` / `rust-plan-review`) → user approval → `plan-formatter` → orchestrator (`java-orchestrator` / `rust-orchestrator`). The planner can use a project decision file or an approved inline plan. The [decision template](skill-sources/partials/development/decision-format.md#decision-summary), research notes and item plans start with a Markdown heading. Agent briefs start with the skill command. [Read and review the Markdown directly](skill-sources/partials/development/document-style.md), without a separate HTML conversion step.

- [Project sources](skill-sources/partials/development/sources.md) — take guidance from the conversation, applicable `AGENTS.md` and the project's decision file (default `docs/decision.md`). Clean Code principles apply even without an external source or `kb`.
- [Constraint enforcement](docs/skill-review.md#kısıtlar-ve-korunma-yöntemleri) — keep the rule and its rationale in the designated concerns bank. The item plan or slice brief identifies the enforcement point and how to verify it. The decision summary can point to the bank.
- [Execution standards](skill-sources/partials/development/workflow.md) — choose worktree order and agent assignment separately. Planners and orchestrators use the same resource limits to schedule staggered starts or overlap independent work. Green includes the test and change-check loop. Every journey belongs to a planned refactor.
- [Project verification](skill-sources/partials/development/verification.md) — resolve commands and their scope from the project. The commands in the example apply to that project only. An undecided Final or mutation schedule preserves existing requirements without adding new runs.
- [Integration](skill-sources/cores/orchestrator.md#merge) — choose whether conflicts pause the merge or the orchestrator reconciles them using the plan and project concerns.

## CLI Commands

```bash
# Regenerate standalone SKILL.md files from cores, partials, and templates
cargo run --locked -- generate

# Check that all generated skills are up to date without writing
cargo run --locked -- generate --check

# Validate a sub-agent brief against the shared brief contract
cargo run --locked -- check-brief <path> [--role <auto|general|development|refactor|blind-read>] [--inline-method] [--json]
cargo run --locked -- check-brief --stdin [--role <auto|general|development|refactor|blind-read>] [--inline-method] [--json]

# Install skills into ~/.agents/skills (or custom --skills-dir targets)
cargo run --locked -- install [--source <dir>] [--skills-dir <dir>] [--force]

# Update the CLI binary, refresh installed skills, and retire removed skills
cargo run --locked -- update [--source <dir>] [--pull] [--root <dir>] [--skills-dir <dir>]
```

### Protecting local installations

Use a trusted checkout for `--source`. Both commands verify the Cargo package name and skill names before planning changes. An update with `--pull` repeats these checks after the fast-forward. A symbolic link at a source skill’s `SKILL.md` stops installation, even when its target is missing. This keeps a broken checkout from retiring the installed skill.

`install` checks generated documents with the running CLI. During `update`, the CLI builds the selected checkout and runs `generate --check` on a temporary copy of the binary. The Cargo output directory must be writable. The CLI keeps the verified bytes for the final comparison and stops if the build differs when the check finishes. This lets the new version add or retire generated skills. Changes to the planned source files during the build stop publication. If a generated document is missing or stale, run `cargo run --locked -- generate` in that checkout first.

The default skill location requires an absolute home directory in `USERPROFILE` on Windows or `HOME` elsewhere. When `update` discovers installations, any configured `CODEX_HOME` and `CLAUDE_CONFIG_DIR` must also be absolute. Invalid values stop discovery before the CLI creates a Cargo root or runs Git or Cargo. Passing `--skills-dir` skips discovery.

The CLI rejects an empty `CARGO_INSTALL_ROOT` or `CARGO_HOME` when it selects that variable for the install location. You can pass relative paths with `--root` and `--skills-dir`.

Every human-only skill whose `SKILL.md` frontmatter sets `disable-model-invocation: true` (18 total: `java-next-step`, `rust-next-step`, the seven shortcuts `confirm-understanding`, `verify-and-ship`, `clean-code-cited-review`, `review-recent-work`, `swarm-dispatch`, `audit-concerns`, `ask-ss`, and the nine `<topic>-clean` focused Clean Code cited audits `first-clean`, `constraints-clean`, `solid-clean`, `demeter-clean`, `errors-clean`, `smells-clean`, `concurrency-clean`, `naming-clean`, `decision-clean`) requires a nonblank UTF-8 file at `agents/openai.yaml`. A missing or linked configuration stops the installation before the CLI can remove a working copy.

Each skill has a `.clean-skillcraft-source.json` receipt with SHA-256 hashes. The CLI can migrate a matching `SKILL.md` without a receipt. It requires proof of ownership for an existing support file even when its contents match the package. Back up local work before using `install --force` to adopt untracked files or replace local edits. Unrelated notes stay in place.

A corrupt receipt stops the operation and the error identifies its path. Automatic discovery skips a root containing only another package’s valid records. Even with `--force`, the CLI refuses to replace a foreign package’s recorded skill or follow a skill directory link to an unrelated location. Links to the matching source skill remain read-only.

Automatic update discovery looks for evidence of an installation, such as a valid receipt or matching instructions. A skill name alone is insufficient. To update one installation, specify its directory explicitly.

```bash
cargo run --locked -- update --skills-dir "$HOME/.agents/skills"
```

Planning leaves missing skill directories untouched. During installation the CLI creates missing directories, locks the selected skill roots and rechecks the plan. On failure it removes empty directories it created. If another CLI process holds a lock, retry after it finishes. When a write or Cargo installation fails, the CLI attempts to restore the previous skills, receipts and executable. If a concurrent edit prevents restoration, check the error for a backup path.

The CLI keeps backups of files it replaces in the locked skill root, outside the individual skill directory. Backups in the same location share a temporary directory so each file does not need a separate open directory handle. Before restoring or cleaning up a backup, the CLI checks the directory identity and compares the file hash or exact link target. If another process replaces a watched directory at the same path or changes a published skill file’s permissions, the CLI preserves that change. If a moved installation root prevents the CLI from verifying a skill backup, it reports the verification failure. Check the moved root for recovery files before retrying.

The CLI rejects a symbolic link in place of the installation root’s `bin` directory or the installed executable. The CLI rechecks the locked installation root before publishing skills, before and after backing up the executable, and when Cargo returns. If the root changes, check the original directory for the backup name in the error message. The CLI also checks the identity of the `bin` directory before accepting a replacement or undoing it. At the end of publication, the installed file must match the verified build byte for byte, even if the CLI initially appeared current. On Unix it also requires at least one execute bit. An identical binary without execute bits triggers a reinstall. If that repair fails, rollback restores the original permissions when the contents still match.

If Cargo or verification fails, rollback checks the target against the expected build before restoring or removing it. If the file differs from both the previous and expected versions, the CLI preserves it and reports the backup location when available. Skill removal also rechecks ownership records and link targets under the lock.

Rollback covers errors returned during publication. A completed Git pull, Cargo bookkeeping, build artifacts and recovery after process interruption are outside its scope. Other programs can still edit files while the CLI holds a lock.

### Verifying CLI changes

Run the checks, unit tests and planner contract tests first. The all-target checks compile the integration tests without running them.

```bash
cargo fmt --all -- --check
cargo check --locked --all-targets
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --bin clean-skillcraft --test planning
```

Run the end-to-end tests last. They launch the CLI in temporary directories. Update scenarios use local stand-ins for Git, Cargo and the newly built CLI.

```bash
cargo test --locked --test cli --test check_brief --test update
```
