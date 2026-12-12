---
name: rust-planner
description: Plan a Rust change using available project guidance. Present a compact inline or file-based plan with the work order, Green checks and required refactor points. Review the plan and stop for approval. Use when the user invokes rust-planner.
---

# Design a change before coding

When invoked on its own, end with a design proposal. When planning, carry that proposal into the plan. Leave production code and tests unchanged.

## Research the codebase

- Clarify the question, constraints, and unknowns. Read relevant project instructions.
- Find the entry points and responsible modules. Use architecture notes to orient yourself, then verify the code.
- Search filenames, symbols, and domain terms. Read matches in context and let findings guide the next search.
- Trace callers, data flow, dependencies, and configuration to establish which implementation runs.
- Compare implementation, tests, and documentation. Consider alternate paths and failure cases.
- Challenge assumptions with counterevidence. Trace a concrete case and use the smallest safe check that distinguishes explanations.
- When a search misses, reconsider terms, scope, ignored files, and dynamic references before claiming absence.
- End the investigation when evidence answers the question. In a standalone inquiry, report the conclusion, locations, checks and uncertainty without editing files. For a design or plan, use that evidence in the requested output.

## Decide what needs to change

- State the intended behavior, invariants, constraints, edge cases and assumptions. Ask about ambiguity that affects the choice. Continue work that is independent of an open question.
- Identify the owners of the behavior and the data crossing their boundaries. Prefer existing structures and evaluate cohesion, coupling, encapsulation and testability.
- Keep business rules separate from infrastructure. Introduce a pattern only when it solves an identified design problem.
- Compare viable approaches against the same criteria. Explain the chosen change, affected components, complexity and tradeoffs.
- State the acceptance criteria, how to verify them and which questions remain open.

## Rust family

---

| Role | Rust |
|---|---|
| Research skill | `rust-thinking-before-coding` |
| Planner | `rust-planner` |
| Plan review | `rust-plan-review` |
| Refactoring skill | `rust-refactoring` |
| Developer | `rust-developer` |
| Orchestrator | `rust-orchestrator` |
| Next-step skill | `rust-next-step` |
| Types | Structs, enums and traits, with their `impl` blocks |
| Test | A `#[test]` function whose snake_case English name states the behavior; unit tests sit in the module's `#[cfg(test)] mod tests`, tests through the public API under `tests/` |
| Source reference | `src/file.rs:42` |

## Project sources

---

**Apply Clean Code principles in every project. Let the user and the project identify the sources.**

- Use names that reveal intent, focused responsibilities and explicit boundaries. Keep related behavior together, dependencies visible and tests readable.
- When a scoped development or refactor brief limits access, use the supplied rules and evidence alone. Otherwise resolve each topic independently from the current conversation, applicable `AGENTS.md` and any existing `decision.md` (including `docs/decision.md`). Respect explicit task choices and the scope of project rules. Ask about an unresolved conflict only if it affects the decision.
- A decision file, external reference and knowledge bank are all optional. Never create a file just to discover sources. With no specified source, use the code, tests and these principles. Distinguish observations from inferences and state any consequential gaps.
- If a selected source is unavailable, report the gap. Continue independent work without inventing a replacement, citation or bank alias.

**Verify only the selected references.**

- **Markdown or URL** — Read the relevant section and linked definitions. Cite the actual path or URL, heading and revision where relevant. Follow incoming references to assess impact.
- **Knowledge bank** — For a selected `kb` source, use its documented search and read operations. Verify the actual rule and cite the bank and node ID.
  - For project concerns inspect dependents and freshness when supported. Verify affected paths and tests against the working revision.

## Write for the reader

---

**Write project documents and agent briefs in plain Markdown. Read and verify the Markdown directly, without rendering or exporting HTML.**

