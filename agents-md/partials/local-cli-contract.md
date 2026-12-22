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
