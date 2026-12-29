# Skill incelemesi ve görev sınırları

[İlk incelemede](developer-skill-analysis.md) geliştiriciye verilen görev ile ortak şablonlardan gelen talimatların yer yer çakıştığını gördük. Aşağıdaki tablolar 62 skill’in çıktısını ve nerede duracağını gösteriyor.

## Java ve Rust

Her satır iki dil için de geçerli. Örneğin `developer` satırı hem `java-developer` hem `rust-developer` için geçerli.

| Rol | Beklenen çıktı | Görev sınırı |
|---|---|---|
| [thinking-before-coding](../skill-sources/partials/development/research.md) | Kanıtlar, tasarım önerisi ve açık sorular | Doğrudan çağrıldığında tasarımda durur. Planlama sırasında eldeki güncel bulguları kullanır. |
| [planner](../skill-sources/partials/development/planner.md) | Dosyada veya sohbette serbest biçimli mühendislik planı, iş sırası ve refactor noktaları | Plan incelemesinden sonra kullanıcı onayı bekler. Onaylanan planı şablon biçimlendirmesi için `/plan-formatter` skill’ine devreder; geliştirmeyi başlatmaz. |
| [plan-review](../skill-sources/cores/plan-review.md) | Plandaki konumu, dayanağı ve etkisi belli bulgular | Dosyaları değiştirmez. Kabul edilen düzeltmeleri planlayıcıya bırakır. |
| [developer-red](../skill-sources/partials/development/developer-red.md) | Yanlış çözümü ayırt eden Red testi (veya onaylı sınır testi), beklenen hata kanıtı ve test commit’i/yaması | Üretim kodunu değiştirmez. Green, refactor veya plan güncellemesi yapmadan kanıtı iletip durur. |
| [developer-green](../skill-sources/partials/development/developer-green.md) | Onaylı tasarımın en küçük uygulaması, birleşik Red+Green test ve denetim sonuçları, Green commit’i | Refactor, bağımsız okuma, kapanış veya plan güncellemesi yapmadan bekleyen refactor noktasını bildirip durur. |
| [developer](../skill-sources/partials/development/developer-sequential.md) | Sıralı Red+Green yolculuklarda testler, korunan güvence, commit’ler ve planlanan refactor çıktıları | Planla çelişen kanıtı şef ajana bildirir. Yalnızca etkilenen adımı bekletir. |
| [refactoring](../skill-sources/partials/development/refactoring.md) | Davranışı izleyerek sınadığı varsayımlar, güvenli iyileştirmeler ve açık riskler | Yalnızca izin verilen dosya veya sembolleri değiştirir. Davranış değişikliklerini ve eksik testleri ayrı bildirir. |
| [orchestrator](../skill-sources/cores/orchestrator.md) | Doğrulanmış birleşik değişiklik ve işlerin güncel durumu | Bulguları kanıtlarıyla değerlendirir. Yeni davranışı Red’e, mevcut davranışın eksik kanıtını sınır testine yönlendirir. |
| [next-step](../skill-sources/cores/next-step.md) | Mevcut kanıt ve sıradaki adım | Öneriyi sunduktan sonra durur. Ajan açmaz ve komut çalıştırarak işe başlamaz. |

