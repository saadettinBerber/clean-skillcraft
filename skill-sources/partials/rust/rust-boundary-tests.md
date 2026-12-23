### Rust architectural and co-change tests

Express module/crate dependency direction and forbidden imports with integration boundary tests such as `tests/architecture_boundaries.rs` (crate/module direction and forbidden imports) and `tests/domain_language.rs` (keeping infrastructure or vendor terms out of domain APIs). Verify production crate dependency edges with `cargo tree -p <core-crate> --edges normal` (excluding dev-dependencies from production direction checks).

Add automated co-change/parity tests that fail whenever a registered variant, command, or catalog entry falls out of sync with its handlers, serialization schemas, or contracts.
