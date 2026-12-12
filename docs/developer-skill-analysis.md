# `java-developer` ve `rust-developer` incelemesi

Bu rapor değişiklik öncesindeki sürümü inceliyor. [Güncel görev sınırları ve 22 skill’in incelemesi](skill-review.md) yapılan düzenlemeleri özetliyor.

**Önce geliştiricinin hangi noktada duracağını netleştirelim.** İki skill de onaylı bir işi geliştirmek için kullanılıyor. Ancak yalnızca Green görevi alan ajan da iş dağıtma, bağımsız inceleme düzenleme ve geçici plan dosyalarını temizleme talimatlarını okuyor.

Örneğin `D1-ayse` işinde `Y2` için Green görevi alan ajan, doğrulanmış Red testlerini kendi değişikliğiyle birleştirir. Testler ve değişiklik denetimi aynı kod üzerinde geçene kadar hataları giderir. Commit’i, test sonuçlarını ve bekleyen `R1` adımını bildirip durur. `R1` planda `Y4` sonrasındaysa bu aşamada yeni ajan açmasına veya dalı kapatmasına gerek yoktur.

## Tekrarlar nerede?

[İncelenen sürümde](https://github.com/saadettinBerber/clean-skillcraft/tree/c3c0a925a3da3dc54f4b87db01bbae95732faeff) [Java](https://github.com/saadettinBerber/clean-skillcraft/blob/c3c0a925a3da3dc54f4b87db01bbae95732faeff/skills/java-developer/SKILL.md) 715, [Rust](https://github.com/saadettinBerber/clean-skillcraft/blob/c3c0a925a3da3dc54f4b87db01bbae95732faeff/skills/rust-developer/SKILL.md) 722 satır. Java’da 35–676 ve Rust’ta 36–677 arasındaki 642 satır birebir aynı. Bu ortaklık [üreticinin](https://github.com/saadettinBerber/clean-skillcraft/blob/c3c0a925a3da3dc54f4b87db01bbae95732faeff/src/generate.rs#L74-L83) iki dilde aynı kaynakları kullanmasından geliyor. Ortak ilkeler ve biçimlendirme her çıktıda birer kez bulunuyor.

| Aynı çıktıda tekrarlanan kural | Bulgu | Öneri |
|---|---|---|
| Green döngüsü | [İş akışı](https://github.com/saadettinBerber/clean-skillcraft/blob/c3c0a925a3da3dc54f4b87db01bbae95732faeff/skills/partials/workflow.md#L34-L38) ve [geliştirici](https://github.com/saadettinBerber/clean-skillcraft/blob/c3c0a925a3da3dc54f4b87db01bbae95732faeff/skills/partials/developer.md#L41-L48) test, denetim, düzeltme ve commit sırasını ayrı ayrı anlatıyor. | Döngüyü tek ortak bölümde tanımla. Etkilenen bağımlılıkları, uyarıların gerekçesini ve Red öncesi tabanı koru. |
| Refactor doğrulaması | [İş akışı](https://github.com/saadettinBerber/clean-skillcraft/blob/c3c0a925a3da3dc54f4b87db01bbae95732faeff/skills/partials/workflow.md#L40-L44), [geliştirici](https://github.com/saadettinBerber/clean-skillcraft/blob/c3c0a925a3da3dc54f4b87db01bbae95732faeff/skills/partials/developer.md#L50-L58) ve [refactor listesi](https://github.com/saadettinBerber/clean-skillcraft/blob/c3c0a925a3da3dc54f4b87db01bbae95732faeff/skills/partials/refactoring.md#L93-L103) denetim kapsamını yeniden tarif ediyor. | Plan zamanı ve kapsamı belirlesin. Geliştirici sıradaki noktayı izlesin. Doğrulama yöntemi refactor bölümünde bir kez anlatılsın. |
| Kod yorumları | Kod yorumu yazma yasağı Java’da 231, 259 ve 448. satırlarda, Rust’ta 232, 260 ve 449. satırlarda geçiyor. | Kuralı biçimlendirme katmanında tut. [Rust’ın herkese açık API belgeleme kuralıyla](https://github.com/saadettinBerber/clean-skillcraft/blob/c3c0a925a3da3dc54f4b87db01bbae95732faeff/skills/partials/rust-refactoring.md#L17) ilişkisini açıklığa kavuştur. |

Metindeki tekrar sayısı, komutun kaç kez çalıştığını göstermez. Aynı denetimin gerçekten tekrarlandığını saptamak için çalıştırılan komut, taban commit’i ve denetlenen kod karşılaştırılmalı.

## Skill adı ile içeriği nerede ayrışıyor?

| Bulgu | Etkisi ve önerilen sınır |
|---|---|
| [Geliştiriciye verilen görev](https://github.com/saadettinBerber/clean-skillcraft/blob/c3c0a925a3da3dc54f4b87db01bbae95732faeff/skills/partials/developer.md#L5-L12) ile [ajan dağıtımı](https://github.com/saadettinBerber/clean-skillcraft/blob/c3c0a925a3da3dc54f4b87db01bbae95732faeff/skills/partials/workflow.md#L16-L32) aynı metinde. [Ajan tablosu](https://github.com/saadettinBerber/clean-skillcraft/blob/c3c0a925a3da3dc54f4b87db01bbae95732faeff/skills/partials/agent-prompts.md#L11-L20) araştırma ve plan incelemesini de kapsıyor. | Red veya Green görevi alan ajan kendi dosyalarını, tabanını ve devir koşulunu görsün. Ajan sayısını, worktree’leri ve birleştirmeyi orkestratör yönetsin. |
| [İş kapanışı](https://github.com/saadettinBerber/clean-skillcraft/blob/c3c0a925a3da3dc54f4b87db01bbae95732faeff/skills/partials/developer.md#L60-L76) bağımsız okuma, ortak belgeleri güncelleme ve geçici dosyaları silme kuralları içeriyor. | Mevcut metin sınırlı görevde raporla durmayı söylüyor. Bu ayrımı girişte görünür kıl. Tek başına işi yürüten geliştiricinin kapanış yeteneğini koru. Orkestrasyonda ortak dosyaların tek sahibi orkestratör olsun. |
| [Java](https://github.com/saadettinBerber/clean-skillcraft/blob/c3c0a925a3da3dc54f4b87db01bbae95732faeff/skills/templates/java-developer.template.md) ve [Rust](https://github.com/saadettinBerber/clean-skillcraft/blob/c3c0a925a3da3dc54f4b87db01bbae95732faeff/skills/templates/rust-developer.template.md) şablonları tam refactor listesini de alıyor. | Kendi başına çalışan geliştirici bu listeye ihtiyaç duyuyor. Orkestrasyon altında planlı refactor görevini [ilgili skill](https://github.com/saadettinBerber/clean-skillcraft/blob/c3c0a925a3da3dc54f4b87db01bbae95732faeff/skills/cores/orchestrator.md#L69) üstleniyor. Aynı kapsamın iki kez denetlenmesini önlemek için sorumluyu planda belirt. |
| Her iki dilde de [biçimlendirme](https://github.com/saadettinBerber/clean-skillcraft/blob/c3c0a925a3da3dc54f4b87db01bbae95732faeff/skills/templates/clean-code-formatting.template.md#L24) ve [davranış testi](https://github.com/saadettinBerber/clean-skillcraft/blob/c3c0a925a3da3dc54f4b87db01bbae95732faeff/skills/templates/clean-code-tests.template.md#L48) örnekleri Python. | Java örneği JUnit 5 ve Türkçe `@DisplayName`, Rust örneği `#[test]` ve davranışı anlatan bir işlev adı göstersin. Ortak örnekler dilden bağımsız anlatılabilir. |

## Hangi bilgiler projeye ait?

[Java](https://github.com/saadettinBerber/clean-skillcraft/blob/c3c0a925a3da3dc54f4b87db01bbae95732faeff/skills/partials/java-family.md#L16-L25) ve [Rust](https://github.com/saadettinBerber/clean-skillcraft/blob/c3c0a925a3da3dc54f4b87db01bbae95732faeff/skills/partials/rust-family.md#L16-L26) aile tabloları komut adlarını ve iç işleyişlerini toplam 14 skill’e taşıyor. Ayrıca ortak metinler `--class` ve `--since` seçeneklerini, [Java](https://github.com/saadettinBerber/clean-skillcraft/blob/c3c0a925a3da3dc54f4b87db01bbae95732faeff/skills/partials/java-refactoring.md#L20) ve [Rust](https://github.com/saadettinBerber/clean-skillcraft/blob/c3c0a925a3da3dc54f4b87db01bbae95732faeff/skills/partials/rust-refactoring.md#L23) ekleri ise eşikleri ve çıkış kodlarını sabitliyor. Yalnızca komut adlarını değiştirmek bu bağımlılığı gidermez.

| Skill’in koruyacağı davranış | Projenin belirleyeceği ayrıntı |
|---|---|
| Green içinde etkilenen testleri ve değişiklik denetimini birlikte tekrarla. | Komut, değişiklik aralığının nasıl verileceği ve uyarıların nasıl okunacağı |
| Planlı refactor noktasında kapsanan tüm değişiklikleri doğrula. | Sınıf, dosya veya modül kapsamını denetleyen araç ve ayarları |
| Kapanışta hangi kontrollerin hangi kod üzerinde geçtiğini bildir. | Final ve mutasyon testlerinin kapsamı, sıklığı, komutu ve sorumlusu |

Araç seçimi sohbetten, `AGENTS.md` veya varsa `decision.md` üzerinden alınabilir. Sınırlı görevde doğrulanmış komutlar ve başarı koşulları ajan talimatına eklenmeli. Zorunlu bir denetim çalıştırılamazsa eksik kapsam açıkça bildirilmeli.

**Final sıklığı hâlâ açık bir karar.** [Planlayıcı](https://github.com/saadettinBerber/clean-skillcraft/blob/c3c0a925a3da3dc54f4b87db01bbae95732faeff/skills/partials/planner.md#L55) “Karar verilmedi” seçildiğinde mevcut kontrolleri koruyor. [Geliştirici](https://github.com/saadettinBerber/clean-skillcraft/blob/c3c0a925a3da3dc54f4b87db01bbae95732faeff/skills/partials/developer.md#L68-L71) dal sonunda, [orkestratör](https://github.com/saadettinBerber/clean-skillcraft/blob/c3c0a925a3da3dc54f4b87db01bbae95732faeff/skills/cores/orchestrator.md#L70) iş sonunda ve [hedef dalda](https://github.com/saadettinBerber/clean-skillcraft/blob/c3c0a925a3da3dc54f4b87db01bbae95732faeff/skills/cores/orchestrator.md#L92) doğrulama tarif ediyor. Bu kapsamlar farklı olabilir. Rust’ta final komutu tüm testleri zaten içerdiğinden hedef dalda tam test paketinin iki kez çalışması mümkün.

## Önerilen değişiklik sırası

1. [Geliştirici](https://github.com/saadettinBerber/clean-skillcraft/blob/c3c0a925a3da3dc54f4b87db01bbae95732faeff/skills/partials/developer.md) girişinde atanan adımı ve durma koşulunu belirt. Ortak iş akışından her role yalnızca kullanacağı talimatları ekle. Aynı ajanın birden fazla yolculuğu sürdürebilmesini koru.
2. Green döngüsünü tek kaynaktan üret. Araç adlarını ve seçeneklerini proje tercihlerine bağlarken [plan şablonlarını](https://github.com/saadettinBerber/clean-skillcraft/blob/c3c0a925a3da3dc54f4b87db01bbae95732faeff/skills/partials/planner.md#L138), [orkestratörü](https://github.com/saadettinBerber/clean-skillcraft/blob/c3c0a925a3da3dc54f4b87db01bbae95732faeff/skills/cores/orchestrator.md#L82) ve [sonraki adım önerilerini](https://github.com/saadettinBerber/clean-skillcraft/blob/c3c0a925a3da3dc54f4b87db01bbae95732faeff/skills/cores/next-step.md#L41) birlikte güncelle.
3. Dil örneklerini ve ortak kuralları kaynak şablonlarda düzelt. [Üretim kurallarına](https://github.com/saadettinBerber/clean-skillcraft/blob/c3c0a925a3da3dc54f4b87db01bbae95732faeff/AGENTS.md) göre skill’leri yeniden üret. Değişiklikleri hem tek başına hem orkestrasyon altında dene.

## Revizyonu nasıl doğrularız?

1. **Sınırlı görev** — Yalnızca Red alan ajan beklenen hatayı kanıtlayıp devreder. Green ajanı doğrulanmış testlerle çalışır, atanan adımda durur.
2. **Ardışık geliştirme** — Aynı ajan planlanan bağlam sınırına kadar devam eder. Her Green kendi denetimini geçer. Dört yolculuğu kapsayan `R1` yalnızca planlanan noktada uygulanır.
3. **Paralel geliştirme** — İki worktree’yi kapsayan refactor, birleşik kod üzerinde ortak tabandan doğrulanır. Her iki işin kabul testleri korunur.
4. **Araç değişimi** — Proje farklı bir denetim komutu seçtiğinde eski komut ve seçenekleri çağrılmaz. Başarısız denetim Green’i açık tutar.
5. **Bağımsız kullanım** — Orkestratör olmadan çalışan geliştirici de planlı refactor, bağımsız okuma ve kapanış yükümlülüklerini tamamlayabilir.
