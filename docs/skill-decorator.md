---
title: Decorator tabanlı skill yapısı
ikon: 🧩
ozet: Ortak kaynaklardan bağımsız skill üretimi; araştırma ve geliştirme için ayrı katmanlar.
---

**Ortak kuralları tek yerde tut, üzerine davranış ekle, kullanılabilir skill üret.** clean-skillcraft’ta benimsediğimiz Decorator yaklaşımı bu fikre dayanır. Her katman öncekinin kurallarını taşır ve kendi sorumluluğunu ekler.

:::callout 📝 blue
Rust üreticisi, `codebase-research` içeriğini düşünme şablonuyla birleştirerek `thinking-before-coding` skill’ini üretiyor. Geliştirme ailesinde `clean-code-principles`, önce formatlama kurallarıyla birleşerek `clean-code-formatting` skill’ini oluşturuyor. Okunabilirlik denetimi, test geliştirme, kodlama ve refactor skill’leri bu temelden bağımsız olarak türüyor.
:::

## Güncel katman tasarımı

Kodlama öncesi düşünme ve geliştirme ayrı skill aileleridir. `thinking-before-coding`, kod tabanı araştırmasına dayanır ve tasarım önerisinde tamamlanır. Dil ailelerinin kuralları dilden bağımsız ortak parçalarda durur; her dil yalnız kendi aile tablosunu, ikinci kitabını ve araç eklerini katar.

- **Ortak parçalar:** `skills/partials/` araştırma, plan, refactor ve geliştirme kurallarını; `skills/cores/` plan incelemesi, orkestrasyon ve sıradaki adım çekirdeklerini tutar. Metin rol adlarıyla yazılır: **planner**, **change check**, **final check**, **second book** gibi.
- **Aile tablosu:** `skills/partials/java-family.md`, rolleri Java karşılıklarına bağlar: `java-planner`, `java-check`, `java-final`, Effective Java TR, JUnit 5. Yeni bir dil kendi aile tablosunu yazar, ortak parçaları aynen kullanır.
- **Java ailesi:** `java-thinking-before-coding` araştırmaya kaygı bankasını, kitapları ve mantık tutarlılığını ekler; `java-planner` `decision.md` ile küçük yolculuk planlarını yazar ve durur. `java-refactoring` değişken, fonksiyon, tür, mantık ve loglama checklist'ini ve Java eklerini katar. `java-developer` planı red → green → refactor yolculuklarıyla uygular ve `java-final` ile bitirir. `java-plan-review` planı onaydan önce birden çok ajana ayrı merceklerle inceletir; `java-orchestrator` işleri ajanlara worktree'lerde geliştirtir, doğrular ve birleştirir; `java-next-step` yalnız kullanıcı çağırınca sıradaki skill'i söyler.
- **Rust ailesi:** `rust-*` skill'leri aynı ortak parçaları `skills/partials/rust-family.md` tablosuyla kullanır. İkinci kitap [Effective Rust](https://effective-rust.com/); lisansı CC BY-NC-ND 4.0 olduğu için maddelere bağlantıyla atıf yapılır, metni çevrilmez. Denetimler `rust-check` (değişen kodda rustfmt ve Clippy) ve `rust-final` (test paketi ve değişen satırlarda cargo-mutants) komutlarıdır.

Geliştirme ailesinde core skill, `clean-code-principles` olur. Hemen üzerindeki `clean-code-formatting`, kodun okunma düzenini belirler. `clean-code-test-readability`, bu temel üzerinde davranışın testlerden okunabilirliğini denetler. `clean-code-tests`, test geliştirme kurallarını aynı temele ekler. Bu iki skill, kodlama ve refactor skill’leriyle birlikte bağımsız kardeş katmanlardır.

```text
clean-code-principles
└── clean-code-formatting
    ├── clean-code-test-readability
    ├── clean-code-tests
    ├── clean-code-coding
    └── clean-code-refactoring
```

