---
name: concurrency-clean
description: Perform a read-only concurrency safety, synchronization and lifecycle risk audit (Clean Code Ch. 13) backed by verified primary-source citations. Distinct from clean-code-coding, which implements fixes, and from clean-code-cited-review, which runs a broad critique. Use directly or from an orchestrator or reviewer when auditing shared mutable state, synchronization, atomicity, cancellation or resource lifecycles.
---

# Concurrency & lifecycle Clean Code audit

Audit the requested diff, module or design strictly through the **concurrency safety and lifecycle risk** lens (Clean Code Ch. 13) with verified primary-source citations. Trace every credible overlapping execution path and resource lifetime from acquisition to final release.

## Focused audit questions

- **Shared mutable ownership:** Which mutable resources are shared across threads, tasks or processes, and who owns synchronization or immutability guarantees?
- **Check-then-act & atomicity:** Can two concurrent callers pass the same guard, lose an update or observe partial state—and is a process-local lock erroneously protecting cross-process state?
- **Locking & deadlock risk:** Are critical sections minimal, acquired in a consistent order, and free from external I/O or unknown callbacks while holding locks?
- **Background work & cancellation:** Does every spawned task/worker have a clear owner that observes failures, propagates cancellation and awaits completion before releasing shared state?
- **Lifecycle & resource bounds:** Where can partial failure leave inconsistent data, or where can queues, memory, handles or disk usage grow unbounded under load?
- **Scope focus:** Focus strictly on concurrency, atomicity, partial failure, integrity, resource growth and disposal; skip unrelated naming or formatting findings.

{{include:skill-sources/partials/clean-code/concurrency.md}}

{{include:skill-sources/partials/clean-code/lifecycle.md}}

{{core}}
