---
name: plan-formatter
description: Format an approved engineering plan into repository Markdown templates for decision summaries, item plans and sub-agent briefs without altering decisions. Use when the user invokes plan-formatter.
---

# Format an approved plan into repository templates

This skill is a Decorator. It extends the language-neutral plan formatting core with repository document style, decision summary format, item-plan templates and sub-agent brief contracts.

- **Boundary:** Use `*-planner` to make engineering decisions and run review, `decision` to manage a standalone decision file independently of a plan, `sub-agent-brief` / `sub-agent-brief-development` to draft or audit standalone briefs outside full plan rendering, and `*-orchestrator` to commit briefs, dispatch agents and integrate merges. `plan-formatter` only renders already approved decisions into Markdown templates.

## Format an approved plan

---

**Render an approved plan into repository templates without inventing, dropping, or changing any decision.**

Read the approved plan, the project's decision file (if present), and `AGENTS.md` (if present). Map each confirmed decision into the requested template files while keeping the meaning identical.

- **Preserve every decision:** Keep every engineering decision, constraint, command, owner, acceptance condition, warning policy, work order, and scope boundary intact. Do not add new tasks, relax checks, omit caveats, or re-sequence work.
- **Resolve edge details from context:** Pull language-specific skill names, test forms, check commands, and file paths from the approved plan, `AGENTS.md`, or the project's decision file. Keep this core free of language-specific assumptions.
- **Flag gaps instead of guessing:** If a required field (such as a Git username handle, base commit, verification command, branch/worktree, or owner) is missing or ambiguous, stop and ask the user or mark it as an explicit open question rather than fabricating a value.
- **Keep output consistent:** Align item IDs, links, order numbers, acceptance criteria, refactor triggers, and handoff targets across the decision summary, item plans, and sub-agent briefs. Leave unused template sections out when no decision backs them.
- **Hard stop:** Only create or update the requested decision summary, item plan, and sub-agent brief Markdown files (or return formatted Markdown inline when requested). Do not edit production or test code, run implementation or test commands, commit, push, or dispatch sub-agents.

## Write for the reader

---

**Write project documents and agent briefs in plain Markdown. Read and verify the Markdown directly, without rendering or exporting HTML.**

Preserve the existing language and layout when updating a record unless the user asks for a change. For new records or missing conventions, follow the project style first and use these defaults where it leaves a choice.

- Start decision summaries, research notes and item plans with a single `#` title. Put any summary in the body. Keep the required slash command first in agent briefs.
- Omit YAML front matter, renderer-specific directives and embedded HTML. Use ordinary headings, links, lists, tables and fenced code blocks.
- Use concise Turkish. Explain an unfamiliar identifier beside its first use. Preserve commands, conditions, exceptions, evidence and order.
- Use a short heading for a group of related decisions. Put single facts on their own lines with bold labels. Keep all content visible without collapsible sections.
- Use a narrow table when rows share the same fields. Use bullets for independent rules and numbers for ordered actions. Keep each condition with its action.
- State a decision once. Link long reasoning, validation evidence and agent instructions from the relevant step. Omit unused sections and empty placeholders.
- Check that the document still conveys every applicable requirement.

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
| `<decision-file>` (default `docs/decision.md`) | Target, sources, standards, work, order and merge rules |
| `docs/plans/research.md` | Observations, design, source evidence and affected dependencies |
| `docs/plans/D<n>-<git-username>.md` | Item scope, test boundary, journeys, verification and finish |
| `docs/plans/sub-agent/D<n>-<git-username>-Y<m>.md` | One journey's self-contained brief |
| `docs/plans/sub-agent/D<n>-<git-username>-R.md` or `S<k>-R.md` | Item or group refactor brief |
| `docs/plans/sub-agent/R<n>.md` | Explicit refactor point covering named journeys, slices or items |
| `docs/plans/sub-agent/D<n>-<git-username>-<k>.md` | A slice brief for work without an item plan |

- Resolve the project's decision file from the prompt or `AGENTS.md` first, keep an existing decision file at its current path and adapt relative links, and use `docs/decision.md` only for a new file when no other path is specified.
- Update plans in place (via `plan-formatter` when formatting approved changes). Preserve item IDs and never reuse them. Keep evidence tied to the revision it verified.
- Check the Markdown links, work IDs and references between the summary, plans and briefs.

