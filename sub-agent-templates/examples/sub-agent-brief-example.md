# General sub-agent brief examples

These examples illustrate standalone, dispatch-ready briefs for non-TDD tasks. Each fenced block starts at byte 0 with `/`, uses inline rationale from verified bases, separates read and write scopes and contains zero unresolved placeholders.

## Example 1 — Read-only architecture and security audit

````markdown
/codebase-research SEC-14 — Audit webhook signature verification path

**Task** Trace incoming webhook signature verification in the HTTP ingress module, identify bypass or replay risks and stop with a read-only findings report.

Work from this brief and the permitted read scope only. Do not open unlisted documents or external sources; if required evidence lies outside the read scope, report which item could not be verified.

- **Decisions & rationale**
  - Require constant-time digest comparison and timestamp skew validation — Why: variable-time comparisons leak signature bytes and missing skew checks allow captured requests to be replayed (basis: security constraint, HMAC webhook verification invariant).
  - Report findings by severity without proposing speculative rewrites — Why: the requester needs verified defect evidence before choosing a remediation scope (basis: project decision, audit-only pass).
- **Read scope** `src/http/webhook.rs`, `src/http/middleware/auth.rs` and `tests/webhook_auth.rs`, plus direct callers and crypto helpers they invoke. Exclude billing and deployment manifests.
- **Write scope** none (read-only audit).
- **Boundaries & non-goals** Do not edit files, rotate keys, run load tests or contact external webhook endpoints.
- **Delivery** local only (no commits or pushes; report inline).
- **Verification** Back every finding with exact file paths, line ranges and quoted expressions from the read scope. Run no mutating commands.
- **Report** Return a summary table of findings (severity, location, failure scenario, evidence), confirmed safe guards and any paths outside the read scope that could not be verified.
````

## Example 2 — Scoped research and documentation note

````markdown
/basic-make-notes DOC-07 — Document retry backoff behavior for queue workers

**Task** Write a standalone Markdown note explaining how queue workers classify transient errors and schedule retries, then stop without modifying code.

Work from this brief and the permitted read scope only. Do not open unlisted documents or external sources; if required evidence lies outside the read scope, report which item could not be verified.

- **Decisions & rationale**
  - Document exact retry delays and terminal error classes from current source code — Why: operators rely on this note during incident triage and stale numbers misdirect recovery actions (basis: software concern, operational accuracy).
  - Keep the note independent of internal planning context — Why: future readers should understand current behavior without chasing historical discussions (basis: domain rule, standalone documentation).
- **Read scope** `src/worker/retry.rs`, `src/worker/error.rs` and `tests/worker_retry.rs`.
- **Write scope** `docs/operations/worker-retry.md` only.
- **Boundaries & non-goals** Do not change retry constants, edit production or test code, or update other documentation files.
- **Delivery** local only (do not commit or push).
- **Verification** Cross-check every error variant, delay formula and max-attempt limit in the note against the read scope and confirm clean Markdown formatting with no broken relative links.
- **Report** State the written path, key behaviors documented, verified source citations and any edge case that remained unclear in the code.
````
