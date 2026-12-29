### Error handling

- Follow the project's exception or error conventions. Keep recovery separate from the successful path. Handle a failure where a meaningful response is possible. Otherwise propagate it with its cause.
- **Extract `try/catch` blocks & error handling is one thing** (Clean Code Ch. 3, pp. 46–47; Ch. 7, pp. 104–109): error handling is one job, so a function that handles errors does nothing else. Start with `try` and end with `catch`/`finally` — no mixed setup statements before `try`, no trailing logic after `catch`/`finally`, and no mutable control-flow flags threaded across `try`/`catch`/`finally`. Extract the happy-path body (and non-trivial recovery) into named helpers.
- Distinguish a domain rejection from an infrastructure failure. Translate dependency errors at the adapter when callers need a stable contract. Preserve the distinction with error types or stable codes that callers can use. Never classify failures by parsing display text.
- Include the failed operation and safe context. Keep sensitive details out of public errors.
- For a multi-step write, commit related changes together where possible. If an external effect cannot roll back, record enough to reconcile it before retrying. Keep the original failure visible if cleanup also fails.
- For scoped resource cleanup, ownership transfer, cancellation disposal, and bounded resource growth, follow the `lifecycle` risk trace rather than maintaining a separate cleanup checklist here.