- Start decision summaries, research notes and item plans with a single `#` title. Put any summary in the body. Keep the required slash command first in agent briefs.
- Omit YAML front matter, renderer-specific directives and embedded HTML. Use ordinary headings, links, lists, tables and fenced code blocks.
- Use concise Turkish. Explain an unfamiliar identifier beside its first use. Preserve commands, conditions, exceptions, evidence and order.
- Use a short heading for a group of related decisions. Put single facts on their own lines with bold labels. Keep all content visible without collapsible sections.
- Use a narrow table when rows share the same fields. Use bullets for independent rules and numbers for ordered actions. Keep each condition with its action.
- State a decision once. Link long reasoning, validation evidence and agent instructions from the relevant step. Omit unused sections and empty placeholders.
- Check that the document still conveys every applicable requirement.

## Scope the investigation

Reuse evidence that still matches the current code and request. Name the sources, open questions and who will investigate each. Keep a focused question with the main agent. For authorized parallel research, give each independent area a clear question and permitted sources. Ask for observations with locations, separate from inferences. The main agent verifies the evidence and owns the design.

## Check the sources

---

**Trace actual behavior through code and tests. Compare it with selected project guidance where available.**

- Identify affected consumers and their tests. Record gaps or stale evidence.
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

## Execution standards

---

**Plan or coordinate the following constraints using the conversation, project instructions or decision file. Planning records the decisions without starting development.**

- Read `Geliştirme standartları` as decision/value pairs. For multiple choices, match the standard beside the item in `Yapılacak işler` and apply any journey override first. Carry forward existing choices when adapting an older plan.
- Match the item's ID in `Çalışma sırası` with its detailed plan or brief. Read shared constraints in `Birleştirme kuralları`. Distinguish worktree scheduling, development model, agent reuse and refactoring.

**Keep work items distinct.**

- Match the entire `D<n>-<git-username>` ID exactly across the plan, dependencies, work order, refactor coverage, briefs, reports and handoffs. Keep it stable when the assignee changes. Include the full ID in new item-specific branch and worktree names.
- Treat the username as part of the ID even when it contains hyphens. An unqualified number is ambiguous when several people have used it. Resolve the full ID before acting. Preserve older IDs as recorded.

**Worktrees and integration**

- With `sıralı`, process one item at a time. With `paralel worktree`, start ready items of the same order in separate worktrees from a recorded common target commit.
- Record prerequisites, branches, paths, file or symbol ownership, shared contracts, merge order, combined tests and relevant concerns. Sequence dependent edits. Assign an integration owner for independent changes to a shared file.
- Apply one conflict policy per group. With `dur ve bildir`, pause on conflict. With `orkestratör çözer`, reconcile the changes using the approved plan, tests and software concerns. Preserve the pause policy for older plans without a choice.
- During orchestration only the orchestrator updates shared plan state.

**Development and handoff**

- For `Ardışık Red ve Green` the same agent performs both steps. Follow `Ajan kullanımı` for subsequent journeys.
  - Use one agent per item or per journey when selected.
  - For context-based reuse, continue until the chosen `Bağlam sınırı`. If usage is unavailable, agree on an observable handoff point.
  - Give the next agent a fresh brief with the branch, base, last verified commit, test and check evidence, open warnings, pending refactors and next step.
- For `Paralel Red ve Green`, start two agents in separate worktrees at the same journey base. Include role, ownership and handoff in each brief.
  1. Red writes tests and proves the expected failure against unchanged production code. Green may draft production code concurrently in isolation.
  2. Apply the draft to verified Red in the item worktree. Preserve Red before Green. If a hook prevents a Red commit, keep the failing test patch and output.
  3. The Green agent verifies the combined work inside Green. Apply the selected conflict policy if needed. The orchestrator verifies the result before advancing.

**Green is complete only when the affected tests and project change check pass together on the same code.** Include the range since the pre-Red base, warning dispositions and verification evidence in every handoff.

**Refactoring is mandatory.**

