### Missing values and null safety

- Decide whether each input is required or optional. Reject missing required values at entry. Represent valid absence explicitly using the language's conventions so callers can handle it once.
- Distinguish an omitted field from an explicit `null` when the contract assigns different meanings. For example, an update can leave an omitted nickname unchanged and clear it on `null`.
- Return an empty collection for a successful search with no matches. Keep an unavailable result or a failed search distinguishable from zero matches.
