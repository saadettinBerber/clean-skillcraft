# Decorator tabanlı skill yapısı

**Ortak kuralları tek yerde tut, üzerine davranış ekle, kullanılabilir skill üret.** clean-skillcraft’ta benimsediğimiz Decorator yaklaşımı bu fikre dayanır. Her katman öncekinin kurallarını taşır ve kendi sorumluluğunu ekler.

Rust üreticisi, `codebase-research` içeriğini düşünme şablonuyla birleştirerek `thinking-before-coding` skill’ini üretiyor. Geliştirme ailesinde `clean-code-principles`, önce formatlama kurallarıyla birleşerek `clean-code-formatting` skill’ini oluşturuyor. Test yazımı, okunabilirlik denetimi, kodlama ve iki ayrı refactor skill’i bu temeli paylaşıyor.

## Güncel katman tasarımı

`development-setup`, işe başlamadan önce projenin nasıl geliştirileceğini belirlemeye yardım eder. `codebase-research` çekirdeğine araçları doğrulama, kaynakları değerlendirme ve uygulanabilir bir çalışma düzeni önerme adımlarını ekler. `decision` ise onaylanan seçimleri kaydeder. `decision-management` çekirdeğindeki oluşturma, güncelleme ve doğrulama işlemlerine projenin karar biçimini ekler. `plan-formatter` da aynı karar biçimini kullanarak onaylanmış serbest biçimli planları ve brief’leri şablonlara döker; Java ve Rust planlayıcıları ise geliştirme standartlarına göre serbest biçimli plan üretip onay sonrasında `plan-formatter` skill’ine devreder.

**Araştırma, geliştirme ve birleştirme aynı proje kararlarını kullanır.** `thinking-before-coding`, kod tabanını inceler ve bir tasarım önerisi sunar. Java ve Rust planlayıcıları serbest biçimli bir mühendislik planı üretir; onaylanan plan `plan-formatter` ile projenin karar dosyasında (varsayılan `docs/decision.md`) veya sohbette şablon biçimine dönüştürülür.

- **Kaynakları** kullanıcı sohbette, `AGENTS.md` içinde veya varsa projenin karar dosyasında (varsayılan `docs/decision.md`) belirtir. Ajan, seçilen Markdown belgesine, bağlantıya veya `kb` bankasına başvurur. Ek kaynak yoksa Clean Code ilkelerini, proje kodunu ve testleri esas alır.
- **Belge düzenini** [ortak yazım kuralları](../skill-sources/partials/development/document-style.md) belirler. Karar, araştırma ve iş planı dosyaları Markdown başlığıyla, ajan talimatları ilgili skill komutuyla başlar. Karar özeti kaynakları, standartları, işleri ve çalışma sırasını dar tablolarda gösterir. Birleştirme kuralları kısa maddelerle yazılır. Refactor adımları çalışma sırasında yer alır.
- **Çalışma düzenini** `skill-sources/partials/development/workflow.md` tanımlar. Ajan, Green içinde testleri ve değişiklik denetimini hatalar giderilene kadar tekrarlar. Plan her yolculuğu zorunlu bir refactor noktasına bağlar.
- **Orkestratör** işlerin bağımlılıklarını, worktree’lerini ve birleştirme sırasını izler. Seçilen standart izin verdiğinde çatışmaları iki işin kabul koşulları ve yazılım kaygılarına göre çözer. Birleşik sonucu test eder.
- **Aile tablosu** rollerin dildeki karşılıklarını verir. Proje, denetim komutlarını ve kapsamlarını sohbette, `AGENTS.md` veya karar dosyasında (varsayılan `docs/decision.md`) belirler. [Doğrulama kuralları](../skill-sources/partials/development/verification.md) her kontrolün hangi değişiklikleri kapsadığını ve hangi sonuçların kullanılabileceğini açıklar.

[Örnek karar dosyasında](decision-example.md) iki kullanıcı da ilk işine 1 numarasını verir. Git kullanıcı adı işleri ayırır. Örneğin `D1-saadettinBerber` ve `D1-ayse` ayrı plan dosyaları kullanır. İki dal aynı kayıt tablosuna farklı sıralama seçenekleri ekler. Orkestratör seçenekleri birleştirir ve iki dalı kapsayan refactor noktasını doğrular.