| Katman | Eklediği sorumluluk |
|---|---|
| `clean-code-principles` | Kodun amacını, davranışını ve sınırlarını yorum satırlarına ihtiyaç duymadan anlaşılır kılma. |
| `clean-code-formatting` | Kodu gazete makalesi gibi düzenleme: başlık gibi dosya adı, başta ana fikir, aşağıda onu açıklayan ayrıntılar. |
| `clean-code-test-readability` | Davranışın testlerin konumu, adları, içeriği ve mevcut sonuçları üzerinden anlaşılabilirliğini denetleme. |
| `clean-code-tests` | Kendi okunabilir test yazımı kurallarıyla davranışı sınayan bağımsız ve güvenilir testler yazma, düzenleme ve doğrulama. |
| `clean-code-coding` | İstenen davranışı açık isimler, odaklı fonksiyonlar, anlaşılır argümanlar ve görünür etkilerle, yorum yazmadan geliştirme. |
| `clean-code-refactoring` | Üretim ve test kodundaki iyileştirmeleri değerlendirme; davranışı koruyup testler geçerken sadeleştirme. |

Formatlama katmanından türeyen bütün üst skill’ler bu kuralların tamamını içerir. Bakımı yapılan kaynak tektir; bağımsız kullanılabilmeleri için üretilen dosyalarda aynı kurallar bulunur.

`clean-code-test-readability`, dosyaları değiştirmeden inceleme yapar; anlaşılmayan veya yanıltıcı noktaları konum, neden ve düzeltme önerisiyle bildirir. Testlerin başlangıç dokümanına ihtiyaç duymadan davranışı anlatmasını denetler; ancak başlangıç girdisi incelenmeden bütün gereksinimlerin kapsandığı söylenemez. Güncel test sonucu yoksa davranışın doğrulandığı ileri sürülmez.

Okunabilirlik denetimi, `clean-code-tests` skill’ine gömülmez. `clean-code-tests`, mevcut okunabilir test yazımı kurallarını korur. Denetimin ne zaman çağrılacağı ayrı bir mekanizmanın sorumluluğudur; burada bu mekanizma uygulanmaz.

Refactor, standartta seçilen noktada uygulanır. Codex ve Claude gibi araçlara özgü çıktı uyarlamaları gerektiğinde eklenir.

## Katmanlar nasıl birleşir?

Aşağıdaki şema ve örnek, geliştirme tasarımını üç genel sorumlulukta özetler: ortak ilkeler, geliştirme yaklaşımı ve ajan koordinasyonu. Senior Developer, buradaki geliştirme yaklaşımının genel adıdır.

<figure>
<svg viewBox="0 0 680 332" role="img" aria-label="Core skill merkezde yer alır. Senior Developer onu, Paseo orkestrasyonu da her iki katmanı kapsar.">
<rect x="16" y="16" width="648" height="300" rx="12" class="diagram-box"/>
<text x="36" y="46" font-size="18" font-weight="600" class="diagram-text">Paseo orkestrasyonu</text>
<text x="36" y="71" font-size="14" class="diagram-muted">İşleri dağıt · ajanları takip et · sonuçları birleştir</text>
<rect x="40" y="104" width="600" height="190" rx="12" class="diagram-node"/>
<text x="60" y="134" font-size="18" font-weight="600" class="diagram-text">Senior Developer</text>
<text x="60" y="159" font-size="14" class="diagram-muted">Anla · planla · geliştir · incele · doğrula</text>
<rect x="64" y="192" width="552" height="80" rx="12" class="diagram-box"/>
<text x="84" y="222" font-size="18" font-weight="600" class="diagram-text">Core skill</text>
<text x="84" y="247" font-size="14" class="diagram-muted">Clean code prensipleri</text>
</svg>
<figcaption>Dıştaki her katman, içerideki kuralları taşır ve kendi davranışını ekler.</figcaption>
</figure>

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