Dilden bağımsız [mimari kısıt çekirdeği](../skill-sources/partials/clean-code/architectural-constraints.md) “ekip kuralları hafızada değil kod tabanında yaşar” ilkesini (derleme zamanı yapı ve kapsamlılık G27 — sessiz catch-all fallback olmayan kapalı türler + kapsamlı dallanma, otomatik mimari sınır ve birlikte değişiklik/parite testleri Ch. 8, deterministik statik kapılar, tasarım ve planlamada erken kısıt ekleme ve açık boşluk kaydı) taşır; `clean-code-principles` (ve tüm türevleri), `thinking-before-coding` (ve türevleri `java-thinking-before-coding`, `java-planner`, `rust-thinking-before-coding`, `rust-planner`), `agents-md` (ve `agents-md-dev-launcher`) ile `constraints-clean` tarafından tüketilir. Dil aileleri ISP ayrımıyla üretim/statik kısıtları ve test tarafı sınır/parite testlerini kenarda ayırır: Java’da [java-architectural-constraints.md](../skill-sources/partials/java/java-architectural-constraints.md) (Java 21+ `sealed` + `default`-suz pattern-matching `switch`, Java 17–20 notu, `package-private` görünürlük ve `law-of-demeter`, Checkstyle, Error Prone statik kapıları) yalnızca `java-developer-green`, `java-developer` ve `java-refactoring` skill’lerine (Red-only hariç), [java-boundary-tests.md](../skill-sources/partials/java/java-boundary-tests.md) (Java 11+ / JUnit 5 ArchUnit sınır testleri ve birlikte değişiklik/parite testleri) yalnızca `java-developer-red`, `java-developer` ve `java-refactoring` skill’lerine; Rust’ta [rust-architectural-constraints.md](../skill-sources/partials/rust/rust-architectural-constraints.md) (`enum` + wildcard-suz `match`, private/`pub(crate)` görünürlük, `cargo tree` ve `law-of-demeter` statik kapıları) yalnızca `rust-developer-green`, `rust-developer` ve `rust-refactoring` skill’lerine (Red-only hariç), [rust-boundary-tests.md](../skill-sources/partials/rust/rust-boundary-tests.md) (`tests/architecture_boundaries.rs`, `tests/domain_language.rs` entegrasyon sınır testleri, birlikte değişiklik/parite testleri ve `cargo tree`) yalnızca `rust-developer-red`, `rust-developer` ve `rust-refactoring` skill’lerine eklenir.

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
| [agents-md](../skills/agents-md/SKILL.md) | Doğrulanmış depo kanıtlarıyla kök ve alt modül `AGENTS.md` rehberlerini oluşturur, günceller ([3 gruplu kısa görüşme](../agents-md/partials/agents-md-interview.md) ve [dilden bağımsız çalıştırılabilir mimari kısıtlar](../skill-sources/partials/clean-code/architectural-constraints.md) ile) veya salt okunur denetler. İncelemede otomatik kapısı olmayan mimari kurallar dahil bulguları bildirip dosyaları değiştirmez. |
| [agents-md-dev-launcher](../skills/agents-md-dev-launcher/SKILL.md) | `agents-md` kurallarını [`dev-launcher` araç ekosistemi](../dev-launcher/partials/dev-launcher-tools.md), `PATH`/`kb` banka doğrulaması ve Grup 2 varsayılan profiliyle genişleterek kök ve alt modül `AGENTS.md` dosyalarını oluşturur, günceller veya salt okunur denetler. İncelemede durum-vs-`PATH` uyumsuzluklarını, tahminî `kb` takma adlarını ve eksik kısıt kapılarını bildirip dosyaları değiştirmez. |
| [decision](../skills/decision/SKILL.md) | Onaylanmış kararları kaydeder veya günceller. Doğrulama istendiğinde dosyayı değiştirmeden eksikleri bildirir. |
| [plan-formatter](../skills/plan-formatter/SKILL.md) | Onaylanmış serbest biçimli mühendislik planını ve atanan geliştirici ile refactor brief’lerini şablonlara dönüştürür. Planın mühendislik kararlarını veya kapsamını yeniden açmaz; geliştirmeyi başlatmaz. |
| [sub-agent-brief](../skills/sub-agent-brief/SKILL.md) | Genel amaçlı alt-ajan görev metnini ortak brief sözleşmesine göre hazırlar. Görevi yürütmez; kapsamı, hedefleri, sınırları ve beklenen çıktıyı netleştirip durur. |
| [sub-agent-brief-development](../skills/sub-agent-brief-development/SKILL.md) | `sub-agent-brief` çekirdeğini geliştirme, test, inceleme ve refactor brief şablonlarıyla genişletir. Kod veya planı yeniden açmadan görev metnini, kısıtları ve isteğe bağlı salt okunur kaynak bağlamını üretir. |
| [skill-crafting](../skills/skill-crafting/SKILL.md) | Skill oluşturur, günceller veya inceler. Adın görevle neden uyuştuğunu ve Decorator katmanının çekirdeğe ne eklediğini açıklar. İncelemede bulguları bildirir ve dosyaları değiştirmez. |
| [codebase-research](../skills/codebase-research/SKILL.md) | Çalışan kod yolunu, bağımlılıkları ve belirsizliği gösterir. Doğrudan soruda bulguyla yetinir. |
| [thinking-before-coding](../skills/thinking-before-coding/SKILL.md) | Kuralın sahibini, bağımlılık yönünü, atomik işlemleri, hata yollarını, [erken mimari kısıtları](../skill-sources/partials/clean-code/architectural-constraints.md) (veya açık boşlukları) ve gerekli kanıtları belirler. Onaylı planı tekrar araştırmaya açmaz. |
| [clean-code-principles](../skills/clean-code-principles/SKILL.md) | [SOLID, tasarım sadeliği, bağımlılık sınırları, mimari kısıtlar ve yaşam döngüsü risklerini](skill-decorator.md#tasarım-kararları-ve-doğrulama) somut bir değişiklik üzerinden değerlendirir. İnceleme sırasında kodu değiştirmez. |
| [clean-code-formatting](../skills/clean-code-formatting/SKILL.md) | Dosyayı okuma sırasına göre düzenler. Davranışı, sözleşmeleri ve gerekli API belgelerini korur. |
| [clean-code-coding](../skills/clean-code-coding/SKILL.md) | Onaylanan davranışı uygular. Veri ile davranışı ayırır, eksik değerleri, hataları ve eşzamanlı erişimi yönetir. |
| [clean-code-tests](../skills/clean-code-tests/SKILL.md) | Tasarımın riskine göre sözleşme, mimari veya davranış testini seçer. [FIRST ilkelerine](../skill-sources/partials/clean-code/first.md) göre test yazar ve doğrular. |
| [clean-code-test-readability](../skills/clean-code-test-readability/SKILL.md) | Testlerden anlaşılan davranışı ve belirsiz noktaları bildirir. Geliştiricinin kendi doğrulamasından bağımsız çalışır. |
| [clean-code-production-refactoring](../skills/clean-code-production-refactoring/SKILL.md) | Testleri sabit tutar. 44 ölçütü uygular. [15 kod kokusunu](../skill-sources/partials/clean-code/code-smells.md) ve [karmaşıklığı](../skill-sources/partials/clean-code/complexity.md) somut etkileriyle değerlendirir. |
| [clean-code-test-refactoring](../skills/clean-code-test-refactoring/SKILL.md) | Üretim kodunu sabit tutar. FIRST’e göre test verilerini, kurulumu ve doğrulamaları düzenler. Önceden yakalanan hataların hâlâ yakalanabildiğini kontrol eder. |
| [clean-code-refactoring](../skills/clean-code-refactoring/SKILL.md) | İki incelemeyi aynı noktada yürütür. Üretim kodunu ve testleri ayrı ayrı değiştirir. Her değişikliği doğrular ve sonuçları birlikte bildirir. |

## İnsan-tetiklemeli kısa yollar

Aşağıdaki altı kısa yol yalnızca kullanıcı tarafından açıkça çağrılır (`disable-model-invocation: true` ve `agents/openai.yaml` içinde `allow_implicit_invocation: false`). Aynı çağrı kısıtı `java-next-step` ve `rust-next-step` için de geçerlidir (toplam 8 skill).

| Skill | Beklenen çıktı | Görev sınırı |
|---|---|---|
| [confirm-understanding](../skills/confirm-understanding/SKILL.md) | Hedef, kapsam ve kapsam dışı bırakılanlar, temel varsayımlar, açık sorular ve yazma/durma sınırının kullanıcının dilinde kısa özeti ile onay sorusu | Dosya düzenlemez, değiştirici komut çalıştırmaz, uygulama/mimari tasarlamaz veya başka skill çağırmaz; onay bekleyip durur. |
| [verify-and-ship](../skills/verify-and-ship/SKILL.md) | Depo belgelerinde tanımlı doğrulama çıktıları, yerel senkron/kurulum sonucu, atomik Conventional Commit(ler), yetkiliyse force-push olmadan push ve `git ls-remote` / `HEAD` doğrulaması | İlk başarısız kapıda durur; testleri gevşetmez, zorunlu kontrolleri atlamaz, Git kimliğini değiştirmez ve zorla push yapmaz. |
| [review-recent-work](../skills/review-recent-work/SKILL.md) | `git status`, `git diff` ve son commit’lerin hızlı özeti, riskler/uç durumlar, eksik testler, belge/katalog/kaygı kayması, doğrulanmamış varsayımlar ve net karar (`ready` / `fix before ship` / `follow-up`) | Salt okunurdur; ağır `--full` birincil kaynak taraması gerektirmez, dosya düzenlemez ve Git durumunu değiştirmez. |
| [swarm-dispatch](../skills/swarm-dispatch/SKILL.md) | Çakışmayan dosya sahipliğiyle paralel görev bölümü, ortak brief sözleşmesine uyan İngilizce brief’ler, istenen veya devralınan model seçimi, salt okunur doğrulayıcı eşleştirmesi ve doğrulanmış birleştirme özeti | İki yazara aynı dosyayı vermez; kullanıcı veya depo politikası açıkça yetkilendirmedikçe uzak depoya push etmeden durur. |
| [audit-concerns](../skills/audit-concerns/SKILL.md) | Ortamdan keşfedilen doğrulanmış kaygı/bilgi bankaları üzerinde 4 noktalı tutarlılık ve güncellik denetimi raporu (`stale`, `missing`, bağımlılıklar, çelişki/tekrar, kırık depo yolları ile tam ID/konumlar) | Kesinlikle salt okunurdur; banka takma adı tahmin etmez, kaygı dosyalarını veya üretilmiş `html/` çıktılarını düzenlemez ve `kb <banka> render` çalıştırmaz. |
| [ask-ss](../skills/ask-ss/SKILL.md) | Depodan veya `.clean-skillcraft-source.json` makbuzlu kurulu `clean-skillcraft` skill’lerinden canlı keşfedilen kısa tablo (genel soruda simetrik `<lang>-*` satırlarıyla; görev sorusunda en uygun 1–3 skill önerisi) | Kesinlikle salt okunurdur; skill listesini gövdeye gömmez, sorulmadıkça kullanım adımı/bayrak dökmez, dosya veya Git durumu değiştirmez ve başka skill çalıştırmaz. |

## Kaynaklı ve odaklı Clean Code denetimleri (`<konu>-clean`)

`clean-code-cited-review` ve ondan türeyen dokuz `<konu>-clean` skill’i **hem kullanıcı hem ajan/orkestratör tarafından** çağrılabilir (`disable-model-invocation: true` ve `agents/openai.yaml` yoktur); doğrulanmış birincil kaynak alıntı zorunluluğunu (`unverified` etiketiyle) ve kesin salt okunur durma sınırını paylaşırlar.

| Skill | Beklenen çıktı | Görev sınırı |
|---|---|---|
| [clean-code-cited-review](../skills/clean-code-cited-review/SKILL.md) | Birincil kaynaklarla (`kb <banka> show <id> --full --json` ve kitap bölüm/sayfa referansları) doğrulanmış, önceliklendirilmiş Clean Code bulguları ve somut öneriler; doğrulanamayan iddialar açıkça işaretlenir | Salt okunurdur; kaynak, sayfa veya alıntı uydurmaz ve dosyaları düzenlemeden durur. |
| [first-clean](../skills/first-clean/SKILL.md) | FIRST test ilkeleri (Ch. 9) açısından doğrulanmış alıntılı, önceliklendirilmiş bulgular ve öneriler (`unverified` ayrımıyla) | Salt okunurdur; `clean-code-tests` / `clean-code-test-refactoring` gibi test yazmaz veya düzenlemez, raporlayıp durur. |
| [constraints-clean](../skills/constraints-clean/SKILL.md) | Yalnızca düz metinde/hafızada yaşayan ekip ve mimari kuralların derleme zamanı yapı (G27), sınır/parite testleri (Ch. 8), statik kapılar veya açık boşluk olarak değerlendirildiği alıntılı rapor | Salt okunurdur; kod, test, kısıt kapısı veya belge düzenlemeden bulguları bildirip durur. |
| [solid-clean](../skills/solid-clean/SKILL.md) | SOLID ilkeleri (SRP, OCP, LSP, ISP, DIP — Ch. 10–12) üzerinden doğrulanmış birincil kaynak alıntılı bulgular ve somut öneriler | Salt okunurdur; dosya düzenlemeden ve geniş/alakasız incelemeye taşmadan durur. |
| [demeter-clean](../skills/demeter-clean/SKILL.md) | Law of Demeter, Tell Don’t Ask, zincir çağrılar ve nesne/veri yapısı ayrımı (Ch. 6) üzerine doğrulanmış alıntılı bulgular ve öneriler | Salt okunurdur; `law-of-demeter` CLI çalıştırmaktan ayrıdır, dosya düzenlemeden raporlayıp durur. |
| [errors-clean](../skills/errors-clean/SKILL.md) | Hata yönetimi, alan/altyapı hata sınırları ve `null`/yokluk güvenliği (Ch. 7) üzerine doğrulanmış alıntılı bulgular ve öneriler | Salt okunurdur; kod veya hata sözleşmelerini değiştirmeden raporlayıp durur. |
| [smells-clean](../skills/smells-clean/SKILL.md) | 15 somut kod kokusu ile döngüsel/bilişsel karmaşıklık risklerinin (Ch. 17) gözlemlenebilir etkileriyle sunulduğu doğrulanmış alıntılı bulgular | Salt okunurdur; `clean-code-production-refactoring` gibi refactor yapmadan raporlayıp durur. |
| [concurrency-clean](../skills/concurrency-clean/SKILL.md) | Eşzamanlı erişim güvenliği, paylaşılan durum atomikliği ve yaşam döngüsü riskleri (Ch. 13) üzerine doğrulanmış alıntılı bulgular ve öneriler | Salt okunurdur; üretim kodunu veya senkronizasyonu değiştirmeden raporlayıp durur. |
| [naming-clean](../skills/naming-clean/SKILL.md) | Anlamlı adlandırma ve küçük odaklı fonksiyonlar (Ch. 2–3) üzerine doğrulanmış birincil kaynak alıntılı bulgular ve öneriler | Salt okunurdur; dosya veya yeniden adlandırma değişikliği yapmadan raporlayıp durur. |
| [decision-clean](../skills/decision-clean/SKILL.md) | Bir kararı destekleyen ve dengeleyen gerekçeleriyle (iki yönlü) ve doğrulanmış birincil kaynak alıntılarıyla açıklayan rapor | Salt okunurdur; `decision` gibi karar dosyası oluşturmaz veya güncellemez, raporlayıp durur. |

## Kısıtlar ve korunma yöntemleri

Kalıcı kural ve gerekçesi yazılım kaygıları bilgi bankasında tutulur. `decision.md` içindeki `Kaynaklar` tablosu bankanın konumunu gösterebilir. İlgili işin planında yalnızca o değişikliğin etkilediği kısıtlar yer alır. Ayrı planı olmayan bir dilimde bu bilgiler doğrudan görev metnine girer.

Örneğin iki ayrı kanaldan ürün kaydı alan bir uygulamada her iki istek de aynı anda stok kodunu boşta görebilir. Aşağıdaki iş planı, bu durumda hangi bileşenin son kararı verdiğini gösteriyor. Banka adı ve kayıt numaraları örnektir.

| Kısıt ve kaynak | Nerede ve nasıl korunacak? | Doğrulama |
|---|---|---|
| Pozitif başlangıç stoğu · `örnek-kaygılar/12` | İstek ve toplu aktarım aynı dönüştürücüyü kullanır. Dönüştürücü yalnızca pozitif stok miktarlarını kabul eder. | Y1 · Her iki girişte de 0 reddedilir, 1 kabul edilir. Reddedilen satır kaydedilmez. |
| Benzersiz stok kodu · `örnek-kaygılar/17` | Veritabanı stok koduna benzersizlik kısıtı uygular. | Y2 · İki kanaldan aynı kodla eş zamanlı kayıt denendiğinde biri başarılı olur, diğeri çakışma bildirir. Tek kayıt kalır. |

İki kanal ayrı worktree’lerde geliştirildiyse orkestratör birleşik sürümde bu senaryoların sonuçlarını doğrular. [Şablon testleri](../tests/planning.rs) `plan-formatter` şablonlarında kısıt tablosunun iş planında kalmasını ve görev metninin ilgili kısıt için yer ayırmasını denetler.

## Refactor ajanına giden bağlam

`sub-agent-brief-development`, `plan-formatter` ile Java ve Rust şef ajanları [aynı görev şablonunu](../sub-agent-templates/partials/agent-prompts.md#refactor-brief) kullanır. Şablon kısa ve önyargısızdır: değişikliğin domain amacını, `base..tip` aralığını, varsa değişmez kabul kısıtlarını, satır içi çok kaynaklı gerekçeleri, isteğe bağlı salt okunur kaynakları (ör. kodlama ilkeleri veya yazılım kaygıları `kb` bankalarını), okuma/yazma kapsamını ve doğrulama komutlarını verir; kod akışını veya tasarım varsayımlarını önden dikte etmez.

Ajan, plan ve karar dosyalarını açmadan kodu ve `diff`’i ilk elden inceler. Yazma yetkisi atanmış dosya veya sembollerle sınırlı olsa bile izin verilen okuma kapsamında ilgili çağıranları, bağımlılıkları, testleri ve brief’te belirtilen salt okunur kaynakları inceleyebilir. Kapsam dışı bir sözleşme değişikliği gerekirse bulguyu kanıtıyla şef ajana iletir.

[Belgesiz okuma](../skill-sources/partials/development/plan-free-reading.md) ayrı yürür. Okuyucuya refactor görevinin amacı, kısıtları, kaynakları veya kabul koşulları verilmez; yalnızca testler ve ulaştıkları kod verilir.

## Dört yolculuk ve tek refactor

1. Planlayıcı `D1-ayse` işindeki `Y1–Y4` yolculuklarını `R1` noktasına bağlar. İş sırasına `R1` için `Y4` sonrasını yazar.
2. Geliştirici her Red adımında beklenen hatayı gösterir. Green içinde etkilenen testleri ve projenin değişiklik denetimini birlikte geçirir. Ajan seçimi ve bağlam sınırı izin verdiği sürece aynı ajan devam eder.
3. `Y4` bitince sorumlu kişi dört yolculuğun tamamına [üretim kodu](../skill-sources/partials/clean-code/refactor-checklist.md) ve [test](../skill-sources/partials/clean-code/test-refactor-checklist.md) kontrollerini uygular. İki kontrol de aynı `R1` adımındadır. Birden fazla dal varsa önce ortak tabandan gelen değişiklikler birleştirilir.
4. Sorumlu kişi planlanan bağımsız okumayı ve kapanış kontrollerini izler. [Doğrulama kurallarına](../skill-sources/partials/development/verification.md) göre aynı kod, kapsam ve ayarlar için geçerli bir sonuç yeniden kullanılabilir.

[Örnek karar dosyasında](decision-example.md) seçilen denetim komutları o projeye aittir. Başka bir proje araçlarını sohbette, `AGENTS.md` içinde veya kendi `decision.md` dosyasında belirtebilir. Final ve mutasyon testleri için açık bir takvim kararı yoksa mevcut proje yükümlülükleri korunur.