## Tasarım kararları ve doğrulama

`clean-code-principles` bütün Clean Code görevlerinde geçerli ilkeleri taşır. [Çekirdek](../skill-sources/cores/clean-code-principles.md) kodun niyetini görünür kılmayı ve kısıtları yazılımla korumayı ister. [Şablon](../skill-sources/templates/clean-code-principles.template.md) beş ayrı katman ekler.

- [SOLID](../skill-sources/partials/clean-code/solid.md) her ilke için bir karar sorusu verir. Örneğin bir depolama bileşeninin yerine başka biri geçtiğinde çağıran aynı hata sözleşmesine güvenebilir mi?
- [Tasarım ilkeleri](../skill-sources/partials/clean-code/design-principles.md) tekrarlanan kararları, gereksiz soyutlamaları ve birbiriyle ilişkili sorumlulukları değerlendirmeye yardımcı olur.
- [Bağımlılık sınırları](../skill-sources/partials/clean-code/dependency-boundaries.md) modüllerin birbirine hangi yönde bağlandığını ve dış kütüphanenin ayrıntılarının nerede kaldığını sorgular.
- [Mimari kısıtlar](../skill-sources/partials/clean-code/architectural-constraints.md) dilden bağımsız çekirdek olarak “ekip kuralları hafızada değil kod tabanında yaşar” yaklaşımını taşır: derleme zamanı yapı ve kapsamlılık (G27 — sessiz catch-all fallback olmayan kapalı türler + kapsamlı dallanma), otomatik mimari sınır ve birlikte değişiklik/parite testleri (Ch. 8), deterministik statik kapılar, kısıtların tasarım ve planlama aşamasında erken eklenmesi ve henüz otomatik kapısı olmayan kuralların açık bir boşluk (gap) olarak kaydedilmesi. Dil aileleri ISP ayrımıyla üretim/statik kısıtları ve test tarafı sınır/parite testlerini kenarda ayrı ekler: Java ailesinde [java-architectural-constraints.md](../skill-sources/partials/java/java-architectural-constraints.md) ve [java-boundary-tests.md](../skill-sources/partials/java/java-boundary-tests.md) (`skill-sources/partials/java/`); Rust ailesinde [rust-architectural-constraints.md](../skill-sources/partials/rust/rust-architectural-constraints.md) ve [rust-boundary-tests.md](../skill-sources/partials/rust/rust-boundary-tests.md) (`skill-sources/partials/rust/`).
- [Yaşam döngüsü riskleri](../skill-sources/partials/clean-code/lifecycle.md) kısmi hata, eşzamanlı erişim, veri bütünlüğü, kaynak büyümesi ve sahiplik/bırakma risklerini izler.

Örneğin bir kaydın bulunamaması ile depolama hizmetinin yanıt vermemesi farklı sonuçlar gerektiriyorsa her katman ayrı bir karar verir.

| Aşama | Karar veya kanıt |
|---|---|
| Tasarım | `thinking-before-coding` iki sonucun hangi sınırda ayrılacağını ve çağıranın ne göreceğini belirler. |
| Kodlama | `clean-code-coding` [adlandırma ve fonksiyon kurallarını](../skill-sources/partials/clean-code/names-and-functions.md) uygular, [veri sınırını](../skill-sources/partials/clean-code/objects-and-data.md) belirler, [geçerli yokluğu](../skill-sources/partials/clean-code/null-safety.md) ve [hataları](../skill-sources/partials/clean-code/error-handling.md) ayrı ifade eder. Paylaşılan durumda [eşzamanlı erişimi](../skill-sources/partials/clean-code/concurrency.md) ele alır. |
| Test | [Tasarımın doğrulanması](../skill-sources/partials/clean-code/design-tests.md) aynı senaryoları gerçek bileşenle ve onun yerine kullanılan test bileşeniyle sınar. [Eşzamanlılık](../skill-sources/partials/clean-code/concurrency.md) kuralları test yazımı, test refactor, birleşik refactor, dil refactor rolleri ve `concurrency-clean` ile ortaktır. |
| Refactor | [Kod kokuları](../skill-sources/partials/clean-code/code-smells.md) olası sorunları ve etkilerini gösterir. [Karmaşıklık incelemesi](../skill-sources/partials/clean-code/complexity.md) bağımsız akış yollarını ve kodu izlemenin güçlüğünü ayrı değerlendirir. İki sonucun ayrımı korunur. |

