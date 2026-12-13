## Check dependency boundaries

- **Module direction** — Trace imports and public signatures against the intended dependency direction. Look for cycles, access to internals and unnecessary coupling that spreads a local change across modules.
- **Third-party dependencies** — Identify the vendor types, defaults and errors that callers rely on. Translate them at the integration boundary when they would leak into business rules. Add an adapter only for a concrete need.

For example, if a storage library changes its missing-key error, the storage integration should absorb that change. Callers should still distinguish a missing record from an unavailable store.
