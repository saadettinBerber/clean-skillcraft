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