## Decision summary

---

**Record the actual choices only. Adapt this example to the existing conventions for a file or an inline plan.**

- **Kaynaklar** — List the selected source for each topic and its actual location. Include scope, priority or write access only when relevant. The planner keeps detailed citations in the research or item plan. If there are no selected references, omit this section.
- **Geliştirme standartları** — Use a two-column table for one standard. For multiple standards keep shared decisions once and compare differing values in named columns. Mark the applicable standard beside the work ID and record any journey overrides beside it, for example `D1-ayse — T (Y3 → H)`. Preserve project-specific choices.
- **Yapılacak işler** — Give each item a stable ID, short name, observable acceptance criterion and status. Link the name to the item plan only if one exists.
- **Çalışma sırası** — Give simultaneous work the same order number. Put mandatory refactors directly in sequence as `R<n>` rows. Include the exact trigger and covered items or journeys in the prerequisite. For dynamic slices define the trigger up front and assign each slice before dispatch.
  - Cover intermediate steps, shared ranges and the tail after the last group. Keep the base, owners, affected files, full checklist, tests and evidence in the linked plan or refactor brief.
  - Record the branch and worktree location in the item plan or brief. If no supporting file exists, keep essential execution details in short bullets beneath the table.
- **Birleştirme kuralları** — For parallel work list the common base, shared boundaries, merge owner and order, conflict policy and combined tests. Resolve a pending base to its actual commit before dispatch.
- **Changes** — When sources, scope, standards or ordering change, the planner revisits affected evidence and `plan-formatter` (or the authorized owner) refreshes affected plans and briefs. Leave cleanup of completed rows to the authorized owner after integration, required readings and all covering refactors. Preserve pending prerequisites and standing choices.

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
| Bağlam sınırı | <geçerliyse eşik ve devir koşulu> |
| Kaynak sınırları | <gerekiyorsa seçilen düzen, yedek seçenek ve geçiş koşulu> |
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

## docs/plans/D<n>-<git-username>.md

---

**Each item's plan has a test boundary, small journeys and a finish.**

- **Constraints:** For each material constraint affected by the item, use a short label and verified concern reference (bank and node ID when available). Identify the component that enforces it, the invalid action it prevents or rejects and the evidence that would expose a regression. Reuse existing protection where sufficient. Omit the section when none apply.
- **Placement:** Keep this mapping in the item plan, including a short plan. With `Az` or inline work carry it in the assigned slice or inline item. Never move it into the project's decision file or its inline summary. Link each applicable row to the journey that verifies it, including a combined check for a cross-branch constraint.
- **Risks** — Include only credible failure, concurrency, data integrity and resource risks. Tie each to the relevant journey, observable outcome and verification. Revisit new entry points and recovery paths in the covering refactor. Where mutation runs are due, name a plausible defect and the test expected to expose it.
- **Test boundary:** The public interface the tests drive. What it catches, what it leaves to other tests and which existing test to copy.
- **Small journey:** Group behavior according to the selected format. Link Red and Green to the required refactor point. Order journeys so each builds on the last.
- **Format:** Adapt the full template below to the selected journey format. Omit unused fields and sections.
- **Red:** State the test, setup, expected result, reason for failure and applicable principle. Choose a reachable case that separates the intended behavior from a plausible mistake. Check that the producer can supply the decisive input. When the type system already excludes an invalid state, verify that guarantee and test the raw input boundary if relevant. For a planned passing boundary test, document the protected behavior and verify the test-only change.
- **Green:** Describe the approved behavior and design, relevant source rules and the test/check loop. Identify the owner of each affected decision and what its callers must still be able to distinguish. Keep the loop in every format.
- **Log:** When the behavior must leave a log, name the event, its level by the project's convention, its fields and the test that checks it. Otherwise write no log line.
- **Refactor:** Link each journey to its planned point. With deferred refactoring keep Red and Green (including the check) in the journey. Write one checklist per point covering both production code and tests. Include applicable source locations and identify which defects the tests must still expose. For shared points link each item to that same checklist. Include the full checklist even if the journey format is brief.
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

## Kısıtlar ve korunma yöntemleri

