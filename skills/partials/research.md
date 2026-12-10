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
