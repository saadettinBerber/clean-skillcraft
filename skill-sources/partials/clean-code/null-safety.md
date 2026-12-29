### Missing values and null safety

- Decide whether each input is required or optional. Reject missing required values at entry. Represent valid absence explicitly using the language's conventions so callers can handle it once.
- **Special Case Pattern** (Clean Code Ch. 7, pp. 109–110): when missing or exceptional state represents a valid normal flow, return or configure a Special Case object that encapsulates default behavior so callers avoid repetitive missing-value branches.
- **Don't pass `null`** (Clean Code Ch. 7, pp. 111–112): never pass `null` as a mode selector or sentinel into internal methods. Use distinct operations, explicit optional types, or valid defaults instead.
- Distinguish an omitted field from an explicit `null` when the contract assigns different meanings. For example, an update can leave an omitted nickname unchanged and clear it on `null`.
- Return an empty collection for a successful search with no matches. Keep an unavailable result or a failed search distinguishable from zero matches.
