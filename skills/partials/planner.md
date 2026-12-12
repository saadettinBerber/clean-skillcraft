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
- **Red:** The test in the family's form (its name says the behavior), setup, expected result, why it fails today and the applicable principle and its source when specified.
  - A test that may pass at once still locks a boundary; say so instead of inventing a failure.
- **Green:** Describe the approved behavior and design, relevant source rules and the test/check loop. Keep the loop in every format.
- **Log:** When the behavior must leave a log, name the event, its level by the project's convention, its fields and the test that checks it. Otherwise write no log line.
- **Refactor:** Link each journey to its planned point. With deferred refactoring keep Red and Green (including the check) in the journey. Put variable, function, type, logic and logging criteria at the point that owns them, with applicable source locators. Include the full checklist even if the journey format is brief.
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

**Red:** `<test>`

- **Test adı:** <ailenin test biçiminde davranış cümlesi>
- **Kurulum:** <...>
- **Beklenen:** <...>
- **Kırılma nedeni:** <bugün neden kırılır?>
- **Kural** <ilke ve varsa kaynak konumu>

**Green:** <onaylanan davranış ve tasarım>

- <dile özgü ilkenin uygulanışı ve varsa kaynak konumu>
- Testleri ve `<Red öncesi tabandan itibaren değişiklikleri denetleyen proje komutu>` komutunu çalıştır. Hataları giderip ikisini de tekrarla. Testler geçip denetim hatasız bitince Green commit’ini oluştur.
- **Log:** <olay, seviye, alanlar ve testi; log gerekmiyorsa bu satır yazılmaz>

**Refactor:** <nokta, kapsam ve tam kontrol listesini uygulayacak rol>

**Ölçütler:**

| Ölçüt | Kanıt | Tamam |
|---|---|---|
| **Red:** `<test>`, <kırılma nedeni> ile kırılıyor | Red commit'indeki test çıktısı | [ ] |
| **Green:** Planlanan davranış gerçekleşti, testler geçti ve denetim hata vermedi | Test ve denetim çıktıları, Green commit’i | [ ] |
| **Değişken:** <...> <ilke ve kanıt> | <bakılacak yer> | [ ] |
| **Fonksiyon:** <...> <ilke ve kanıt> | <bakılacak yer> | [ ] |
| **Tür:** <tarif ve tek yazılım kaygısı korunuyor mu; alan-metot tablosunda ayrılmak isteyen grup var mı?> <ilke ve kanıt> | `research.md`'deki tarif, alan-metot tablosu | [ ] |
| **Mantık:** <kural tek yerde mi; testler ve yazılım kaygısıyla aynı şeyi mi söylüyor?> <ilke ve kanıt> | <kuralın yeri> | [ ] |
| **Log:** <seviye, içerik, gizli veri, enjeksiyon> <ilke ve kanıt> | <log testi> | [ ] |
| **Denetim:** Green içinde uyarılar düzeltildi ya da gerekçeleri kaydedildi | `<Red öncesi tabandan itibaren değişiklikleri denetleyen proje komutu>` çıktısı | [ ] |

**Dönüş:**

- Sıradaki adım refactor ise önce onu tamamla. Sonra plana göre ilerle.
- Bir test kırıldıysa değişikliği düzelt ya da geri al; green'e dön.
- Refactor yeni bir davranış gerektirdiyse yeni yolculuk aç; red ile başla.

## Refactor

<Nokta ve tetikleyen adım> sonrasında <kapsamdaki yolculuklara> tam refactor kontrol listesini uygula.

**Ölçütler:**

| Ölçüt | Kanıt | Tamam |
|---|---|---|
| **Değişken, Fonksiyon, Tür, Mantık, Log:** <yolculuk tablosundaki gibi, her biri ayrı satır, bütün yolculuklar için> | <bakılacak yer> | [ ] |
| **Denetim:** Her uyarı düzeltildi ya da gerekçesi yazıldı | `<refactor tabanından itibaren etkilenen birimleri denetleyen proje komutu>` çıktısı | [ ] |

**Dönüş:** Bir test kırıldıysa değişikliği düzelt ya da geri al. Yeni davranış gerektiyse yeni yolculuk aç; red ile başla.

## Bitiş

`D<n>-<git-username>` işi, testler davranışı anlattığında ve son kontroller geçtiğinde biter.

- [ ] Yolculukların testleri geçiyor; etkilenen bileşenlerin testleri de koşuldu.
- [ ] Kural tek yerde karar veriyor; kod, testler ve yazılım kaygısı aynı şeyi söylüyor.
- [ ] Değişen her tür tek iş yapıyor: 25 kelimelik tarifi tutuyor, tek bir yazılım kaygısına hizmet ediyor.
- [ ] Dalın başlangıcından itibaren etkilenen tüm birimler doğrulandı.
- [ ] Kapanışta yapılması kararlaştırılan ek kontroller varsa sonuçları doğrulandı.
- [ ] Belgesiz okuma standardın dediği zamanda yapıldı; bulduğu eksikler kapandı.
- [ ] Varsa kaygı kaynağı doğrulandı ve gereken güncelleme veya öneri kaydedildi.
- [ ] Refactor standardın dediği yerde yapıldı; ölçütleri işaretli.
- [ ] İşin açık satırları ve varsa geçici plan dosyaları kapanışta kaldırıldı.

````

## docs/plans/sub-agent/D<n>-<git-username>-Y<m>.md

---

**Each journey gets a self-contained prompt; the agent that gets it opens no plan file.**

- **Holds:** The full item ID, the whole journey (red, green, criteria table and return), the item's test boundary section, the `Değişen türler` rows of the types the journey touches and the standard's `Ek kural` rules the agent must follow, taken from the approved plan and selected project guidance. Nothing the agent needs is left to read elsewhere.
- **Source context:** Copy applicable rules and verified source locations into every brief, including slices. Split a parallel Red/Green brief by role, scope and handoff. Red reports failure evidence on the base and stops. Green receives the Red commit before verification.
- **Refactor prompt:** List every covered item by its full ID. For an explicit point, prepare a brief (file name `R<n>.md` when saved) with trigger, scope, base, test boundary, affected types, relevant concerns, all applicable criteria and the command `/<refactoring skill> R<n>`. With `iş sonunda`, `D<n>-<git-username>-R.md` holds the item's `Refactor` section instead of a journey. With `grup sonunda`, `S<k>-R.md` (k: the group's number in the order table) holds every group item's `Refactor` section, test boundary and touched types. For item or group briefs the first line starts the **refactoring skill**: `/<refactoring skill> D<n>-<git-username> · Refactor` or `/<refactoring skill> S<k> · Refactor`.
- **Copy:** Copy the assigned parts verbatim. For one agent keep both Red and Green steps. For split roles omit steps outside the assignment and replace `Dönüş` with the handoff and report. Name paired briefs `D<n>-<git-username>-Y<m>-red.md` and `D<n>-<git-username>-Y<m>-green.md` (use the slice ID for slices).
- **Journey or slice first line:** The **developer** as a slash command, `/<developer> D<n>-<git-username> · Y<m>: <davranış>`, with the family's real skill name. A DSH session receives the file with `dshctl send <id> - < <prompt>.md`.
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

- **Yer:** `<worktree>`, `<dal>` dalı; push yok.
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
