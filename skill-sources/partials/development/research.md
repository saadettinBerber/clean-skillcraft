## Scope the investigation

Reuse evidence that still matches the current code and request. Name the sources, open questions and who will investigate each. Keep a focused question with the main agent. For authorized parallel research, give each independent area a clear question and permitted sources. Ask for observations with locations, separate from inferences. The main agent verifies the evidence and owns the design.

## Check the sources

---

**Trace actual behavior through code and tests. Compare it with selected project guidance where available.**

- Identify affected consumers and their tests. Record gaps or stale evidence.
- For each material constraint in scope, cite its verified source, identify the current enforcement point and check whether a caller can bypass it. Flag rules that rely on people remembering them. Combine repeated observations and omit the constraint table when none apply.
- For affected logging paths, check project guidance, library, levels, format and request ID. Report material gaps.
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
- **Description:** Summarize the responsibility in about 25 words. Investigate independent reasons to change before recommending a split.
- **Concern:** Cite the evidence for this responsibility. When only code and tests are available, label the inferred concern. A type serving two concerns, such as business logic and persistence, has two reasons to change; report it as a finding.

## Write the findings

---

**Use the sections that help explain the change. Write in Turkish unless asked otherwise.**

- **Output:** Present findings inline unless a file is requested or the project specifies one. In planning, carry verified findings forward without repeating the investigation.
- **Evidence:** Each observation names its source: a file and line, an explicit user decision or a verified source location. Mark inferences as `Çıkarım`.
- **Lifetime:** The permanent rationale belongs in the designated project concerns source when available. Findings are temporary.

````markdown
# <Konu> araştırması

<Bugünkü davranışı, ilgili kaygıları ve öneriyi tek cümlede özetle.>

## Araştırma planı

| Kaynak | Araştırma sorusu | Sorumlu |
|---|---|---|
| <kod, test veya seçilen kaynak> | <yanıtı kararı etkileyecek soru> | <atanan kişi veya ajan> |

## Bulgular

- **Gözlem:** <...> (`<dosya:satır>`)
- **Gözlem:** <etki ve kanıtı> (`<kod, test veya seçilen kaynağın konumu>`)
- **Çıkarım:** <...>

## Mevcut kısıtlar

| Kısıt ve kaynak | Bugünkü koruma | Açık kalan yol |
|---|---|---|
| <kısa ad ve doğrulanmış kaynak> | <hangi bileşen neyi engelliyor, kanıtı ne?> | <ihlal senaryosu veya incelenen kapsamda saptanmadı> |

## Mantık tutarlılığı

| Kural | Karar veren | Uygulayan ya da tekrar eden | Tutarlı mı? |
|---|---|---|---|
| <kural> | <yer ya da Yok> | <yerler> | <Evet / Hayır: neden> <kural ve kanıt> |

## Değişen türler

| Tür | 25 kelimelik tarif | Kaygı kaynağı | Tek iş mi? |
|---|---|---|---|
| `<Tür>` | <türün tek sorumluluğu> | `<kod, test veya seçilen kaynağın konumu>` | <Evet / Hayır: hangi ikinci iş> |

## Varsayımlar ve açık sorular

- **Varsayım:** <...>
- **Açık soru:** <...; hangi işi engeller?>

## Tasarım önerisi

- **Seçilen** <tasarım ve gerekçesi>
- **Seçilmeyen:** <...; neden?>
- **Bedel** <ek karmaşıklık ve etkisi>
- **Kabul ölçütü** <gözlenebilir davranış ve nasıl doğrulanacağı>
````
