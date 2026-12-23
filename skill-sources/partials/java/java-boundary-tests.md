### Java architectural and co-change tests

Express durable layer/port dependency direction and third-party SDK confinement as automated architecture tests, and add co-change/parity tests that fail whenever a new variant, DTO, or registry entry is added without updating its counterpart.

**Java 11+ / JUnit 5 (ArchUnit)**:

```java
// Java 11+ / JUnit 5 (ArchUnit)
@AnalyzeClasses(packages = "com.example.app")
class ArchitectureBoundaryTest {
    @ArchTest
    static final ArchRule vendor_sdk_stays_in_adapter = noClasses()
        .that().resideOutsideOfPackage("..adapter.vendor..")
        .should().dependOnClassesThat().resideInAPackage("com.vendor.sdk..");

    @ArchTest
    static final ArchRule domain_does_not_depend_on_adapters = noClasses()
        .that().resideInAPackage("..domain..")
        .should().dependOnClassesThat().resideInAPackage("..adapter..");
}
```