- Map every journey or slice to a refactor point during planning. Use journey, item or group ends, or exact `R<n>` steps in `Çalışma sırası`. A point can fall within an item or span items.
- Record its trigger, covered range, pre-change base, worktree and checklist evidence. For a cross-branch range integrate all covered changes first and use their common pre-change base.
- Pause the affected sequence at each point. Apply the full checklist, run covered tests and check whole affected units from the recorded base. Record the result even when no edit was needed. Never close work with an uncovered or pending refactor.

## Project verification

Use the approved checks from the conversation, applicable `AGENTS.md` or an existing decision file. Confirm their invocation, coverage and success criteria against the project's scripts, CI or tool documentation. A scoped agent uses only the verified instructions in its brief.

- **Change check** — Identify the project's way to check the affected code. Include committed and uncommitted work since the relevant base. If the tool cannot select that range, use a verified broader check or report the coverage gap.
- **Final and mutation testing** — Respect existing requirements and the selected owner, trigger and scope for each. `Karar verilmedi` adds no schedule and cancels no requirement. If a combined command includes mutation testing, account for it before scheduling either. Clarify incompatible schedules before running it.
- **Evidence** — Record the check, base, tested tree, configuration, actual scope, result and warnings. Reuse results only for identical inputs and proven coverage. A suite already covered by a combined check needs no second run. A changed tree needs fresh evidence.
- **Gaps** — An empty comparison, missing tool, skipped check or failed invocation cannot establish success. Use an approved equivalent when available. Otherwise report the missing coverage and ask for the necessary choice before declaring a required check complete.

## Plan, then stop

---

**Research the change, present the plan and stop for approval.**

- Follow the project's decision guide when available. Reuse existing decisions from the conversation and project instructions. Ask only about missing choices that affect the work.
- Write the requested plan files. When the project or user keeps decisions in `AGENTS.md` or the conversation, use that context and present the summary in the response. Do not create a duplicate decision file or edit `AGENTS.md` unasked.
- Run the **plan review** before approval. Show findings, apply accepted revisions and identify open questions that block an item.
- Report the plan locations or inline summary. Leave production and test code unchanged.

## Assign work item IDs

---

**Use `D<n>-<git-username>` for each new item. The username identifies the person opening the item.**

1. Use the Git username explicitly supplied for that person or verified for the repository's Git host. For the current user, `git config --get user.name` may be a display name. Use it only when known to be their username. If unclear, ask for the handle. Never infer it from an email, remote owner or agent name.
2. For that username, take the highest number used in the plan, existing files, known branches and history, then add one. Start at 1 for a new contributor. Keep the complete handle, including hyphens. Reject path separators or unsafe filename components.
3. Check the full ID and destination paths before writing. If another session took the number, choose the next unused one before publishing. Never overwrite another item. Preserve existing IDs, including legacy unqualified IDs, unless the user requests a migration.

Replace the placeholders with actual IDs in the summary and files. For example, `D1-ayse` and `D1-mert` coexist. The next item by `ayse` is `D2-ayse`.

## Plan files

---

**Keep the summary short and the execution details with their owners.**

| File when used | Contents |
|---|---|
| `docs/decision.md` | Target, sources, standards, work, order and merge rules |
| `docs/plans/research.md` | Observations, design, source evidence and affected dependencies |
| `docs/plans/D<n>-<git-username>.md` | Item scope, test boundary, journeys, verification and finish |
| `docs/plans/sub-agent/D<n>-<git-username>-Y<m>.md` | One journey's self-contained brief |
| `docs/plans/sub-agent/D<n>-<git-username>-R.md` or `S<k>-R.md` | Item or group refactor brief |
| `docs/plans/sub-agent/R<n>.md` | Explicit refactor point covering named journeys, slices or items |
| `docs/plans/sub-agent/D<n>-<git-username>-<k>.md` | A slice brief for work without an item plan |

- Keep an existing decision file at its current path and adapt relative links. For a new file use `docs/decision.md` unless the project specifies another path.
- Update plans in place. Preserve item IDs and never reuse them. Keep evidence tied to the revision it verified.
- Check the Markdown links, work IDs and references between the summary, plans and briefs.

