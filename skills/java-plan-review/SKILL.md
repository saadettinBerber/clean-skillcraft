---
name: java-plan-review
description: Review a Java plan before approval with several independent agents, each through one lens - names and tests, functions, classes and Effective Java, logic and logging - then check and merge their findings. Changes no file. Use when java-planner finishes a plan or when the user asks to review a Java plan.
---

# Review a Java plan

Review the plan, not the code: a weak name, a method with two jobs or a rule in the wrong class is cheapest to fix before any code exists. Change no file; `java-planner` applies the findings the user accepts.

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

## Read the plan

---

**Read `docs/decision.md`, `docs/plans/research.md`, every `docs/plans/D<n>.md`, the prompts in `docs/plans/sub-agent/` and the code the plan names.**

## Announce the review

---

**Before starting, say how many agents review and which lens each takes.**

| Lens | Looks at | Rules |
|---|---|---|
| Names and tests | Test names in the family's form, new type, function and field names, the test boundary | The **refactoring skill**'s Variable section; Clean Code chapter 2, chapter 9 and T1–T9 |
| Functions | Planned functions: one thing, arguments, level of abstraction, command or query, errors | The **refactoring skill**'s Function section |
| Types and the second book | Each changed type: its 25-word description, one concern node, cohesion; construction, access, immutability and composition | The **refactoring skill**'s Type section and the family's additions; the second book's references |
| Logic and logging | One decision per rule, boundaries treated alike, the plan's log lines | The **refactoring skill**'s Logic and Logging sections |
| Plan consistency (main agent) | Every acceptance criterion has a journey and a test; each red fails for a stated reason; each item names a standard from the `Geliştirme` table and its journeys follow their format, and its refactor and check places follow the standard; each prompt follows its `Ajan istemleri` row; no reading comes before the refactor it reads; each journey has a criteria table with evidence and a prompt that copies the journey, the test boundary and the touched types' rows from the plan without a difference; file ownership does not overlap; order follows prerequisites | The **planner**'s rules |

- **Size:** A plan with one or two items gets two agents: names, tests and functions; types, logic and logging. Three or more items get four agents, one per lens. When one lens has too much to read, split it further by item.
- **Runner:** Use the agents the user chose for this work. When none is set, ask: Claude Code sub-agents, DSH sessions through dsh-bridge, Paseo agents or another style.

## Brief each reviewer

---

**Each reviewer works alone, through its own lens only.**

- **Give:** As the `Plan inceleme` row says: the plan files, the code paths the plan names, its lens and the checklist sections it applies, copied into the brief, never a skill's path.
- **Withhold:** The planner's reasoning and the other reviewers' findings, so each review stays independent.
- **Ask for each finding:** Its place in the plan (`D2 · Y1 · Red`), its level, the rule with its page link, why it matters and the proposed change.
- **Evidence:** A finding needs a rule from the sources; taste alone is not a finding.
- **Format:** Review only the parts a journey's format in `Yolculuk biçimleri` lists; a part the format leaves out is not a finding. An item without a plan file is reviewed by its acceptance sentence and order.

## Merge the findings

---

**Check every finding yourself before it reaches the user; a report is not proof.**

- Merge duplicates and keep the clearest wording.
- Drop a finding whose place is not in the plan or whose rule the cited page does not support; say why it was dropped.
- Order by the cost of missing it: wrong behavior and misplaced rules first, then structure, then names.

## Report

---

**Show the findings with the plan, then stop.**

| Place | Level | Finding | Rule | Proposed change |
|---|---|---|---|---|

- Say how many findings each reviewer gave and how many were dropped.
- The user picks the findings to accept; the **planner** applies them and the plan goes to approval.

## Brief an agent

---

**A brief carries the whole task; the agent never reads a skill or a plan file to learn it.**

- **Standard:** Follow the `Ajan istemleri` table under `decision.md`'s `Standartlar`. Before `decision.md` exists, or when it has no row for the agent, use the default below.
- **Carries:** The task or question, its scope, the checklist it applies copied into the brief, and the report form.
- **Reads:** Only what the work itself reads: the files in its scope. The plan goes only to an agent whose work is the plan.
- **Skills:** An agent that can run the skill starts with its slash command; otherwise the brief carries the sections it applies, never the skill's path.

| Ajan | İstem ne taşır | Ajan neyi okur | Rapor |
|---|---|---|---|
| Geliştirici | Yolculuğun tamamı, test sınırı, dokunulan türler, ek kurallar; plansız işte dilimin kabul cümlesi, bilinenler, kapsam dışı | İstemdeki dosyalar ve onların doğrudan kullandığı türler | Her ölçüt satırı ya da kabul kanıtıyla, commit'ler, kalanlar |
| Refactor | İlk satır refactoring skill'i; kapsam, ölçütler, ek kurallar | Kapsamdaki kod ve testleri | Her ölçüt satırı kanıtıyla, commit'ler, kalan uyarılar |
| Araştırma | Soru, alan, aranacaklar | O alanın dosyaları ya da kaynağı | Gözlem ve çıkarım ayrı, dosya ve satırıyla |
| Plan inceleme | Mercek ve kontrol listesi bölümleri | Plan dosyaları ve planın andığı kod | Yer, düzey, bulgu, kural, öneri |
| Belgesiz okuma | Görev ve test okunurluğu kontrol listesi | Testler ve ulaştıkları kod; `docs/decision.md` ve `docs/plans/` yok | Okuduğu davranış |

## Effective Java references

---

**The second book's items the Java skills cite.**

Links follow `https://github.com/saadettinBerber/effective-java-tr/blob/main/data/pages/page-N.js`.

| Effective Java TR | Page |
|---|---|
| Item 1 static factory methods | p.5 |
| Item 2 builder | p.10 |
| Item 5 dependency injection | p.21 |
| Item 15 minimize accessibility | p.77 |
| Item 17 minimize mutability | p.83 |
| Item 18 composition over inheritance | p.91 |
| Item 28 lists over arrays | p.131 |
| Item 34 enums over int constants | p.162 |
| Item 75 failure-capture information, Item 77 don't ignore exceptions | Untranslated; cite the English original |
