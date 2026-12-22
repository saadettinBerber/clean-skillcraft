## Trace the risks of a change

Within the assigned role, follow the affected operation from acquisition through its last visible effect. Select only credible risks. For each, identify what must stay true, who protects it and what evidence would reveal a regression.

| Risk | Question |
|---|---|
| Partial failure | If step two fails after step one commits, which effects remain? What makes rollback, compensation or a retry safe, even if recovery itself fails? |
| Concurrent access | Can two callers pass the same check, lose an update or observe incomplete state? Where does the operation become atomic? |
| Data integrity | Do imports, updates and recovery preserve the same relationships and values? What prevents a partial write from replacing valid data? |
| Resource growth | What grows with input size, elapsed time or repeated work? What bounds the queue, retained memory, open handles or disk usage under load? |
| Ownership and disposal | Who owns each acquired resource, when does ownership transfer and who releases it exactly once on success, failure or cancellation? Can another caller still be using it? |
