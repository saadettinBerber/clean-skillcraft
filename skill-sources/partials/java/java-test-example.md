## Java behavior test example

For a cart with two products, verify which item remains. Use the project's actual API and test conventions.

```java
@Test
@DisplayName("Defter çıkarılınca sepette yalnızca kalem kalır")
void removingNotebookLeavesOnlyPen() {
    var cart = new Cart("notebook", "pen");

    cart.remove("notebook");

    assertEquals(List.of("pen"), cart.items());
}
```
