## Rust behavior test example

For a cart with two products, verify which item remains. Use the project's actual API and test conventions.

```rust
#[test]
fn removing_notebook_leaves_only_pen() {
    let mut cart = Cart::from(["notebook", "pen"]);

    cart.remove("notebook");

    assert_eq!(cart.items(), &["pen"]);
}
```
