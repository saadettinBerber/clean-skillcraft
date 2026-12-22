### Java architectural constraints

Keep implementation types package-private by default so callers outside the package can depend only on intended contracts. Use ArchUnit (`@AnalyzeClasses` / `@ArchTest`) to confine a third-party SDK to its adapter package, and pair it with `law-of-demeter`, Checkstyle (for example `ImportControl` or `IllegalImport`) and Error Prone to catch call-chain leaks, forbidden imports and bug patterns:

```java
@AnalyzeClasses(packages = "com.example.app")
class ArchitectureBoundaryTest {
    @ArchTest
    static final ArchRule vendor_sdk_stays_in_adapter = noClasses()
        .that().resideOutsideOfPackage("..adapter.vendor..")
        .should().dependOnClassesThat().resideInAPackage("com.vendor.sdk..");
}
```