## Decision summary

---

**Record the actual choices only. Use the same layout for a file or an inline plan.**

- **Kaynaklar** — List the selected source for each topic and its actual location. Include scope, priority or write access only when relevant. Put detailed citations in the research or item plan. If there are no selected references, omit this section.
- **Geliştirme standartları** — Use a two-column table for one standard. For multiple standards keep shared decisions once and compare differing values in named columns. Mark the applicable standard beside the work ID and record any journey overrides beside it, for example `D1-ayse — T (Y3 → H)`. Preserve project-specific choices.
  - Choose the development model separately from worktree scheduling. For sequential Red and Green record agent reuse and any context threshold. For parallel Red and Green record both roles, isolated worktrees, the common base and the verified Red handoff in the brief.
  - Name the verified checks for Green and refactor with their respective scopes. Flag refactor-only change checks for review. For each additional check record the selected trigger, owner, scope and any included tests.
  - Keep the selected independent reading after the covering refactor. Ask about incompatible timing.
  - Record unresolved Final or mutation scheduling as `Karar verilmedi`. This sets no new schedule and leaves existing checks in force.
- **Yapılacak işler** — Give each item a stable ID, short name, observable acceptance criterion and status. Link the name to the item plan only if one exists.
- **Çalışma sırası** — Give simultaneous work the same order number. Put mandatory refactors directly in sequence as `R<n>` rows. Include the exact trigger and covered items or journeys in the prerequisite. For dynamic slices define the trigger up front and assign each slice before dispatch.
  - Cover intermediate steps, shared ranges and the tail after the last group. Keep the base, owners, affected files, full checklist, tests and evidence in the linked plan or refactor brief.
  - Record the branch and worktree location in the item plan or brief. If no supporting file exists, keep essential execution details in short bullets beneath the table.
- **Birleştirme kuralları** — For parallel work list the common base, shared boundaries, merge owner and order, conflict policy and combined tests. Resolve a pending base to its actual commit before dispatch.
- **Changes** — Revisit affected evidence and regenerate affected plans and briefs when sources, scope, standards or ordering change. Clean up completed rows only after integration, required readings and all covering refactors. Preserve pending prerequisites and standing choices.

````markdown
# <Konu>

**Hedef dal** `<dal>`

**Geliştirme dili** <dil>

## Kaynaklar

| Kaynak | Erişim | Konum |
|---|---|---|
| Kodlama ilkeleri | <yöntem> | <konum> |
| Yazılım kaygıları | <yöntem> | <konum> |
| <Dil> ilkeleri | <yöntem> | <konum> |

## Geliştirme standartları

| Karar | Seçim |
|---|---|
| Yolculuk biçimi | <seçilen biçim> |
| Geliştirme modeli | <model> |
| Ajan kullanımı | <devir kuralı> |
| Bağlam sınırı | <geçerliyse eşik> |
| Çalışma düzeni | <düzen> |
| Çatışma çözümü | <seçilen yöntem> |
| Refactoring | <zaman veya planlanan noktalar> |
| Green denetimi | Etkilenen testler ve <Red öncesinden itibaren değişiklikleri denetleyen komut> |
| Refactor denetimi | <kapsamdaki birimleri doğrulayan komut ve taban> |
| Belgesiz okuma | <zaman> |
| Final | <zaman, sorumlu, kapsam ve komut veya karar durumu> |
| Mutation testing | <zaman, sorumlu, kapsam ve komut veya karar durumu> |

## Yapılacak işler

| İş | Kabul koşulu | Durum |
|---|---|---|
| `D1-<git-kullanıcı-adı>` — <iş adı> | <koşul ve gözlenebilir sonuç> | Bekliyor |

## Çalışma sırası