| Kısıt ve kaynak | Nerede ve nasıl korunacak? | Doğrulama |
|---|---|---|
| <kısa ad ve kaygı kaynağı> | <sorumlu bileşen ve önlediği ihlal> | <ilgili adım, test veya otomatik kontrol ve beklenen sonuç> |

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
- **Kurulum:** <FIRST ilkelerine göre gerekli test verisi ve izolasyon>
- **Beklenen:** <...>
- **Ayırt edici örnek** — <yanlış bir çözümün geçeceği durum ve onu ele veren gözlenebilir fark>
- **Kırılma nedeni:** <bugün neden kırılır?>
- **Kural** <ilke ve varsa kaynak konumu>

**Green** <onaylanan davranış ve tasarım>

- **Korunacak güvence** — <kararın sahibi, sonucu kullanan taraf ve arada korunması gereken bilgi>
- <dile özgü ilkenin uygulanışı ve varsa kaynak konumu>
- Testleri ve `<Red öncesi tabandan itibaren değişiklikleri denetleyen proje komutu>` komutunu çalıştır. Hataları giderip ikisini de tekrarla. Testler geçip denetim hatasız bitince Green commit’ini oluştur.
- **Log:** <olay, seviye, alanlar ve testi; log gerekmiyorsa bu satır yazılmaz>

**Refactor** <planlanan noktanın kimliği veya bağlantısı>

| Ölçüt | Kanıt | Tamam |
|---|---|---|
| **Red** `<test>` beklenen nedenle kırıldı | Test çıktısı ve Red commit’i veya doğrulanan yama | [ ] |
| **Green** Planlanan davranış gerçekleşti, testler geçti ve denetim hata vermedi | Test ve denetim çıktıları, Green commit’i | [ ] |
| **Denetim** Green içinde uyarılar düzeltildi ya da gerekçeleri kaydedildi | `<Red öncesi tabandan itibaren değişiklikleri denetleyen proje komutu>` çıktısı | [ ] |

**Sonraki adım** <çalışma sırasındaki yolculuk, devir veya refactor noktası>

## Refactor

| Nokta | Tetikleyen adım | Kapsam | Taban | Sorumlu |
|---|---|---|---|---|
| `R<n>` | <son ön koşul> | <iş ve yolculuk kimlikleri> | <değişiklik öncesi commit> | <atanan rol> |

Kapsamdaki tüm yolculuklar için üretim kodunu ve testleri aynı noktada değerlendir. İkisini ayrı ayrı düzenle. Her değişiklikten sonra testleri çalıştır. Değişiklik gerekmiyorsa gerekçesini kaydet.

| Ölçüt | Kanıt | Tamam |
|---|---|---|
| Değişken adları amacı, birimleri ve kullanılan kavramı açıklıyor. | <ilke ve ilgili kod> | [ ] |
| Fonksiyonlar tek iş yapıyor. Girdileri ve etkileri açık. | <ilke ve ilgili kod> | [ ] |
| Her tür tek bir kaygıyı karşılıyor. | <sorumluluk tarifi ve alanları kullanan metotlar> | [ ] |
| Bağımlılık yönü ve çağıranların güvendiği sözleşmeler korunuyor. | <üreticiden tüketiciye izlenen yol, sorgulanan varsayım ve kanıt> | [ ] |
| Kod kokuları ve karmaşıklık, değişen davranış yolları üzerinden değerlendirildi. | <somut etki, varsa proje ölçümü ve değişiklik kararı> | [ ] |
| İş kuralı tek yerde tanımlı. Değişen yollar ilgili kısıtları koruyor. | <koruma noktası ve doğrulama sonucu> | [ ] |
| Loglar projenin seviye, içerik ve gizlilik kurallarına uyuyor. | <log testi veya kapsam dışı olma gerekçesi> | [ ] |
| Testler FIRST ilkelerine uyuyor. Senaryo, veriler ve beklenen sonuç açık. | <kurulum, bağımlılıklar, kaynak temizliği ve çalıştırma sonuçları> | [ ] |
| Testlerin hataları yakalama gücü korundu. | <önceki senaryo ve doğrulamaların karşılıkları, varsa testlerin kaçırdığı somut hata> | [ ] |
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

## Sub-agent brief contract

---

