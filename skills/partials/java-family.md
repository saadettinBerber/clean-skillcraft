## Java family

---

**Role names in this skill stand for these Java skills, commands and conventions.**

| Role | Java |
|---|---|
| Research skill | `java-thinking-before-coding` |
| Planner | `java-planner` |
| Plan review | `java-plan-review` |
| Refactoring skill | `java-refactoring` |
| Developer | `java-developer` |
| Orchestrator | `java-orchestrator` |
| Next-step skill | `java-next-step` |
| Change check | `java-check` |
| Final check | `java-final` |
| Second book | Effective Java TR: [effective-java-tr](https://github.com/saadettinBerber/effective-java-tr), page files `data/pages/page-N.js`, translated through Item 34 (p.167) |
| Types | Classes, records, enums and interfaces |
| Test | A JUnit 5 method; `@DisplayName` holds a Turkish sentence of the behavior |
| Source reference | `File.java:42` |
| Build | Maven |

- **Change check (`java-check`):** A local command that checks only the Java code changed since `HEAD`, or since a given commit with `--since`, so old debt stays out of the way. It runs Checkstyle rules (method length, parameter count, negative conditions, command-query separation, class size, test rules) and the Law of Demeter check. `--class` widens it to whole changed classes.
- **Final check (`java-final`):** Runs once when the work ends, over every class the branch changed. Error Prone finds compile-time bug patterns; PIT mutation testing finds code the tests do not really check. It needs Maven and leaves `pom.xml` untouched. When the branch did not start from the default branch, run `java-final <base>`.
- **Missing command:** When a command is not installed, explain what it does and ask the user which checks take its place.
- **Untranslated items:** Cite later Effective Java items from the English original as `Effective Java, Item N` and say they are untranslated.