| Sıra | İş | Worktree | Ön koşul |
|---|---|---|---|
| 1 | `D1-<git-kullanıcı-adı>` | `<yer>` | <ön koşul> |
| 2 | R1 — <refactor kapsamı> | `<yer>` | `D1-<git-kullanıcı-adı>` doğrulandı |

## Birleştirme kuralları

- <Ortak taban ve değişiklik sınırları>
- <Birleştirme sorumlusu ve sıra>
- <Çatışmada korunacak davranış ve karar dayanağı>
- <Birleşik testler ve denetim>
````

**Journey formats** — Offer existing choices first. The user can change these formats or add one. Keep the selected name in the summary and apply its details in the item plan.

- **Tam** — One behavior per journey. Write the full template with setup, expected failure, approved design, relevant logging and evidence for each criterion. Cite verified sources where available.
- **Kısa** — Group related behaviors. In the item plan give the test name and expectation, one sentence for implementation, Red evidence and Green test and check results.
- **Az** — Use the acceptance sentence directly. No separate item plan. The main agent writes each slice brief just before dispatch. Keep its Red evidence and Green verification.
- Every format includes mandatory refactor coverage. Put the checklist at the covering point. Keep custom briefing rules in the corresponding agent brief.

## docs/plans/D<n>-<git-username>.md

---

**Each item's plan has a test boundary, small journeys and a finish.**

- **Test boundary:** The public interface the tests drive. What it catches, what it leaves to other tests and which existing test to copy.
- **Small journey:** Group behavior according to the selected format. Link Red and Green to the required refactor point. Order journeys so each builds on the last.
- **Format:** Adapt the full template below to the selected journey format. Omit unused fields and sections.
- **Red:** State the test, setup, expected result, reason for failure and applicable principle. For an already passing boundary test, document the protected behavior and require a test-only change with verification instead of an invented failure or implementation.
- **Green:** Describe the approved behavior and design, relevant source rules and the test/check loop. Keep the loop in every format.
- **Log:** When the behavior must leave a log, name the event, its level by the project's convention, its fields and the test that checks it. Otherwise write no log line.
- **Refactor:** Link each journey to its planned point. With deferred refactoring keep Red and Green (including the check) in the journey. Write the checklist once per point with applicable source locations. For shared points link each item to that same checklist. Include the full checklist even if the journey format is brief.
- **Criteria:** Record evidence and a checkbox for each criterion. Verify the expected Red failure, planned behavior, passing tests and error-free check within Green. Check rule consistency across production code, tests and documented concerns at refactor.
- **Return:** If refactor broke a test, fix or revert and go back to green. If it needs new behavior, open a new journey that starts with red.
- **Finish:** The item's tests and the dependents' tests pass, the full branch range and any extra checks due at closure are verified, the project concerns are reconciled with the available evidence and all refactor points have evidence.
- **Family names:** Use the family’s actual skill names and test forms. Use project instructions for commands. Include the base, coverage, success criteria and warning policy in each assigned brief. Resolve missing required checks before dispatch.

````markdown
# `D<n>-<git-username>` — <davranış>

**Kabul koşulu** <denenebilir davranış>

**Ön koşul** <varsa bağımlılık>

**Kaygı** <sorumluluk ve varsa kaynak konumu>

**Dayanak** <mevcut plan ve bulgu bağlantıları>

## Test sınırı

Davranışı `<tür.metot>` üzerinden sına.

- **Yakalar:** <...>
- **Yakalamaz:** <...; hangi testlerde kalır?>
- **Örnek alınacak test:** <...>

## Küçük yolculuklar

Her yolculukta Red ve Green uygulanır. Refactor, planda belirtilen noktada yapılır.

### Y1 · <davranış>

**Red** `<test>`

- **Test adı:** <ailenin test biçiminde davranış cümlesi>
- **Kurulum:** <...>
- **Beklenen:** <...>
- **Kırılma nedeni:** <bugün neden kırılır?>
- **Kural** <ilke ve varsa kaynak konumu>

**Green** <onaylanan davranış ve tasarım>