## Test yazımı ve refactor

`clean-code-formatting` ortak temeldir. Üretim kodu ve testler için ayrı refactor skill’leri vardır. İkisi de tek başına çalışabilir.

```text
clean-code-principles
└── clean-code-formatting
    ├── clean-code-test-readability
    ├── clean-code-tests
    ├── clean-code-coding
    ├── clean-code-production-refactoring ──┐
    └── clean-code-test-refactoring ────────┴─→ clean-code-refactoring
```

| Katman | Eklediği sorumluluk |
|---|---|
| `clean-code-principles` | Kodun amacını, davranışını ve sınırlarını yorum satırlarına ihtiyaç duymadan anlaşılır kılma. |
| `clean-code-formatting` | Kodu gazete makalesi gibi düzenleme: başlık gibi dosya adı, başta ana fikir, aşağıda onu açıklayan ayrıntılar. |
| `clean-code-test-readability` | Davranışın testlerin konumu, adları, içeriği ve mevcut sonuçları üzerinden anlaşılabilirliğini denetleme. |
| `clean-code-tests` | FIRST ilkelerine göre davranış testi yazma, uygun test sınırını seçme ve sonucu doğrulama. |
| `clean-code-coding` | İstenen davranışı açık isimler, odaklı fonksiyonlar, anlaşılır argümanlar ve görünür etkilerle, yorum yazmadan geliştirme. |
| `clean-code-production-refactoring` | Testler sabitken değişkenleri, fonksiyonları, türleri, iş kurallarını ve logları gözden geçirme. |
| `clean-code-test-refactoring` | Üretim kodu sabitken testleri sadeleştirme ve aynı hataları yakalamaya devam ettiklerini doğrulama. |
| `clean-code-refactoring` | İki kapsamı aynı planlı noktada ele alma, değişiklikleri ayrı ayrı doğrulama ve birlikte raporlama. |

**FIRST tek kaynaktan gelir.** Test yazımı, test refactor şablonları ve kaynaklı okuma denetimi `first-clean` [aynı bölümü](../skill-sources/partials/clean-code/first.md) kullanır. Örneğin otomatik kayıt sınırı 2.000 ms ise test yazarken hem 1.999 ms’de kayıt yapılmadığını hem de 2.000 ms’de kayıt yapıldığını doğrularız. Testi sadeleştirirken bu iki beklentiyi de koruruz. Yalnızca kaydın sonunda gerçekleştiğini sınayan bir test erken kayıt hatasını kaçırır.

**Ortak refactor akışını** [refactor-common.md](../skill-sources/partials/clean-code/refactor-common.md) tanımlar. İki şablon, bu akışa kendi kontrol listesini ekler. `clean-code-refactoring` bunları birleştirir. Java ve Rust ailelerinde geliştirici ve refactor skill’leri iki listeyi de içerir. Aynı noktada iki listeyi değerlendirmek için yeni bir ajan gerekmez. [law-of-demeter.md](../skill-sources/partials/clean-code/law-of-demeter.md) ise `agents-md` (ve ondan türeyen `agents-md-dev-launcher`), Green geliştiricileri, sıralı geliştiriciler, refactor skill’leri ve `demeter-clean` içinde ortaktır; yalnızca Red yazan skill’lerde yer almaz. [architectural-constraints.md](../skill-sources/partials/clean-code/architectural-constraints.md) dilden bağımsız çekirdek olarak `clean-code-principles` (ve tüm türevleri), `thinking-before-coding` (ve türevleri `java-thinking-before-coding`, `java-planner`, `rust-thinking-before-coding`, `rust-planner`), `agents-md` (ve ondan türeyen `agents-md-dev-launcher`) ile `constraints-clean` tarafından paylaşılır. Dil aileleri ISP ayrımıyla üretim/statik kısıtları ve test tarafı sınır/parite testlerini kenarda ayırır: Java’da [java-architectural-constraints.md](../skill-sources/partials/java/java-architectural-constraints.md) (Java 21+ `sealed` + `default`-suz pattern-matching `switch`, Java 17–20 notu, `package-private` görünürlük, `law-of-demeter`/Checkstyle/Error Prone) `java-developer-green`, `java-developer` ve `java-refactoring` skill’lerinde (Red-only hariç), [java-boundary-tests.md](../skill-sources/partials/java/java-boundary-tests.md) (Java 11+ / JUnit 5 ArchUnit sınır ve birlikte değişiklik/parite testleri) `java-developer-red`, `java-developer` ve `java-refactoring` skill’lerinde; Rust’ta [rust-architectural-constraints.md](../skill-sources/partials/rust/rust-architectural-constraints.md) (`enum` + wildcard-suz `match`, private/`pub(crate)` görünürlük, `cargo tree`, `law-of-demeter`) `rust-developer-green`, `rust-developer` ve `rust-refactoring` skill’lerinde (Red-only hariç), [rust-boundary-tests.md](../skill-sources/partials/rust/rust-boundary-tests.md) (`tests/architecture_boundaries.rs`, `tests/domain_language.rs` entegrasyon sınır ve birlikte değişiklik/parite testleri, `cargo tree`) `rust-developer-red`, `rust-developer` ve `rust-refactoring` skill’lerinde yer alır. [agents-md-interview.md](../agents-md/partials/agents-md-interview.md) ise yalnızca `agents-md` ve ondan türeyen `agents-md-dev-launcher` içinde yer alır.

