## Announce the research plan

---

**Before the first search, say which sources you will read and how many sub-agents will help.**

- Write the plan as a table: source, what to look for, who reads it (`Ana ajan` or `Sub-agent n`).
- Give each independent area its own sub-agent, such as code and tests or the selected concerns source, briefed as the `Araştırma` row says.
  - Keep the synthesis, source verification and the design with the main agent.
  - When one area answers the question, use no sub-agent and say why.
- State the plan and start. Ask first only when the scope is unclear.

## Check the sources

---

**Trace actual behavior through code and tests. Compare it with selected project guidance where available.**

- Identify affected consumers and their tests. Record gaps or stale evidence.
- Look up the project's logging guidance and current library, levels, message format and request ID. Report missing guidance.
- For parallel work, identify shared contracts, files, state and test fixtures. Record the concern and invariant each branch must preserve when integrated.

## Check business-logic consistency

---

**Each business rule is decided in one place, and every place that applies it agrees.**

- Find every place that decides or repeats the rule: code, tests, the concern and its dependents.
- Report each disagreement as a finding:
  - The same rule written twice, or with different conditions.
  - Similar cases handled in different ways or under different names.
  - A boundary treated differently in two places.
  - The rule sitting where a reader would not look for it.
- Compare documented boundaries with actual behavior when available. Report disagreements and the evidence for each.

## Map the types the change touches

---

**For every type the change will touch, say what it is for and which concern it serves.**

- **Types:** The family table names them, such as classes or structs.
- **Description:** Describe the type in about 25 words without "if", "and", "or", "but". A description that needs them shows a second responsibility.
- **Concern:** Cite the evidence for this responsibility. When only code and tests are available, label the inferred concern. A type serving two concerns, such as business logic and persistence, has two reasons to change; report it as a finding.

## Write the findings

---

**Write the findings in Turkish, in the format below.**

- **Style:** Use the shared document style. Keep the sections that help explain this change.
- **Evidence:** Each observation names its source: a file and line, an explicit user decision or a verified source location. Mark inferences as `Çıkarım`.
- **Lifetime:** The permanent rationale belongs in the designated project concerns source when available. Findings are temporary.

````markdown
---
title: <Konu> bulgusu
ikon: 🔎
ozet: <Bugünkü davranış, ilgili kaygılar ve öneri, tek cümle.>
---

## Araştırma planı

---

**<Alan sayısı, ajanların görevleri ve bulguları birleştirecek kişi>**

| Kaynak | Ne aranır? | Kim? |
|---|---|---|
| Kod ve testler | <...> | Sub-agent 1 |
| <yazılım kaygıları belgesi veya bankası> | <...> | Sub-agent 2 |
| <kodlama ilkeleri ve dil kaynakları> | Uygulanacak kurallar ve kaynak konumları | Ana ajan |

<Bölmenin nedeni, tek cümle.>

## Bulgular

---

**Gözlem kaynağıyla yazılır; çıkarım ayrıca belirtilir.**

- **Gözlem:** <...> (`<dosya:satır>`)
- **Gözlem:** <etki ve kanıtı> (`<kod, test veya seçilen kaynağın konumu>`)
- **Çıkarım:** <...>

## Mantık tutarlılığı

---

**Her iş kuralı tek yerde karar verilir; onu uygulayan her yer aynı şeyi söyler.**

| Kural | Karar veren | Uygulayan ya da tekrar eden | Tutarlı mı? |
|---|---|---|---|
| <kural> | <yer ya da Yok> | <yerler> | <Evet / Hayır: neden> <kural ve kanıt> |

## Değişen türler

---

**Dokunulacak her tür tek bir iş yapar ve tek bir kaygıya hizmet eder.**

| Tür | 25 kelimelik tarif | Kaygı kaynağı | Tek iş mi? |
|---|---|---|---|
| `<Tür>` | <ve, veya, eğer, ama olmadan tarif> | `<kod, test veya seçilen kaynağın konumu>` | <Evet / Hayır: hangi ikinci iş> |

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
