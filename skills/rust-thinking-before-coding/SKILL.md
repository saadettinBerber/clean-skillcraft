---
name: rust-thinking-before-coding
description: Research a Rust change before coding with the codebase, the project's software-concerns bank, Clean Code TR and Effective Rust; announce the research plan, check business-logic consistency and propose a design. Use when the user invokes rust-thinking-before-coding.
---

# Think before coding with clean code

Keep the work at research and system design level. This skill ends with a reasoned design proposal.

## Research the codebase

- Clarify the question, constraints, and unknowns. Read relevant project instructions.
- Find the entry points and responsible modules. Use architecture notes to orient yourself, then verify the code.
- Search filenames, symbols, and domain terms. Read matches in context and let findings guide the next search.
- Trace callers, data flow, dependencies, and configuration to establish which implementation runs.
- Compare implementation, tests, and documentation. Consider alternate paths and failure cases.
- Challenge assumptions with counterevidence. Trace a concrete case and use the smallest safe check that distinguishes explanations.
- When a search misses, reconsider terms, scope, ignored files, and dynamic references before claiming absence.
- Stop when evidence answers the question. Report the conclusion, supporting locations, checks performed, and remaining uncertainty concisely.

## 1. Think Before Coding

**Don't assume. Don't hide confusion. Surface tradeoffs.**

**Before implementing:**

- State your assumptions explicitly. If uncertain, ask.
- If multiple interpretations exist, present them - don't pick silently.
- If a simpler approach exists, say so. Push back when warranted.
- If something is unclear, stop. Name what's confusing. Ask.

## Think in systems

- Define the intended behavior, constraints, invariants, and relevant edge cases.
- Identify which components own the behavior and how data and dependencies cross their boundaries.
- Prefer existing structures. Evaluate responsibility, cohesion, coupling, encapsulation, and testability.
- Separate business rules from infrastructure and construction from use where the design requires it.
- Consider Strategy, Template Method, Factory, Abstract Factory, Adapter, Decorator, Proxy, or Special Case when a concrete need supports them.
- Explain the chosen approach, alternatives, benefits, and added complexity. Keep the design proportional to the problem.

## Present the design

- Describe the current system, proposed changes, affected components, and open questions.
- State acceptance criteria and how the design can be verified. Keep the proposal concise enough to review before coding.

## Rust family

---

**Role names in this skill stand for these Rust skills, commands and conventions.**

