## Plan, then stop

---

**Reuse current research, present the plan and stop for approval. Planning never starts implementation or dispatches development work.**

- For standalone onboarding or harness configuration use `/development-setup`. For a decision record alone use `/decision`. When planning, reuse their confirmed choices and flag stale evidence. Neither skill is a prerequisite. Keep settings and implementation unchanged during planning.
- Follow the project's decision guide when available. Reuse existing decisions from the conversation and project instructions. Ask only about missing choices that affect the work.
- Write the requested plan files. When the project or user keeps decisions in `AGENTS.md` or the conversation, use that context and present the summary in the response. Do not create a duplicate decision file or edit `AGENTS.md` unasked.
- Run the **plan review** before approval. Show findings, apply accepted revisions and identify open questions that block an item.
- Report the plan locations or inline summary. Leave production and test code unchanged.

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

## Prepare an assigned brief

Use one self-contained brief per assignment. Fill the common fields below from the approved plan and copy only the assigned steps, criteria and rules. Remove irrelevant rows. Update affected briefs with the plan. The agent needs no other planning document.

| Assignment | First line and contents |
|---|---|
| Journey | `/<developer> D<n>-<git-username> · Y<m> — <behavior>`. Copy the test boundary, affected types, assigned steps and criteria. |
| Slice | `/<developer> D<n>-<git-username> · dilim <k> — <behavior>`. Use the approved acceptance sentence, known facts, earlier changes and exclusions. Prepare it just before dispatch. |
| Parallel Red and Green | Start Red with `/<red-developer>` and Green with `/<green-developer>`, using separate `-red.md` and `-green.md` suffixes before dispatch. Retain the full journey or slice ID. Red stops after failure evidence. Green receives the verified test commit or, if a hook blocked it, the patch and failure evidence on the same base. |
| Refactor | Use the shared **Refactor brief** below in place of the development template. Include the covered IDs, domain intent, change range, any non-negotiable constraints and selected read-only sources. Omit Red, Green and preconceived design assumptions. |

Use actual skill names and project commands. Write the assigned brief in English, translating the following project-language prompts. The orchestrator commits saved briefs before dispatch. Leave any missing authorization unset. A brief cannot grant permission to push on its own.

````markdown
/<atanan skill> <iş ve adım kimliği> — <davranış>

**Görev** <yalnızca atanan rol, kapsam ve durulacak nokta>

Plan ve karar dosyalarını veya dış kaynakları açma. Gerekli kanıt okuma sınırının dışındaysa hangi bağlantıyı doğrulayamadığını görev sahibine bildir.

- **Çalışma alanı** <worktree, dal, taban commit’i ve varsa push kararı>
- **Okuma kapsamı** <davranışı izlemek için ilgili proje kodu, çağıranlar, bağımlılıklar ve testler, varsa açık sınırlar>
- **Yazma kapsamı** <yalnız atanmış dosyalar veya semboller, salt okunur incelemede hiçbir dosya>
- **Kabul koşulu** <gözlenebilir sonuç, bilinenler ve kapsam dışı işler>
- **Test sınırı** <arayüz, ilgili testler, değişen türler ve sorumlulukları>
- **İlkeler** <uygulanacak kurallar, kaygılar ve doğrulanmış kaynaklar>
- **Kısıt** <bu görevde önlenecek ihlal, koruma noktası ve beklenen kanıt>
- **Doğrulama** <komutlar, kapsam, başarı ölçütü ve uyarı kuralı>
- **Red** <ayırt edici örnek, beklenen kırılma veya onaylı sınır testi istisnası>
- **Green** <Red devri, onaylı tasarım ve korunan güvence>. Hataları giderip testleri ve denetimi aynı kod üzerinde tekrarla. İkisi de geçince commit oluştur.
- **Refactor** <atanmışsa tetikleyici, kapsam ve kontrol listesi, aksi hâlde bekleyen noktanın kimliği>
- **Devir** <doğrulanacak ölçütler, beklenen çıktı ve sonraki sorumlu>

Her ölçütün sonucunu, kanıtını, doğrulanan sürümü, commit’leri ve açık kalanları bildir. Ortak planı güncelleme.
````
