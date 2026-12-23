### Rust compile-time and static constraints

**Rust (standard across editions):** Represent closed event, state, or command families with an `enum` and exhaustive `match` without a wildcard `_ =>` catch-all so adding a new variant fails compilation at every consumer instead of falling through silently:

```rust
// Rust (standard across editions)
pub enum OrderEvent {
    Created { order_id: String },
    Cancelled { order_id: String },
}

pub fn summarize(event: &OrderEvent) -> String {
    match event {
        OrderEvent::Created { order_id } => format!("created:{order_id}"),
        OrderEvent::Cancelled { order_id } => format!("cancelled:{order_id}"),
    }
}
```

Keep module items private and prefer `pub(crate)` over `pub` so internal helpers cannot leak across crate boundaries. Verify workspace production crate direction with `cargo tree -p <core-crate> --edges normal` (excluding dev-dependencies), and pair with `law-of-demeter` and the repository's verification runner.
