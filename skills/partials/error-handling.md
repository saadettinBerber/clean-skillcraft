### Error handling

- Follow the project's exception or error conventions. Keep recovery separate from the successful path. Handle a failure where a meaningful response is possible. Otherwise propagate it with its cause.
- Distinguish a domain rejection from an infrastructure failure. Translate dependency errors at the adapter when callers need a stable contract. Include the failed operation and safe context. Keep sensitive details out of public errors.
- Release owned resources on every exit, including cancellation. Use scoped cleanup where available. Preserve consistent state when a step fails and keep the original failure visible if cleanup also fails.