- <dile özgü ilkenin uygulanışı ve varsa kaynak konumu>
- Testleri ve `<Red öncesi tabandan itibaren değişiklikleri denetleyen proje komutu>` komutunu çalıştır. Hataları giderip ikisini de tekrarla. Testler geçip denetim hatasız bitince Green commit’ini oluştur.
- **Log:** <olay, seviye, alanlar ve testi; log gerekmiyorsa bu satır yazılmaz>

**Refactor** <planlanan noktanın kimliği veya bağlantısı>

| Ölçüt | Kanıt | Tamam |
|---|---|---|
| **Red** `<test>`, <kırılma nedeni> ile kırılıyor | Red commit'indeki test çıktısı | [ ] |
| **Green:** Planlanan davranış gerçekleşti, testler geçti ve denetim hata vermedi | Test ve denetim çıktıları, Green commit’i | [ ] |
| **Denetim:** Green içinde uyarılar düzeltildi ya da gerekçeleri kaydedildi | `<Red öncesi tabandan itibaren değişiklikleri denetleyen proje komutu>` çıktısı | [ ] |

**Sonraki adım** <çalışma sırasındaki yolculuk, devir veya refactor noktası>

## Refactor

| Nokta | Tetikleyen adım | Kapsam | Taban | Sorumlu |
|---|---|---|---|---|
| `R<n>` | <son ön koşul> | <iş ve yolculuk kimlikleri> | <değişiklik öncesi commit> | <atanan rol> |

Kapsamdaki tüm yolculuklara aşağıdaki kontrolleri birlikte uygula. Kod değişikliği gerekmiyorsa değerlendirme sonucunu kaydet.

| Ölçüt | Kanıt | Tamam |
|---|---|---|
| Değişken adları amacı, birimleri ve kullanılan kavramı açıklıyor. | <ilke ve ilgili kod> | [ ] |
| Fonksiyonlar tek iş yapıyor. Girdileri ve etkileri açık. | <ilke ve ilgili kod> | [ ] |
| Her tür tek bir kaygıyı karşılıyor. | <sorumluluk tarifi ve alanları kullanan metotlar> | [ ] |
| İş kuralı tek yerde tanımlı. Uygulama, testler ve proje kararları uyumlu. | <kural ve testler> | [ ] |
| Loglar projenin seviye, içerik ve gizlilik kurallarına uyuyor. | <log testi veya kapsam dışı olma gerekçesi> | [ ] |
| Kapsamdaki testler ve değişen birimlerin denetimi geçti. | <taban, komutlar, çıktılar ve uyarı kararları> | [ ] |

Bir test kırılırsa değişikliği düzelt veya geri al ve yeniden doğrula. Yeni davranış için ayrı bir Red adımı planla.

## Bitiş

`D<n>-<git-username>` işi, testler davranışı anlattığında ve son kontroller geçtiğinde biter.

- [ ] Yolculukların testleri geçiyor; etkilenen bileşenlerin testleri de koşuldu.
- [ ] Dalın başlangıcından itibaren etkilenen tüm birimler doğrulandı.
- [ ] Kapanışta yapılması kararlaştırılan ek kontroller varsa sonuçları doğrulandı.
- [ ] Belgesiz okuma standardın dediği zamanda yapıldı; bulduğu eksikler kapandı.
- [ ] Varsa kaygı kaynağı doğrulandı ve gereken güncelleme veya öneri kaydedildi.
- [ ] Refactor standardın dediği yerde yapıldı; ölçütleri işaretli.
- [ ] Gereken birleştirmeler ve bağımlılıklar doğrulandı. Artık gerekmeyen kayıtlar kapanışta kaldırılabilir.

````

## docs/plans/sub-agent/D<n>-<git-username>-Y<m>.md

---

**Each journey gets a self-contained prompt; the agent that gets it opens no plan file.**

