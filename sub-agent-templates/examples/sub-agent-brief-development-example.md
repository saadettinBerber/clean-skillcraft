# Development sub-agent brief examples

These examples show dispatch-ready briefs for Parallel Red, Parallel Green, an unbiased Refactor pass and a Blind-read check. Each fenced block starts at byte 0 with `/`, stays self-contained with zero plan or decision-file references and carries no unresolved placeholders.

## Example 1 — Parallel Red

````markdown
/rust-developer-red D3-alex · Y2-red — Reject duplicate invoice finalization

**Task** Write a failing test on the base commit proving that finalizing an already finalized invoice returns `InvoiceError::AlreadyFinalized` without altering its timestamp or totals, capture failure evidence and stop without editing production code.

Do not open unlisted plans, decision files or external sources. If required evidence lies outside the read boundary, report which link could not be verified to the owner.

- **Workspace** worktree `../wt-d3-y2-red`, branch `feat/d3-y2-red`, base commit `4f8a21c`
- **Delivery** local only
- **Read scope** `src/billing/invoice.rs`, `src/billing/error.rs`, `tests/invoice_lifecycle.rs` and helpers they call.
- **Write scope** `tests/invoice_lifecycle.rs` only.
- **Acceptance criteria** Calling `finalize(now)` a second time on a finalized invoice fails with `InvoiceError::AlreadyFinalized` and leaves `finalized_at` and `total_cents` unchanged. Out of scope: draft validation and PDF rendering.
- **Test boundary** Public `Invoice::finalize` method tested through `tests/invoice_lifecycle.rs`; no internal field visibility changes.
- **Decisions & rationale** Return a dedicated domain error instead of silently succeeding — Why: idempotent swallowing hides double-submission bugs in upstream billing callers (basis: domain rule, accounting auditability).
- **Constraints** Keep production code untouched — Why: the Red step must isolate the failing behavior before implementation (basis: workflow invariant, Red/Green separation). Evidence: `git diff --name-only` lists only `tests/invoice_lifecycle.rs`.
- **Verification** Run `cargo test --locked --test invoice_lifecycle`. Success for Red means the new test compiles and fails specifically because the second `finalize` succeeds or overwrites state.
- **Red** Finalize a valid invoice at `t1`, call `finalize(t2)` with `t2 > t1`, assert `Err(InvoiceError::AlreadyFinalized)` and assert `finalized_at() == Some(t1)`.
- **Handoff** Report the exact failure output, base commit `4f8a21c` and test commit (or patch if blocked) to the orchestrator for Green dispatch.

Report the result, evidence, verified revision, commits and open items for each criterion. Do not edit shared plans.
````

## Example 2 — Parallel Green

````markdown
/rust-developer-green D3-alex · Y2-green — Reject duplicate invoice finalization

**Task** Implement the minimum production change that satisfies the verified Red test for duplicate invoice finalization, run tests and checks on the same revision, commit locally and stop before refactoring.

Do not open unlisted plans, decision files or external sources. If required evidence lies outside the read boundary, report which link could not be verified to the owner.

- **Workspace** worktree `../wt-d3-y2-green`, branch `feat/d3-y2-green`, base commit `7c91e04` (includes verified Red commit `9a2d1b0`)
- **Delivery** local only
- **Read scope** `src/billing/invoice.rs`, `src/billing/error.rs` and `tests/invoice_lifecycle.rs`.
- **Write scope** `src/billing/invoice.rs` and `src/billing/error.rs` only. Do not weaken or edit `tests/invoice_lifecycle.rs`.
- **Acceptance criteria** Second `finalize(now)` returns `Err(InvoiceError::AlreadyFinalized)` and preserves original `finalized_at` and `total_cents`. Draft-to-finalized transition continues to succeed unchanged.
- **Decisions & rationale** Guard inside `Invoice::finalize` before mutating fields — Why: keeping the state transition invariant in the aggregate prevents callers from duplicating checks (basis: coding principle, encapsulation / Tell, Don't Ask).
- **Constraints** Never mutate `finalized_at` before checking the existing state — Why: partial writes corrupt finalized records on error (basis: architecture invariant, atomic state transition). Evidence: test assertion on `finalized_at() == Some(t1)`.
- **Verification** Run `cargo test --locked --test invoice_lifecycle` and `cargo clippy --locked --all-targets -- -D warnings` on the exact same revision; zero warnings allowed.
- **Green** Red handoff: `tests/invoice_lifecycle.rs::rejects_duplicate_finalization` fails at `4f8a21c` because the second call returns `Ok(())`. Add `AlreadyFinalized` variant if absent and reject early when already finalized. Fix failures and repeat tests and check on the same revision until both pass, then commit.
- **Refactor** Deferred to `R1` after Y3 completes.
- **Handoff** Return passing test and clippy output, verified revision and Green commit hash to the orchestrator.

Report the result, evidence, verified revision, commits and open items for each criterion. Do not edit shared plans.
````

## Example 3 — Unbiased Refactor brief

````markdown
/rust-refactoring R1 — D3-alex Y1, Y2, Y3

- **Intent** — Keep invoice lifecycle transitions clear, cohesive and free of duplicated state guards across draft, finalized and voided states.
- **Changes** — `4f8a21c..c8e320a` touching `src/billing/invoice.rs`, `src/billing/error.rs` and `tests/invoice_lifecycle.rs`; edit mode; branch `refactor/d3-r1` in worktree `../wt-d3-r1`; delivery: local only.
- **Constraints** — Preserve all public method signatures and existing error variants — Why: downstream ledger callers match exhaustively on `InvoiceError` (basis: architecture invariant, public API stability).
- **Sources** — Read-only `kb` bank `principles` (`KB_NO_UPDATE_CHECK=1`) for coding principles and smell checks.
- **Scope** — Read scope: `src/billing/` and `tests/invoice_lifecycle.rs`; write scope: `src/billing/invoice.rs`, `src/billing/error.rs` and `tests/invoice_lifecycle.rs`.
- **Verification** — `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings` and `cargo test --locked --test invoice_lifecycle`; zero warnings allowed.
````

## Example 4 — Blind-read brief

````markdown
/clean-code-test-readability BR-03 — billing/invoice lifecycle suite

- **Mode** — read-only; write scope: none
- **Read scope** — `tests/invoice_lifecycle.rs` and reachable code in `src/billing/invoice.rs` and `src/billing/error.rs`
- **Report** — List the behaviors you infer strictly from the tests and code, any unclear or ambiguous assertions, and exact file/line evidence for each point.
````
