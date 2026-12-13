### Concurrency and thread safety

- When work can overlap, identify who owns each mutable resource and which readers and writers can share it. Prefer immutable snapshots or a single owner where practical.
- Prevent a race between a check and its update. For example, reserve the last seat with a conditional write and check its outcome. A process-local lock cannot protect against writers in other processes.
- Keep critical sections small. If multiple locks are necessary, acquire them in a consistent order to prevent deadlocks. Avoid waiting on external work or invoking unknown callbacks while holding a lock.
- Give background work an owner that observes failures, handles cancellation and waits for completion before releasing shared resources.