| Role | Rust |
|---|---|
| Research skill | `rust-thinking-before-coding` |
| Planner | `rust-planner` |
| Plan review | `rust-plan-review` |
| Refactoring skill | `rust-refactoring` |
| Developer | `rust-developer` |
| Orchestrator | `rust-orchestrator` |
| Next-step skill | `rust-next-step` |
| Change check | `rust-check` |
| Final check | `rust-final` |
| Second book | Effective Rust: [effective-rust.com](https://effective-rust.com/), one page per item, in English |
| Types | Structs, enums and traits, with their `impl` blocks |
| Test | A `#[test]` function whose snake_case English name states the behavior; unit tests sit in the module's `#[cfg(test)] mod tests`, tests through the public API under `tests/` |
| Source reference | `src/file.rs:42` |
| Build | Cargo |

- **Change check (`rust-check`):** A local command that checks only the Rust code changed since `HEAD`, or since a given commit with `--since`, so old debt stays out of the way. It runs rustfmt and Clippy with Clean Code thresholds (function length, argument count, flag arguments, panics, printing, ignored results, wildcard imports). `--class` widens it to the whole changed files.
- **Final check (`rust-final`):** Runs once when the work ends, over everything changed since the branch's merge base, committed or not. It runs the whole test suite, then cargo-mutants, which finds code the tests do not really check. Surviving mutants are warnings, so it exits 1 only when it fails; a change to tests alone mutates nothing. It needs Cargo and cargo-mutants and leaves `Cargo.toml` untouched. When the branch did not start from the default branch, run `rust-final <base>`.
- **Missing command:** When a command is not installed, explain what it does and ask the user which checks take its place.
- **Second book:** Cite Effective Rust as `Effective Rust, Item N` with its page link. It is licensed CC BY-NC-ND 4.0: link and cite it; do not translate or copy its text.
- **Law of Demeter:** The `law-of-demeter` CLI reads only Java; check envy and navigation by hand.

## Announce the research plan

---

**Before the first search, say which sources you will read and how many sub-agents will help.**

- Write the plan as a table: source, what to look for, who reads it (`Ana ajan` or `Sub-agent n`).
- Give each independent area its own sub-agent, such as code and tests or the concerns bank, briefed as the `Araştırma` row says.
  - Keep the synthesis, book references and the design with the main agent.
  - When one area answers the question, use no sub-agent and say why.
- State the plan and start. Ask first only when the scope is unclear.

## Sources

---

**Ground every finding in the code, the project's concerns bank or the books.**

| Source | How to read | Link |
|---|---|---|
| Code and tests | The codebase research above | — |
| Project concerns bank | The `kb` skill: `search`, `show`, `dependents`, `stale` | [knowledge-bank](https://github.com/saadettinBerber/knowledge-bank) |
| Concern catalog | `kb catalog`: each concern area's questions and typical decisions | [clean-software-concerns](https://github.com/saadettinBerber/clean-software-concerns) |
| Clean Code TR | Page files `data/pages/page-N.js` | [clean-code-tr](https://github.com/saadettinBerber/clean-code-tr) |
| Second book | As the family table says | — |
| Logging guidance | OWASP Logging Cheat Sheet: events to log, event attributes, data to exclude, log injection | [OWASP](https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html) |

- **Bank:** Find the project's bank with `ls ~/.local/share/knowledge-bank/`. If there is none, say so; do not build one unasked.
- **Freshness:** Run `kb <bank> stale` before trusting a page about code.
- **Impact:** Follow `dependents` of every node the change touches; each one names code to check.
- **Logging:** Read the project's logging node and how the code logs today: library, levels, message format and request id. When the bank has no logging node, say so.

## Check business-logic consistency

---

**Each business rule is decided in one place, and every place that applies it agrees.**

- Find every place that decides or repeats the rule: code, tests, the concern node and its dependents.
- Report each disagreement as a finding:
  - The same rule written twice, or with different conditions. [G5, s.289](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-289.js)
  - Similar cases handled in different ways or under different names. [G11, s.292](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-292.js)
  - A boundary treated differently in two places. [G3, s.289](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-289.js)
  - The rule sitting where a reader would not look for it. [G17, s.295](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-295.js)
- Compare the concern node's responsibility and boundary with the code. When they differ, say which one is out of date.

## Map the types the change touches

---

**For every type the change will touch, say what it is for and which concern it serves.**

- **Types:** The family table names them, such as classes or structs.
- **Description:** Describe the type in about 25 words without "if", "and", "or", "but". A description that needs them shows a second responsibility. [Tek sorumluluk, s.138](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-138.js)
- **Concern:** Name the concern node it serves with `kb <bank> search`. A type serving two nodes, such as business logic and persistence, has two reasons to change; report it as a finding.

## Write the findings

---

**Write the findings in Turkish, in the format below.**

- **Style:** Frontmatter `title`, `ikon`, `ozet`. After each `##` heading comes `---` and one bold lead sentence; then short bullets or a table.
- **Evidence:** Each observation names its source: a source reference in the family's form, or a `kb` command and its result. Mark inferences as `Çıkarım`.
- **Book links:** Rule, page and the GitHub page file, e.g. [G30, s.302](https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-302.js).
- **Lifetime:** The permanent rationale goes to the concern node when the work ends; the findings are temporary.

````markdown
---
title: <Konu> bulgusu
ikon: 🔎
ozet: <Bugünkü davranış, ilgili kaygılar ve öneri, tek cümle.>
---

**<Bugünkü durumun özü, tek cümle.>**

## Araştırma planı

---

**<Kaç alan, kaç sub-agent, sentezi kim yapar.>**

| Kaynak | Ne aranır? | Kim? |
|---|---|---|
| Kod ve testler | <...> | Sub-agent 1 |
| `<bank>` kaygı bankası | <...> | Sub-agent 2 |
| Clean Code TR, <ikinci kitap> | Planda anılacak kuralların sayfaları | Ana ajan |

<Bölmenin nedeni, tek cümle.>

## Bulgular

---

**Gözlem kaynağıyla yazılır; çıkarım ayrıca belirtilir.**

- **Gözlem:** <...> (`<dosya:satır>`)
- **Gözlem:** `kb <bank> dependents <id>`: <sonuç>
- **Çıkarım:** <...>

## Mantık tutarlılığı

---

**Her iş kuralı tek yerde karar verilir; onu uygulayan her yer aynı şeyi söyler.**

| Kural | Karar veren | Uygulayan ya da tekrar eden | Tutarlı mı? |
|---|---|---|---|
| <kural> | <yer ya da Yok> | <yerler> | <Evet / Hayır: neden> [kural, s.N](<bağlantı>) |

## Değişen türler

---

**Dokunulacak her tür tek bir iş yapar ve tek bir kaygıya hizmet eder.**

| Tür | 25 kelimelik tarif | Kaygı düğümü | Tek iş mi? |
|---|---|---|---|
| `<Tür>` | <ve, veya, eğer, ama olmadan tarif> | `<node-id>` | <Evet / Hayır: hangi ikinci iş> |

## Varsayımlar ve açık sorular

---

**Kararı değiştirebilecek bilinmeyenler burada durur.**

- **Varsayım:** <...>
- **Açık soru:** <...; hangi işi engeller?>

## Tasarım önerisi

---

**<Seçilen tasarım, tek cümle.>**

- **Seçilen:** <...>
- **Seçilmeyen:** <...; neden?>
- **Bedel:** <...>
````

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