**A brief supplies the task, its rationale and its limits. The skill supplies the method.**

- **Language:** Write sub-agent prompts, follow-ups and handoffs in English. Keep user communication and project documents in the project's language.
- **First-character `/` discipline:** When invoking a skill, byte 0 of the dispatched brief must be `/` (`/<skill> <id> — <English title>`). Put no greeting, preamble, Markdown heading or outer code fence before `/`.
- **Self-contained, zero indirection:** Carry every fact, rule and stopping point the assignee needs directly inside the brief. Never mention or reference external plan, decision or research paths inside a scoped developer, refactor or blind-reader brief.
- **Inline rationale (multi-source):** Give every non-trivial decision, rule or constraint a concise inline reason: `<decision, rule, or constraint> — Why: <1–2 sentence reason> (basis: <domain rule | software concern | architecture/language invariant | coding principle | security/performance/concurrency constraint | project decision + verified ref/ID>)`.
- **Verify before citing:** Verify every file path, rule ID, command and read-only source alias before quoting or listing it inline. Never invent paths, IDs or knowledge-bank aliases.
- **Read/write separation:** State the read scope and write scope explicitly (`none` for read-only reviews and audits). Reading a dependency grants no edit rights.
- **Delivery boundary:** State `local only` (default) or explicit `push authorized` with the target branch. A brief cannot grant permission to push on its own.
- **Placeholder-free dispatch gate:** Never dispatch a brief that still contains unresolved placeholders (`<...>`, `{{...}}`, `TBD`, `TODO`). While drafting, stop and obtain missing facts (or flag explicit open gaps to the requester) before marking the brief dispatch-ready.
- **Skills fallback:** An agent that can run the skill starts with its slash command; otherwise supply the sections it applies inline, never the skill's file path.

## Prepare an assigned brief

Use one self-contained brief per assignment. Fill the fields below from verified task facts and copy only the assigned steps, criteria and rules. Remove irrelevant rows and keep every affected brief consistent with the assignment. For development work, Clean Code, SOLID, FIRST and project software concerns are primary (not exclusive) bases for inline rationale alongside domain, architecture, language, security, performance and concurrency constraints.

| Assignment | First line and contents |
|---|---|
| Journey | `/<developer> D<n>-<git-username> · Y<m> — <behavior>`. Copy the test boundary, affected types, assigned steps and criteria. |
| Slice | `/<developer> D<n>-<git-username> · slice <k> — <behavior>`. Use the approved acceptance sentence, known facts, earlier changes and exclusions. Prepare it just before dispatch. |
| Parallel Red and Green | Start Red with `/<red-developer>` and Green with `/<green-developer>`, using separate `-red.md` and `-green.md` suffixes before dispatch. Retain the full journey or slice ID. Red stops after failure evidence. Green receives the verified test commit or, if a hook blocked it, the patch and failure evidence on the same base. |
| Refactor | Use the shared **Refactor brief** below in place of the development template. Include the covered IDs, domain intent, change range, any non-negotiable constraints and selected read-only sources. Omit Red, Green and preconceived design assumptions. |

Use actual skill names and verified project commands. The orchestrator commits saved briefs before dispatch. Leave any missing authorization unset.

````markdown
/<assigned-skill> <work-and-step-id> — <English behavior title>

**Task** <assigned role, scope and stopping point>

Do not open unlisted plans, decision files or external sources. If required evidence lies outside the read boundary, report which link could not be verified to the owner.

- **Workspace** <worktree, branch, verified base commit>
- **Delivery** <local only (default) | push authorized to <branch>>
- **Read scope** <relevant project code, callers, dependencies and tests; explicit limits>
- **Write scope** <assigned files or symbols only; none for read-only review>
- **Acceptance criteria** <observable outcome, known facts and out-of-scope work>
- **Test boundary** <interface, relevant tests, changed types and their responsibilities>
- **Decisions & rationale** <key decisions/rules with inline Why + basis (domain rule, concern, architecture/language invariant, coding principle, security/perf/concurrency, project decision)>
- **Sources** <optional: explicitly listed verified read-only sources or banks; omit if unused>
- **Constraints** <violation to prevent, Why it matters, enforcement point and expected evidence>
- **Verification** <commands, scope, success criteria and warning policy>
- **Red** <distinguishing case, expected failure or approved boundary-test exception>
- **Green** <Red handoff, approved design and preserved guarantee>. Fix failures and repeat tests and check on the same revision until both pass, then commit.
- **Refactor** <assigned trigger, scope and checklist, otherwise ID of the pending point>
- **Handoff** <verified criteria, expected output and next owner>

