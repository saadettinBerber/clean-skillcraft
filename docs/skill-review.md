# Skill incelemesi ve görev sınırları

[İlk incelemede](developer-skill-analysis.md) geliştiriciye verilen görev ile ortak şablonlardan gelen talimatların yer yer çakıştığını gördük. Aşağıdaki tablolar 42 skill’in çıktısını ve nerede duracağını gösteriyor.

## Java ve Rust

Her satır iki dil için de geçerli. Örneğin `developer` satırı hem `java-developer` hem `rust-developer` için geçerli.

| Rol | Beklenen çıktı | Görev sınırı |
|---|---|---|
| [thinking-before-coding](../skills/partials/research.md) | Kanıtlar, tasarım önerisi ve açık sorular | Doğrudan çağrıldığında tasarımda durur. Planlama sırasında eldeki güncel bulguları kullanır. |
| [planner](../skills/partials/planner.md) | Dosyada veya sohbette karar özeti, iş sırası, refactor noktaları ve görevler | Plan incelemesinden sonra onay bekler. Geliştirmeyi başlatmaz. |
| [plan-review](../skills/cores/plan-review.md) | Plandaki konumu, dayanağı ve etkisi belli bulgular | Dosyaları değiştirmez. Kabul edilen düzeltmeleri planlayıcıya bırakır. |
| [developer-red](../skills/partials/developer-red.md) | Yanlış çözümü ayırt eden Red testi (veya onaylı sınır testi), beklenen hata kanıtı ve test commit’i/yaması | Üretim kodunu değiştirmez. Green, refactor veya plan güncellemesi yapmadan kanıtı iletip durur. |
| [developer-green](../skills/partials/developer-green.md) | Onaylı tasarımın en küçük uygulaması, birleşik Red+Green test ve denetim sonuçları, Green commit’i | Refactor, bağımsız okuma, kapanış veya plan güncellemesi yapmadan bekleyen refactor noktasını bildirip durur. |
| [developer](../skills/partials/developer-sequential.md) | Sıralı Red+Green yolculuklarda testler, korunan güvence, commit’ler ve planlanan refactor çıktıları | Planla çelişen kanıtı şef ajana bildirir. Yalnızca etkilenen adımı bekletir. |
| [refactoring](../skills/partials/refactoring.md) | Davranışı izleyerek sınadığı varsayımlar, güvenli iyileştirmeler ve açık riskler | Yalnızca izin verilen dosya veya sembolleri değiştirir. Davranış değişikliklerini ve eksik testleri ayrı bildirir. |
| [orchestrator](../skills/cores/orchestrator.md) | Doğrulanmış birleşik değişiklik ve işlerin güncel durumu | Bulguları kanıtlarıyla değerlendirir. Yeni davranışı Red’e, mevcut davranışın eksik kanıtını sınır testine yönlendirir. |
| [next-step](../skills/cores/next-step.md) | Mevcut kanıt ve sıradaki adım | Öneriyi sunduktan sonra durur. Ajan açmaz ve komut çalıştırarak işe başlamaz. |

## Markdown ve yazım

Bu on skill standart Markdown kullanır. Belgeyi doğrudan `.md` olarak okuyabilir ve paylaşabilirsin.

| Skill | Ne zaman kullanılır? |
|---|---|
| [simple](../skills/simple/SKILL.md) | Açıklamayı, yanıtı veya durum bilgisini anlamını koruyarak kısaltır. |
| [readable](../skills/readable/SKILL.md) | Talimatları gruplar. Koşulları ilgili adımla birlikte tutar ve işlem sırasını korur. |
| [basic-make-notes](../skills/basic-make-notes/SKILL.md) | Sohbeti görmeyen okurun da anlayacağı kısa bir not hazırlar. |
| [turkish-writing](../skills/turkish-writing/SKILL.md) | Türkçe anlatımı, terimleri ve yazımı düzenler. Komutları olduğu gibi korur. |
| [markdown-page](../skills/markdown-page/SKILL.md) | Verilen metni veya mevcut sayfayı içeriğini koruyarak Markdown’a dönüştürür. |
| [generate-markdown](../skills/generate-markdown/SKILL.md) | İstek ve kaynaklardan yola çıkarak okura uygun yeni bir belge yazar. |
| [generate-markdown-with-review](../skills/generate-markdown-with-review/SKILL.md) | Belgeyi yazar, düzenini denetler ve teslimden önce hataları düzeltir. |
| [visual-verification](../skills/visual-verification/SKILL.md) | Mevcut belgenin düzenini inceler. Önizlemede hangi görünümleri kontrol edebildiğini bildirir. İstenirse düzeltir. |
| [verified-notes](../skills/verified-notes/SKILL.md) | Birincil kaynaklardan not çıkarır, ayrı bir inceleme yapılıp yapılmadığını belirtir ve bulguları doğrulayıp metni düzeltir. |
| [verified-notes-reviewer](../skills/verified-notes-reviewer/SKILL.md) | Mevcut notu birincil kaynaklarla karşılaştırır. Dosyayı değiştirmeden bulguları ve doğrulayamadığı noktaları bildirir. |