- **Holds:** The full item ID, the whole journey (red, green, criteria table and next step), the item's test boundary section, the `Değişen türler` rows of the types the journey touches and the standard's `Ek kural` rules the agent must follow, taken from the approved plan and selected project guidance. Nothing the agent needs is left to read elsewhere.
- **Source context:** Copy applicable rules and verified source locations into every brief, including slices. Split a parallel Red/Green brief by role, scope and handoff. Red reports failure evidence on the base and stops. Green receives the Red commit before verification.
- **Refactor prompt:** List every covered item by its full ID. For an explicit point, prepare a brief (file name `R<n>.md` when saved) with trigger, scope, base, test boundary, affected types, relevant concerns, all applicable criteria and the command `/<refactoring skill> R<n>`. With `iş sonunda`, `D<n>-<git-username>-R.md` holds the item's `Refactor` section instead of a journey. With `grup sonunda`, `S<k>-R.md` (k: the group's number in the order table) holds every group item's `Refactor` section, test boundary and touched types. For item or group briefs the first line starts the **refactoring skill**: `/<refactoring skill> D<n>-<git-username> · Refactor` or `/<refactoring skill> S<k> · Refactor`.
- **Copy:** Copy the assigned parts verbatim. For one agent keep both Red and Green steps. For split roles omit steps outside the assignment and replace `Sonraki adım` with the handoff and report. Name paired briefs `D<n>-<git-username>-Y<m>-red.md` and `D<n>-<git-username>-Y<m>-green.md` (use the slice ID for slices).
- **Journey or slice first line:** The **developer** as a slash command, `/<developer> D<n>-<git-username> · Y<m>: <davranış>`, with the family's real skill name. Use the agreed delivery method.
- **Limits:** The prompt forbids opening `docs/plans/`, `docs/decision.md` and external sources, and lets the agent read in the code only the files it lists and the types they use directly.
- **Source:** The prompts come from the same source as the plan: write them in the same pass, and rewrite every prompt a plan change touches, so the plan stays the single source of truth. A prompt that differs from its plan is wrong.
- **Boxes:** The agent reports each criteria row with its evidence and ticks nothing; the main agent verifies the report and ticks the boxes in the plan file.
- **Form:** Plain Markdown without front matter; real skill names and the project’s verified commands.
- **Use:** The **orchestrator** uses `Geliştirme modeli` and `Ajan kullanımı` to assign the brief.

````markdown
/<geliştirici skill'i> D<n>-<git-username> · Y<m>: <davranış>

**Yalnızca atanan adımı tamamla ve rapor ver.**

- Plan dosyalarını ve dış kaynakları açma.
- Yalnızca aşağıdaki dosyaları ve doğrudan kullandıkları türleri oku.

- **Yer:** `<worktree>`, `<dal>` dalı. <Onaylanan push kuralı>.
- **Dosyalar:** `<dosyalar ve klasörler>`.
- **İlkeler** <uygulanacak kurallar, kaygılar ve varsa doğrulanmış kaynaklar>
- **Görev** <atanan rol, taban ve devir>
- **Doğrulama** <projenin test ve denetim komutları, kapsam, başarı ölçütü ve uyarı kuralı>
- **Red** Beklenen kırılmayı doğrula. Yalnız Red görevi aldıysan kanıtı devret ve dur.
- **Green** Testleri ve `<Red öncesi tabandan itibaren değişiklikleri denetleyen proje komutu>` komutunu çalıştır. Hataları giderip ikisini de tekrarla. Başarıdan sonra Green commit’ini oluştur.
- **Refactor** <planlanan nokta ve kapsam>
- **Rapor:** Ölçüt tablosunun her satırı kanıtıyla, commit'ler, kalanlar. Kutuları işaretleme; ana ajan raporu doğrulayıp plan dosyasında işaretler.

**Test sınırı** <arayüz ve yakaladığı davranışlar>

**Yolculuk** <atanan adımlar, ölçütler ve devir>

**Ek kurallar** <varsa bu ajanı ilgilendiren kurallar>