Report the result, evidence, verified revision, commits and open items for each criterion. Do not edit shared plans.
````

## Brief development and verification agents

---

- **Standard:** Use the role defaults below unless the user or project supplied role-specific instructions. Keep task details inside the assigned brief.
- **Carries:** Full work IDs, branch, verified base, ownership, handoff, verified project checks and success criteria for development and refactor roles.
- **Constraints and sources:** Prefer inline rationale first. Give Red the observable outcome, a distinguishing case and its inline rationale; give Green the approved owner, the guarantee to preserve and its inline rationale. Any scoped developer or refactor agent may consult explicitly listed, verified read-only project sources or `kb` banks while keeping plans and decision files closed. Keep the independent reader blind to the plan and intent.
- **Read scope:** Allow developers and refactorers to follow the affected behavior through relevant project code and tests, including callers and dependencies, within explicit limits. Blind readers receive only tests and the code they reach.
- **FIRST inline note:** For test writing or test refactoring, include the assigned skill’s FIRST section once when supplying its method inline instead of via a slash command.

| Role | Brief carries | Agent reads | Report |
|---|---|---|---|
| Developer | Full journey, test boundary, touched types, inline rationale and constraints; for an unplanned slice, its acceptance sentence, known facts and exclusions | Affected code and tests within the permitted read scope | Each criterion with evidence, commits and open items |
| Parallel Red | `/<red-developer>`; test boundary, shared base, acceptance condition, distinguishing case and inline rationale | Tests and base code in its separate worktree | Expected failure, base revision and test commit or verified patch |
| Parallel Green | `/<green-developer>`; approved owner, preserved guarantee, Red handoff, inline rationale and check loop | Production code and verified Red tests in its separate worktree | Combined test and check evidence on the same revision, and Green commit |
| Refactor | Domain intent, change range, non-negotiable constraints with rationale, optional read-only sources and verification | Relevant project code, tests and listed read-only sources | Evidence per criterion, changes made, separate findings and residual risks |
| Blind read | Neutral scope label, read-only mode, test/code read scope and optional inline readability checklist | Tests and reachable production code only | Inferred behavior, unclear cases and evidence |

### Refactor brief

Use this short, unbiased outline for a scoped refactor, including an inline assignment. State the domain intent, the change range and any non-negotiable constraints without prescribing the code trace or design assumptions—let the refactoring skill discover the code paths, evaluate smells and report findings independently. Do **not** add `Trace` or `Assumptions to check` sections. Include read-only project sources (such as `kb` banks) when selected. Omit optional fields that do not apply. For an implementation pass after an audit, add only the accepted findings assigned to that worker.

````markdown
/<refactoring skill> <point> — <covered work IDs>

- **Intent** — <what this change is meant to accomplish in the domain>
- **Changes** — <base..tip range and touched units, audit or edit mode, branch and worktree, delivery: local only | push authorized to <branch>>
- **Constraints** — <optional: non-negotiable acceptance criteria or invariants to preserve — Why: concise rationale>
- **Sources** — <optional: verified read-only project sources or `kb` banks, e.g. coding principles, language rules, software concerns>
- **Scope** — <read scope (related code and tests); write scope (assigned files/symbols, or none for audit)>
- **Verification** — <verified test and check commands, scope and warning policy>
````

### Blind-read brief

Keep the reader completely unbiased. Do **not** include `Intent`, `Acceptance criteria`, `Decisions & rationale`, `Constraints`, `Sources`, commit messages, plan paths or decision-file paths. Use a neutral scope label that does not reveal the expected behavior, and supply only the allowed fields below:

````markdown
/clean-code-test-readability <id> — <neutral English scope label>

- **Mode** — read-only; write scope: none
- **Read scope** — <test files and reachable production code only>
- **Checklist** — <optional: inline readability checklist, only if the runner cannot invoke the skill>
- **Report** — <inferred behavior, unclear cases and supporting evidence>
````
