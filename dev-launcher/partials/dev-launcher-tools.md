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
| `clean-skillcraft` | Composable Clean Code, Java/Rust development, Markdown writing and `AGENTS.md` skills CLI (`generate`, `check-brief`, `install`, `update`) | Include when the project uses the Java/Rust or writing skill workflow | `clean-skillcraft` CLI & installed `SKILL.md`s |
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
