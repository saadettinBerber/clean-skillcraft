## Enforce architectural constraints automatically

Turn durable architectural and design rules into enforced constraints instead of relying on memory. Prefer compile-time structure first, automated boundary tests or static checks second, and record any remaining manual rule as an explicit enforcement gap.

- **Structure over convention (Clean Code, Ch. 17, G27, p. 301)** — Prefer compile-time structures that force compliance over naming or prose conventions that rely on discipline. Enforce boundaries with types, module or crate visibility (for example package-private, `pub(crate)` or internal modules) and narrow abstract contracts rather than comments or style reminders.
- **Guard the boundary with a test (Clean Code, Ch. 8, p. 120)** — A boundary rule that lives only in documentation erodes over time. Express durable dependency and layering rules as automated architecture tests or static checks so the test suite protects the boundary on every run, not memory.
- **Add constraints early** — Introduce the architecture test or boundary gate when the dependency or module boundary is first created, while the reference count is still one. Adding enforcement retroactively after callers scatter costs far more and invites carve-outs.
- **Explicit gaps over silent prose** — When a durable architectural rule has no automated check yet (missing tool, legacy debt or an unverified edge), record it explicitly as a known enforcement gap with its reason and follow-up instead of treating prose alone as sufficient protection.

### Ecosystem examples

Adapt the pattern to the target workspace's build and test runner so violations fail automatically:

- **Java** — Use ArchUnit (`@AnalyzeClasses` / `@ArchTest`) to confine a third-party SDK to its adapter package, and pair it with `law-of-demeter`, Checkstyle (for example `ImportControl` or `IllegalImport`) or Error Prone to catch call-chain leaks, forbidden imports and bug patterns:

  ```java
  @AnalyzeClasses(packages = "com.example.app")
  class ArchitectureBoundaryTest {
      @ArchTest
      static final ArchRule vendor_sdk_stays_in_adapter = noClasses()
          .that().resideOutsideOfPackage("..adapter.vendor..")
          .should().dependOnClassesThat().resideInAPackage("com.vendor.sdk..");
  }
  ```

- **Rust** — Verify workspace crate dependency direction with `cargo tree -p <core-crate> --edges normal` (excluding dev-dependencies from production direction checks) and lock rules down with integration boundary tests such as `tests/architecture_boundaries.rs` (crate/module direction and forbidden imports) and `tests/domain_language.rs` (keeping infrastructure or vendor terms out of domain APIs). Pair them with `law-of-demeter` and the repository's verification runner during verification.

- **Python / JS-TS** — Confine external libraries and UI/IO layers with `import-linter` contracts in Python or ESLint `no-restricted-imports` rules in JS/TS:

  ```toml
  [tool.importlinter]
  root_package = "app"

  [[tool.importlinter.contracts]]
  name = "Vendor SDK stays in adapters"
  type = "forbidden"
  source_modules = ["app.domain", "app.use_cases"]
  forbidden_modules = ["vendor_sdk"]
  ```

  ```json
  {
    "rules": {
      "no-restricted-imports": [
        "error",
        {
          "patterns": [
            {
              "group": ["vendor-sdk", "vendor-sdk/*", "../ui/*", "../io/*"],
              "message": "Keep external SDKs and UI/IO layers outside domain modules."
            }
          ]
        }
      ]
    }
  }
  ```