## Notion reposundaki örnek

`notion-styles-page` reposunda üç kaynak skill ortak içerik sağlar. **notion-page** dönüşümü, **simple** sade anlatımı, **turkish-writing** Türkçe yazımını tanımlar.

Rust üreticisi her çıktıyı bu ortak kaynaklardan ve kendisine özel iş akışından oluşturur.

| Türetilmiş skill | Ortak kurallara eklenen akış |
|---|---|
| `generate-notion-styles` | Sayfayı oluştur ve teslim et. |
| `generate-notion-styles-with-verificate` | Sayfayı oluştur, açık ve koyu temada ve telefon genişliğinde görsel olarak doğrula. |
| `verified-notes` | Kaynakları araştır, notları yaz, bağımsız inceleme bulgularını doğrulayıp düzelt, ardından sayfaya dönüştür. |

Üç çıktı da aynı kaynakları kullanır. Hangi kaynağın ve ek davranışın hangi çıktıya gireceği `cli/skills.rs` içindeki tanımlarla seçilir. [Notion styles page reposu](https://github.com/saadettinBerber/notion-styles-page)

## clean-skillcraft’ta üretim ve bakım

Üretici, kaynak kuralları ve şablondaki ek talimatları tek bir `SKILL.md` içinde birleştirir. Çıktı, başka bir skill’i okuma talimatı yerine kuralların tamamını içerir. Mevcut üretici, kodlama öncesi düşünme, formatlama, test okunabilirliği, test, kodlama ve refactor skill’lerini oluşturur.

<figure>
<svg viewBox="0 0 680 150" role="img" aria-label="Core ve seçilen katmanlar üreticide birleşir ve kullanıma hazır bir skill dosyası oluşturur.">
<rect x="10" y="30" width="200" height="90" rx="10" class="diagram-node"/>
<text x="110" y="64" text-anchor="middle" font-size="17" font-weight="600" class="diagram-text">Kaynaklar</text>
<text x="110" y="91" text-anchor="middle" font-size="13" class="diagram-muted">Core + seçilen katmanlar</text>
<path d="M 214 75 H 232" fill="none" stroke-width="2" class="diagram-line"/>
<path d="M 226 70 L 232 75 L 226 80" fill="none" stroke-width="2" class="diagram-line"/>
<rect x="240" y="30" width="200" height="90" rx="10" class="diagram-node"/>
<text x="340" y="64" text-anchor="middle" font-size="17" font-weight="600" class="diagram-text">Üretici</text>
<text x="340" y="91" text-anchor="middle" font-size="13" class="diagram-muted">Talimatları birleştirir</text>
<path d="M 444 75 H 462" fill="none" stroke-width="2" class="diagram-line"/>
<path d="M 456 70 L 462 75 L 456 80" fill="none" stroke-width="2" class="diagram-line"/>
<rect x="470" y="30" width="200" height="90" rx="10" class="diagram-node"/>
<text x="570" y="64" text-anchor="middle" font-size="17" font-weight="600" class="diagram-text">Türetilmiş skill</text>
<text x="570" y="91" text-anchor="middle" font-size="13" class="diagram-muted">Kullanıma hazır SKILL.md</text>
</svg>
<figcaption>Ortak kurallar kaynakta güncellenir. İlgili skill dosyaları yeniden üretilir.</figcaption>
</figure>

1. **Kuralı kaynağında düzenle.** Örneğin isimlendirme kuralını Core içinde güncelle.
2. **İlgili çıktıları yeniden üret.** Core kullanan skill’ler yeni kuralı alsın.
3. **Güncelliği denetle.** Üretilmiş dosyaların kaynaklarla eşleştiğini kontrol et.

clean-skillcraft’ta yirmi çıktı tanımı vardır. Çıktılar `skills/<skill-adı>/SKILL.md` dosyalarına yazılır. Formatlama, kendisinden türeyen skill’lerden önce üretilir. Okunabilirlik ve test geliştirme skill’leri birbirine bağımlı değildir.

| Kaynak | Şablon | Türetilmiş skill |
|---|---|---|
| `skills/codebase-research/SKILL.md` | `skills/templates/thinking-before-coding.template.md` | `thinking-before-coding` |
| `skills/clean-code-principles/SKILL.md` | `skills/templates/clean-code-formatting.template.md` | `clean-code-formatting` |
| `skills/clean-code-formatting/SKILL.md` | `skills/templates/clean-code-test-readability.template.md` | `clean-code-test-readability` |
| `skills/clean-code-formatting/SKILL.md` | `skills/templates/clean-code-tests.template.md` | `clean-code-tests` |
| `skills/clean-code-formatting/SKILL.md` | `skills/templates/clean-code-coding.template.md` | `clean-code-coding` |
| `skills/clean-code-formatting/SKILL.md` | `skills/templates/clean-code-refactoring.template.md` | `clean-code-refactoring` |
| `skills/thinking-before-coding/SKILL.md` | `skills/templates/java-thinking-before-coding.template.md` | `java-thinking-before-coding` |
| `skills/java-thinking-before-coding/SKILL.md` | `skills/templates/java-planner.template.md` | `java-planner` |
| `skills/clean-code-refactoring/SKILL.md` | `skills/templates/java-refactoring.template.md` | `java-refactoring` |
| `skills/clean-code-formatting/SKILL.md` + test, kodlama ve refactor ekleri | `skills/templates/java-developer.template.md` | `java-developer` |
| `skills/cores/plan-review.md` | `skills/templates/java-plan-review.template.md` | `java-plan-review` |
| `skills/cores/orchestrator.md` | `skills/templates/java-orchestrator.template.md` | `java-orchestrator` |
| `skills/cores/next-step.md` | `skills/templates/java-next-step.template.md` | `java-next-step` |
| Java satırlarıyla aynı kaynaklar | `skills/templates/rust-<ad>.template.md` | `rust-thinking-before-coding`, `rust-planner`, `rust-refactoring`, `rust-developer`, `rust-plan-review`, `rust-orchestrator`, `rust-next-step` |

Şablon ve katman gövdeleri `{{include:skills/partials/<ad>.md}}` ile ortak parçayı yerinde açar. Parça başka bir include ya da `{{core}}` içeremez; parça değişince onu kullanan bütün çıktılar eskir.

```sh
cargo run --locked -- generate
cargo run --locked -- generate --check
```

İkinci komut, dosya yazmadan yirmi çıktının da kaynaklarla güncel olduğunu doğrular. Ortak ilkeler `skills/clean-code-principles/SKILL.md` içinde; formatlama, test okunabilirliği, test, kodlama ve refactor kurallarının ekleri ayrı şablonlarda düzenlenir. Formatlama kuralı değiştiğinde formatlama skill’i ve ondan türeyen bütün çıktılar yeniden üretilir. Okunabilirlik denetiminin kuralları değiştiğinde yalnız okunabilirlik skill’i güncellenir. Test, kodlama veya refactor kurallarındaki değişiklikler yalnız ilgili skill’e aktarılır.

:::terms
- **Decorator:** Var olan davranışı koruyarak üzerine yeni sorumluluk ekleme yaklaşımı. Bu belgede skill talimatlarının katmanlar hâlinde birleştirilmesini anlatır.
- **Core skill:** Bir skill ailesinin ortak kurallarını taşıyan temel kaynak skill.
- **Orkestrasyon:** İşleri ajanlara dağıtma, bağımlılıkları ve ilerlemeyi yönetme, sonuçları birleştirme.
- **Türetilmiş skill:** Kaynak kurallar ve seçilen katmanlar birleştirilerek üretilen skill.
:::
