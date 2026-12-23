### Java compile-time and static constraints

Keep implementation types `package-private` by default so callers outside the package can depend only on intended contracts. For closed event, state, or command families, replace open hierarchies and runtime `Map<Class<?>, Consumer<?>>` dispatch plus silent fallback logging with closed types and compile-time exhaustive dispatch so adding a new variant breaks compilation in every consumer without polluting domain types with adapter concerns.

**Java 21+** (`sealed` types since Java 17; exhaustive pattern-matching `switch` without `default` since Java 21). On **Java 17–20**, keep `sealed` and enforce exhaustiveness with an abstract method on the sealed type or an `enum` `switch` without `default`:

```java
// Java 21+ (sealed types: Java 17+; exhaustive pattern-matching switch: Java 21+)
public sealed interface OrderEvent permits OrderCreated, OrderCancelled {}
public record OrderCreated(String orderId) implements OrderEvent {}
public record OrderCancelled(String orderId) implements OrderEvent {}

static String summarize(OrderEvent event) {
    return switch (event) {
        case OrderCreated created -> "created:" + created.orderId();
        case OrderCancelled cancelled -> "cancelled:" + cancelled.orderId();
    };
}
```

Pair compile-time constraints with `law-of-demeter`, Checkstyle (for example `ImportControl` or `IllegalImport`), and Error Prone to catch call-chain leaks, forbidden imports, and bug patterns.