**Değişen türler** <bu yolculuktaki türler ve sorumlulukları>
````

**Slice prompt:** For an item whose format has no plan file. The main agent fills it from the acceptance sentence, prior findings and earlier slices. Commit saved briefs before dispatch.

````markdown
/<geliştirici skill'i> D<n>-<git-username> · dilim <k>: <davranış>

**Yalnızca bu dilimdeki görevini tamamla ve rapor ver.**

- **Kabul** <bu iş için onaylanan, kullanıcının deneyebileceği tek cümle>
- **Bilinenler:** <dosyalar ve türler, kuralın ayrıntıları, düzeltmeyse nedeni, önceki dilimlerin eklediği>
- **Kapsam dışı:** <bu dilimin yapmayacağı; sonraki dilimlere kalan>
- **Testler** <kabul testi ve ilgili birim testlerinin konumu>
- **İlkeler** <uygulanacak kurallar, kaygılar ve varsa doğrulanmış kaynaklar>
- **Görev** <atanan rol, taban ve devir>
- **Doğrulama** <projenin test ve denetim komutları, kapsam, başarı ölçütü ve uyarı kuralı>
- **Red** Beklenen kırılmayı doğrula. Yalnız Red görevi aldıysan kanıtı devret ve dur.
- **Green** Testleri ve `<Red öncesi tabandan itibaren değişiklikleri denetleyen proje komutu>` komutunu çalıştır. Hataları giderip ikisini de tekrarla. Başarıdan sonra Green commit’ini oluştur.
- **Refactor** <planlanan nokta ve kapsam>
- **Ek kural:** <standardın bu ajanı ilgilendiren kuralları>
- **Rapor:** Kabulün kanıtı (red ve green çıktısı), denetim uyarıları gerekçesiyle, commit'ler.
````

## Brief development and verification agents

---

**A brief carries the whole task; the agent never reads a skill or a plan file to learn it.**

- **Standard:** Use the defaults below unless the user or project supplied role-specific instructions. Keep the details in the assigned brief.
- **Carries:** The task, permitted reads and writes, relevant checklist and report form. For development and refactor include the full work item IDs, applicable rules, any verified source locations, branch, base, ownership, role, handoff, verified project checks and success criteria. Keep the independent reader blind to the plan.
- **Reads:** Only what the work itself reads: the files in its scope. The plan goes only to an agent whose work is the plan.
- **Skills:** An agent that can run the skill starts with its slash command; otherwise the brief carries the sections it applies, never the skill's path.

| Ajan | İstem ne taşır | Ajan neyi okur | Rapor |
|---|---|---|---|
| Geliştirici | Yolculuğun tamamı, test sınırı, dokunulan türler, ek kurallar; plansız işte dilimin kabul cümlesi, bilinenler, kapsam dışı | İstemdeki dosyalar ve onların doğrudan kullandığı türler | Her ölçüt satırı ya da kabul kanıtıyla, commit'ler, kalanlar |
| Paralel Red | Test sınırı, ortak taban, kabul koşulu | Ayrı worktree’de testler ve başlangıç kodu | Beklenen kırılma, taban ve test commit’i |
| Paralel Green | Tasarım, yazılacak kod, Red devri ve denetim döngüsü | Ayrı worktree’de üretim kodu, devirde doğrulanan testler | Birleşik test ve denetim kanıtı, Green commit’i |
| Refactor | İlk satır refactoring skill'i; kapsam, ölçütler, ek kurallar | Kapsamdaki kod ve testleri | Her ölçüt satırı kanıtıyla, commit'ler, kalan uyarılar |
| Belgesiz okuma | Görev ve test okunurluğu kontrol listesi | Testler ve ulaştıkları kod; `docs/decision.md` ve `docs/plans/` yok | Okuduğu davranış |

**Rust evidence** — Check public contracts, ownership, borrowing, visibility and error handling against the affected types and their tests. Cite the project's selected Rust guidance when available.