**Bağımsız okuma** ayrı kalır. `clean-code-test-readability` dosyaları değiştirmeden, testlerden anlaşılabilen davranışı ve belirsiz noktaları bildirir. Planlı işlerde bağımsız okuma, seçilen zamanda ve kapsamı karşılayan refactor sonrasında yapılır.

## Katmanlar nasıl birleşir?

Her katman içerideki kuralları korur ve kendi sorumluluğunu ekler. Senior Developer, bu örnekte geliştirme yaklaşımının genel adıdır.

```text
Paseo orkestrasyonu
└── Senior Developer
    └── Core skill
```

| Katman | Eklediği sorumluluk |
|---|---|
| **Core** | Anlaşılır isimler, odaklı sorumluluklar, sade ve okunabilir kod. |
| **Senior Developer** | İsteği anlama, varsayımları netleştirme, planlama, geliştirme, inceleme ve doğrulama. |
| **Paseo orkestrasyonu** | İşi ajanlara dağıtma, bağımlılıkları ve ilerlemeyi takip etme, sonuçları birleştirme. |

## Aynı görev, eklenen davranışlar

Örnek görev olarak **“Arama sonuçlarında sayfalama ekle”** isteğini ele alalım. Aşağıdaki örnekler her katmanın katkısını gösterir.

| Kullanılan katmanlar | Örnek davranış |
|---|---|
| **Core** | Sayfalama hesabını anlaşılır isimlerle ve tek sorumluluğu olan bir fonksiyonla yaz. |
| **Core + Senior Developer** | Core kurallarını uygula. Önce mevcut aramayı incele, boş sonuç ve son sayfa davranışını belirle, değişikliği geliştirip doğrula. |
| **Core + Senior Developer + Paseo** | Önceki kuralları uygula. API ve arayüz işlerinin bağımlılıklarını belirle, uygun parçaları ajanlara dağıt, sonuçları birleştirip birlikte doğrula. |

Katmanların örnek bileşimi şöyle okunur.

```text
Core
SeniorDeveloper(Core)
Paseo(SeniorDeveloper(Core))
```

Bu gösterim, katmanların birbirini nasıl kapsadığını anlatır. Ayrıntılı katman adları yukarıdaki güncel tasarım tablosundadır.

## Markdown skill’leri