## Ortak skill’ler

İlk kullanım ve kısıtlı kaynak örnekleri için [geliştirme düzenini seçme](development-setup.md) rehberine bak.

| Skill | Gözden geçirilen sorumluluk |
|---|---|
| [development-setup](../skills/development-setup/SKILL.md) | Projeyi ve kaynak sınırlarını inceler. Uygulanabilir bir çalışma düzeni önerir. Açıkça istenirse desteklenen proje ayarlarını yapılandırır. |
| [agents-md](../skills/agents-md/SKILL.md) | Doğrulanmış depo kanıtlarıyla kök ve alt modül `AGENTS.md` rehberlerini oluşturur, günceller veya salt okunur denetler. İncelemede bulguları bildirip dosyaları değiştirmez. |
| [decision](../skills/decision/SKILL.md) | Onaylanmış kararları kaydeder veya günceller. Doğrulama istendiğinde dosyayı değiştirmeden eksikleri bildirir. |
| [skill-crafting](../skills/skill-crafting/SKILL.md) | Skill oluşturur, günceller veya inceler. Adın görevle neden uyuştuğunu ve Decorator katmanının çekirdeğe ne eklediğini açıklar. İncelemede bulguları bildirir ve dosyaları değiştirmez. |
| [codebase-research](../skills/codebase-research/SKILL.md) | Çalışan kod yolunu, bağımlılıkları ve belirsizliği gösterir. Doğrudan soruda bulguyla yetinir. |
| [thinking-before-coding](../skills/thinking-before-coding/SKILL.md) | Kuralın sahibini, bağımlılık yönünü, atomik işlemleri, hata yollarını ve gerekli kanıtları belirler. Onaylı planı tekrar araştırmaya açmaz. |
| [clean-code-principles](../skills/clean-code-principles/SKILL.md) | [SOLID, tasarım sadeliği ve bağımlılık sınırlarını](skill-decorator.md#tasarım-kararları-ve-doğrulama) somut bir değişiklik üzerinden değerlendirir. İnceleme sırasında kodu değiştirmez. |
| [clean-code-formatting](../skills/clean-code-formatting/SKILL.md) | Dosyayı okuma sırasına göre düzenler. Davranışı, sözleşmeleri ve gerekli API belgelerini korur. |
| [clean-code-coding](../skills/clean-code-coding/SKILL.md) | Onaylanan davranışı uygular. Veri ile davranışı ayırır, eksik değerleri, hataları ve eşzamanlı erişimi yönetir. |
| [clean-code-tests](../skills/clean-code-tests/SKILL.md) | Tasarımın riskine göre sözleşme, mimari veya davranış testini seçer. [FIRST ilkelerine](../skills/partials/first.md) göre test yazar ve doğrular. |
| [clean-code-test-readability](../skills/clean-code-test-readability/SKILL.md) | Testlerden anlaşılan davranışı ve belirsiz noktaları bildirir. Geliştiricinin kendi doğrulamasından bağımsız çalışır. |
| [clean-code-production-refactoring](../skills/clean-code-production-refactoring/SKILL.md) | Testleri sabit tutar. 43 ölçütü uygular. [12 kod kokusunu](../skills/partials/code-smells.md) ve [karmaşıklığı](../skills/partials/complexity.md) somut etkileriyle değerlendirir. |
| [clean-code-test-refactoring](../skills/clean-code-test-refactoring/SKILL.md) | Üretim kodunu sabit tutar. FIRST’e göre test verilerini, kurulumu ve doğrulamaları düzenler. Önceden yakalanan hataların hâlâ yakalanabildiğini kontrol eder. |
| [clean-code-refactoring](../skills/clean-code-refactoring/SKILL.md) | İki incelemeyi aynı noktada yürütür. Üretim kodunu ve testleri ayrı ayrı değiştirir. Her değişikliği doğrular ve sonuçları birlikte bildirir. |

## Kısıtlar ve korunma yöntemleri

Kalıcı kural ve gerekçesi yazılım kaygıları bilgi bankasında tutulur. `decision.md` içindeki `Kaynaklar` tablosu bankanın konumunu gösterebilir. İlgili işin planında yalnızca o değişikliğin etkilediği kısıtlar yer alır. Ayrı planı olmayan bir dilimde bu bilgiler doğrudan görev metnine girer.

Örneğin iki ayrı kanaldan ürün kaydı alan bir uygulamada her iki istek de aynı anda stok kodunu boşta görebilir. Aşağıdaki iş planı, bu durumda hangi bileşenin son kararı verdiğini gösteriyor. Banka adı ve kayıt numaraları örnektir.

| Kısıt ve kaynak | Nerede ve nasıl korunacak? | Doğrulama |
|---|---|---|
| Pozitif başlangıç stoğu · `örnek-kaygılar/12` | İstek ve toplu aktarım aynı dönüştürücüyü kullanır. Dönüştürücü yalnızca pozitif stok miktarlarını kabul eder. | Y1 · Her iki girişte de 0 reddedilir, 1 kabul edilir. Reddedilen satır kaydedilmez. |
| Benzersiz stok kodu · `örnek-kaygılar/17` | Veritabanı stok koduna benzersizlik kısıtı uygular. | Y2 · İki kanaldan aynı kodla eş zamanlı kayıt denendiğinde biri başarılı olur, diğeri çakışma bildirir. Tek kayıt kalır. |

İki kanal ayrı worktree’lerde geliştirildiyse orkestratör birleşik sürümde bu senaryoların sonuçlarını doğrular. [Şablon testleri](../tests/planning.rs) Java ve Rust planlayıcılarında kısıt tablosunun iş planında kalmasını ve görev metninin ilgili kısıt için yer ayırmasını denetler.

## Refactor ajanına giden bağlam

Java ve Rust planlayıcıları ile şef ajanları [aynı görev şablonunu](../skills/partials/agent-prompts.md#refactor-brief) kullanır. Şablon kısa ve önyargısızdır: değişikliğin domain amacını, `base..tip` aralığını, varsa değişmez kabul kısıtlarını, seçili salt okunur kaynakları (ör. kodlama ilkeleri veya yazılım kaygıları `kb` bankalarını), okuma/yazma kapsamını ve doğrulama komutlarını verir; kod akışını veya tasarım varsayımlarını önden dikte etmez.

Ajan, plan ve karar dosyalarını açmadan kodu ve `diff`’i ilk elden inceler. Yazma yetkisi atanmış dosya veya sembollerle sınırlı olsa bile izin verilen okuma kapsamında ilgili çağıranları, bağımlılıkları, testleri ve brief’te belirtilen salt okunur kaynakları inceleyebilir. Kapsam dışı bir sözleşme değişikliği gerekirse bulguyu kanıtıyla şef ajana iletir.

[Belgesiz okuma](../skills/partials/plan-free-reading.md) ayrı yürür. Okuyucuya refactor görevinin amacı, kısıtları, kaynakları veya kabul koşulları verilmez; yalnızca testler ve ulaştıkları kod verilir.

## Dört yolculuk ve tek refactor

1. Planlayıcı `D1-ayse` işindeki `Y1–Y4` yolculuklarını `R1` noktasına bağlar. İş sırasına `R1` için `Y4` sonrasını yazar.
2. Geliştirici her Red adımında beklenen hatayı gösterir. Green içinde etkilenen testleri ve projenin değişiklik denetimini birlikte geçirir. Ajan seçimi ve bağlam sınırı izin verdiği sürece aynı ajan devam eder.
3. `Y4` bitince sorumlu kişi dört yolculuğun tamamına [üretim kodu](../skills/partials/refactor-checklist.md) ve [test](../skills/partials/test-refactor-checklist.md) kontrollerini uygular. İki kontrol de aynı `R1` adımındadır. Birden fazla dal varsa önce ortak tabandan gelen değişiklikler birleştirilir.
4. Sorumlu kişi planlanan bağımsız okumayı ve kapanış kontrollerini izler. [Doğrulama kurallarına](../skills/partials/verification.md) göre aynı kod, kapsam ve ayarlar için geçerli bir sonuç yeniden kullanılabilir.

[Örnek karar dosyasında](decision-example.md) seçilen denetim komutları o projeye aittir. Başka bir proje araçlarını sohbette, `AGENTS.md` içinde veya kendi `decision.md` dosyasında belirtebilir. Final ve mutasyon testleri için açık bir takvim kararı yoksa mevcut proje yükümlülükleri korunur.