[Notion Styles deposundaki on görevi](https://github.com/saadettinBerber/notion-styles-page/tree/f9f2958/skill) standart Markdown’a uyarladık. `simple` anlaşılır ve kısa anlatımı tanımlar. `readable` aynı ilkeleri koruyup talimatları koşullarına ve sırasına göre gruplar. Örneğin “Hata geçiciyse en fazla iki kez dene” kuralı kısalırken hem koşul hem de sayı korunur.

| Kaynaktaki ad | Bu paketteki ad | Görev |
|---|---|---|
| `readable-instructions` | `readable` | Talimatları düzenler. |
| `notion-page` | `markdown-page` | Mevcut içeriği Markdown’a dönüştürür. |
| `generate-notion-styles` | `generate-markdown` | Yeni bir Markdown belgesi yazar. |
| `generate-notion-styles-with-verificate` | `generate-markdown-with-review` | Yeni belgeyi yazar ve düzenini doğrular. |

Diğer altı skill adını korur. [Düzen denetimi](../skill-sources/partials/writing/markdown-review.md) dosyayı doğrudan inceler. Önizleme varsa dar ekranı, açık ve koyu temaları da kontrol eder. [Kaynak incelemesi](../skill-sources/partials/writing/notes-review.md) ayrı bir sorumluluktur. `verified-notes-reviewer` bulgularını iletince durur. `verified-notes` bulguları doğrular ve metni düzeltir.

## clean-skillcraft’ta üretim ve bakım

[`skill-crafting`](../skills/skill-crafting/SKILL.md) bu depoda skill yazma, düzenleme ve inceleme işini üstlenir. Adı bu görevi anlatır. Yeni bir skill tasarlarken önce kullanıcının hangi istekle onu seçeceğini ve görevin nerede biteceğini belirler. Örneğin `clean-code-test-readability` testlerin okunabilirliğini değerlendirir. `clean-code-test-refactoring` testleri düzenleyebilir. İsim ve açıklama, kullanıcıya bu farkı göstermelidir.

**`skill-crafting` de bir Decorator’dır.** [Tasarım çekirdeği](../skill-sources/cores/skill-design.md) isimlendirmeyi, SOLID ilkelerini ve kural sahipliğini tanımlar. [Şablon](../skill-sources/templates/skill-crafting.template.md) depodaki kaynakları seçme ve birleştirme adımlarını ekler. [Doğrulama adımları](../skill-sources/partials/crafting/skill-verification.md) ayrı tutulur. Böylece bir komut değiştiğinde tasarım ilkelerini düzenlemek gerekmez.

[Mimari testleri](../src/generate/architecture.rs) üretilen skill adının şablon ve dizinle eşleşmesini, her çıktının tek sahibi olmasını, kaynak sırasını ve katman tekrarlarını denetler. Adın görevi ne kadar iyi anlattığını değerlendirirken biri bu skill’e, diğeri komşu bir skill’e uygun iki örnek istek kullan.

Üretici tüm katmanları tek başına kullanılabilen bir `SKILL.md` dosyasında birleştirir.

```text
Core + seçilen katmanlar → Rust üreticisi → SKILL.md
```

1. **Kuralı kaynağında düzenle.** Örneğin isimlendirme kuralını Core içinde güncelle.
2. **İlgili çıktıları yeniden üret.** Core kullanan skill’ler yeni kuralı alsın.
3. **Güncelliği denetle.** Üretilmiş dosyaların kaynaklarla eşleştiğini kontrol et.

Depodaki 62 skill’den `codebase-research` ve `simple` doğrudan kaynak olarak tutulur. Üretici kalan 60 skill’i oluşturur. Çıktılar `skills/<skill-adı>/SKILL.md` dosyalarına yazılır. Üretici önce `clean-code-principles`, sonra `clean-code-formatting` ve ondan türeyen skill’leri; ayrıca `clean-code-cited-review` üretildikten sonra ondan türeyen dokuz `<konu>-clean` denetim skill’ini oluşturur. Okunabilirlik ve test geliştirme skill’leri birbirine bağımlı değildir.

| Kaynak | Şablon | Türetilmiş skill |
|---|---|---|
| `simple` | `readable.template.md` | `readable` |
| `readable` | `basic-make-notes.template.md` | `basic-make-notes` |
| `simple` | `turkish-writing.template.md` | `turkish-writing` |
| `simple` | `markdown-page.template.md` | `markdown-page` |
| `markdown-page` + Türkçe yazım katmanı | `generate-markdown.template.md` | `generate-markdown` |
| `generate-markdown` + `markdown-review.md` | `generate-markdown-with-review.template.md` | `generate-markdown-with-review` |
| `simple` + `markdown-review.md` | `visual-verification.template.md` | `visual-verification` |
| `generate-markdown-with-review` + `notes-review.md` | `verified-notes.template.md` | `verified-notes` |
| `simple` + `notes-review.md` | `verified-notes-reviewer.template.md` | `verified-notes-reviewer` |
| `skill-sources/cores/skill-design.md` + `skill-sources/partials/crafting/skill-verification.md` | `skill-sources/templates/skill-crafting.template.md` | `skill-crafting` |
| `skill-sources/cores/decision-management.md` | `skill-sources/templates/decision.template.md` | `decision` |
| `skill-sources/cores/plan-formatting.md` + `document-style.md`, `decision-format.md`, `plan-templates.md`, `sub-agent-templates/partials/brief-contract.md`, `sub-agent-templates/partials/development-brief.md`, `sub-agent-templates/partials/agent-prompts.md` | `skill-sources/templates/plan-formatter.template.md` | `plan-formatter` |
| `skill-sources/cores/sub-agent-brief.md` + `sub-agent-templates/partials/brief-contract.md` | `sub-agent-templates/templates/sub-agent-brief.template.md` | `sub-agent-brief` |
| `skill-sources/cores/sub-agent-brief.md` + `sub-agent-templates/partials/brief-contract.md`, `sub-agent-templates/partials/development-brief.md`, `sub-agent-templates/partials/agent-prompts.md` | `sub-agent-templates/templates/sub-agent-brief-development.template.md` | `sub-agent-brief-development` |
| `skills/codebase-research/SKILL.md` | `skill-sources/templates/development-setup.template.md` | `development-setup` |
| `skills/codebase-research/SKILL.md` + `architectural-constraints.md` | `skill-sources/templates/thinking-before-coding.template.md` | `thinking-before-coding` |
| `skills/codebase-research/SKILL.md` + `agents-md-standard.md`, `agents-md-interview.md`, `local-cli-contract.md`, `law-of-demeter.md`, `architectural-constraints.md`, `document-style.md`, `sources.md` | `agents-md/templates/agents-md.template.md` | `agents-md` |
| `skills/agents-md/SKILL.md` + `dev-launcher/partials/dev-launcher-tools.md` | `dev-launcher/templates/agents-md-dev-launcher.template.md` | `agents-md-dev-launcher` |
| `skill-sources/cores/clean-code-principles.md` + `solid`, `design-principles`, `dependency-boundaries`, `architectural-constraints`, `lifecycle` | `skill-sources/templates/clean-code-principles.template.md` | `clean-code-principles` |
| `skills/clean-code-principles/SKILL.md` | `skill-sources/templates/clean-code-formatting.template.md` | `clean-code-formatting` |
| `skills/clean-code-formatting/SKILL.md` | `skill-sources/templates/clean-code-test-readability.template.md` | `clean-code-test-readability` |
| `skills/clean-code-formatting/SKILL.md` + `first.md`, `design-tests.md`, `concurrency.md` | `skill-sources/templates/clean-code-tests.template.md` | `clean-code-tests` |
| `skills/clean-code-formatting/SKILL.md` + `names-and-functions.md`, `objects-and-data.md`, `error-handling.md`, `null-safety.md`, `concurrency.md` | `skill-sources/templates/clean-code-coding.template.md` | `clean-code-coding` |
| `skills/clean-code-formatting/SKILL.md` | `skill-sources/templates/clean-code-production-refactoring.template.md` | `clean-code-production-refactoring` |
| `skills/clean-code-formatting/SKILL.md` + `first.md`, `concurrency.md`, `test-refactor-checklist.md` | `skill-sources/templates/clean-code-test-refactoring.template.md` | `clean-code-test-refactoring` |
| `skills/clean-code-formatting/SKILL.md` + üretim kodu ve test refactor ekleri | `skill-sources/templates/clean-code-refactoring.template.md` | `clean-code-refactoring` |
| `skills/thinking-before-coding/SKILL.md` | `skill-sources/templates/java-thinking-before-coding.template.md` | `java-thinking-before-coding` |
| `skills/java-thinking-before-coding/SKILL.md` | `skill-sources/templates/java-planner.template.md` | `java-planner` |
| `skills/clean-code-refactoring/SKILL.md` + `skill-sources/partials/java/java-boundary-tests.md`, `skill-sources/partials/java/java-architectural-constraints.md` | `skill-sources/templates/java-refactoring.template.md` | `java-refactoring` |
| `skills/clean-code-formatting/SKILL.md` + test, kodlama, refactor ekleri + `skill-sources/partials/java/java-boundary-tests.md`, `skill-sources/partials/java/java-architectural-constraints.md` | `skill-sources/templates/java-developer.template.md` | `java-developer` |
| `skills/clean-code-tests/SKILL.md` + `skill-sources/partials/java/java-boundary-tests.md` | `skill-sources/templates/java-developer-red.template.md` | `java-developer-red` |
| `skills/clean-code-coding/SKILL.md` + `skill-sources/partials/java/java-architectural-constraints.md` | `skill-sources/templates/java-developer-green.template.md` | `java-developer-green` |
| `skill-sources/cores/plan-review.md` | `skill-sources/templates/java-plan-review.template.md` | `java-plan-review` |
| `skill-sources/cores/orchestrator.md` + `sub-agent-templates/partials/brief-contract.md` | `skill-sources/templates/java-orchestrator.template.md` | `java-orchestrator` |
| `skill-sources/cores/next-step.md` | `skill-sources/templates/java-next-step.template.md` | `java-next-step` |
| Java satırlarıyla aynı kaynaklar (dil kenarında `skill-sources/partials/rust/rust-architectural-constraints.md` `rust-developer-green`, `rust-developer`, `rust-refactoring` rollerinde; `skill-sources/partials/rust/rust-boundary-tests.md` `rust-developer-red`, `rust-developer`, `rust-refactoring` rollerinde) | `skill-sources/templates/rust-<ad>.template.md` | `rust-thinking-before-coding`, `rust-planner`, `rust-refactoring`, `rust-developer`, `rust-developer-red`, `rust-developer-green`, `rust-plan-review`, `rust-orchestrator`, `rust-next-step` |
| `simple` | `skill-sources/templates/confirm-understanding.template.md` | `confirm-understanding` |
| `skill-sources/cores/verify-and-ship.md` + `verification.md`, `closure.md` | `skill-sources/templates/verify-and-ship.template.md` | `verify-and-ship` |
| `skill-sources/cores/clean-code-principles.md` + `sources.md` | `skill-sources/templates/clean-code-cited-review.template.md` | `clean-code-cited-review` |
| `skills/codebase-research/SKILL.md` + `verification.md` | `skill-sources/templates/review-recent-work.template.md` | `review-recent-work` |
| `skill-sources/cores/swarm-dispatch.md` + `sub-agent-templates/partials/brief-contract.md` | `skill-sources/templates/swarm-dispatch.template.md` | `swarm-dispatch` |
| `skills/codebase-research/SKILL.md` + `sources.md` | `skill-sources/templates/audit-concerns.template.md` | `audit-concerns` |
| `skill-sources/cores/ask-ss.md` | `skill-sources/templates/ask-ss.template.md` | `ask-ss` |
| `skills/clean-code-cited-review/SKILL.md` + `skill-sources/partials/clean-code/first.md` | `skill-sources/templates/first-clean.template.md` | `first-clean` |
| `skills/clean-code-cited-review/SKILL.md` + `skill-sources/partials/clean-code/architectural-constraints.md` | `skill-sources/templates/constraints-clean.template.md` | `constraints-clean` |
| `skills/clean-code-cited-review/SKILL.md` + `skill-sources/partials/clean-code/solid.md` | `skill-sources/templates/solid-clean.template.md` | `solid-clean` |
| `skills/clean-code-cited-review/SKILL.md` + `law-of-demeter.md`, `objects-and-data.md` | `skill-sources/templates/demeter-clean.template.md` | `demeter-clean` |
| `skills/clean-code-cited-review/SKILL.md` + `error-handling.md`, `null-safety.md` | `skill-sources/templates/errors-clean.template.md` | `errors-clean` |
| `skills/clean-code-cited-review/SKILL.md` + `code-smells.md`, `complexity.md` | `skill-sources/templates/smells-clean.template.md` | `smells-clean` |
| `skills/clean-code-cited-review/SKILL.md` + `concurrency.md`, `lifecycle.md` | `skill-sources/templates/concurrency-clean.template.md` | `concurrency-clean` |
| `skills/clean-code-cited-review/SKILL.md` + `skill-sources/partials/clean-code/names-and-functions.md` | `skill-sources/templates/naming-clean.template.md` | `naming-clean` |
| `skills/clean-code-cited-review/SKILL.md` *(ek parça yok; iki yönlü gerekçeli karar açıklaması)* | `skill-sources/templates/decision-clean.template.md` | `decision-clean` |

**İnsan-tetiklemeli çağrı (`disable-model-invocation: true`):** Toplam 8 skill (`java-next-step`, `rust-next-step` ve yukarıdaki altı kısa yol: `confirm-understanding`, `verify-and-ship`, `review-recent-work`, `swarm-dispatch`, `audit-concerns`, `ask-ss`) yalnızca kullanıcı tarafından açıkça çağrılır. Her biri `SKILL.md` ön bilgisinde `disable-model-invocation: true` taşır ve `skills/<skill-adı>/agents/openai.yaml` içinde `allow_implicit_invocation: false` ayarını bulundurur; kurulum CLI’ı bu yapılandırmayı tüm insan-tetiklemeli skill’lerde doğrular. `clean-code-cited-review` ve dokuz `<konu>-clean` odaklı denetim skill’i ise hem kullanıcı hem ajan/orkestratör tarafından çağrılabilir salt okunur denetimlerdir (`disable-model-invocation: true` ve `agents/openai.yaml` taşımazlar). `swarm-dispatch`, dağıtım öncesi duran `sub-agent-brief.md` çekirdeğinden türemek yerine LSP’yi korumak için `brief-contract.md` parçasını paylaşan ayrı bir kardeş çekirdek kullanır.

**Konu-öncelikli adlandırma (`<konu>-clean` / `<topic>-clean`):** Dokuz odaklı Clean Code denetimi, önce denetlenen konuyu öne çıkarıp (`first`, `constraints`, `solid`, `demeter`, `errors`, `smells`, `concurrency`, `naming`, `decision`) sonuna ortak `-clean` ekini alır. Böylece kullanıcı veya orkestratör/inceleyici doğrudan tek mercekli denetimi çağırabilir (`4+` dosya veya çok kaygılı incelemelerde paralel dağıtım); her biri `clean-code-cited-review` tabanından salt okunur davranışı, `sources.md` okuma protokolünü ve doğrulanmış birincil kaynak alıntı zorunluluğunu tekrar etmeden miras alır. `names-and-functions.md` kodlama rolleri ile `naming-clean` arasında; `concurrency.md` kodlama, test yazma, test refactor, birleşik refactor, `<lang>-refactoring` ve `concurrency-clean` arasında tek kaynaktan paylaşılır.

Şablon ve katman gövdeleri `{{include:<yol>}}` ile `skill-sources/partials/<alan>/`, `sub-agent-templates/partials/`, `agents-md/partials/` veya `dev-launcher/partials/` altındaki ortak parçayı yerinde açar. Her ortak kural bloğunu ayrı bir paragrafta kullan. Üretici aynı dosyaya işaret eden blokları çıktı başına bir kez ekler. Satır içi kullanımları korur. Parçalar başka bir `include` veya `{{core}}` içeremez.

```sh
cargo run --locked -- generate
cargo run --locked -- generate --check
```

İkinci komut dosya yazmadan 60 çıktının güncelliğini denetler. Formatlama değiştiğinde ona bağlı tüm skill’ler güncellenir. Bağımsız okuma kuralları yalnızca okunabilirlik skill’ini etkiler. FIRST değiştiğinde test yazımı, test refactor, birleşik refactor, `first-clean` ve iki dilin geliştirici ve refactor skill’leri güncellenir.

## Terimler

- **Decorator:** Var olan davranışı koruyarak üzerine yeni sorumluluk ekleme yaklaşımı. Bu belgede skill talimatlarının katmanlar hâlinde birleştirilmesini anlatır.
- **Core skill:** Bir skill ailesinin ortak kurallarını taşıyan temel kaynak skill.
- **Orkestrasyon:** İşleri ajanlara dağıtma, bağımlılıkları ve ilerlemeyi yönetme, sonuçları birleştirme.
- **Türetilmiş skill:** Kaynak kurallar ve seçilen katmanlar birleştirilerek üretilen skill.
