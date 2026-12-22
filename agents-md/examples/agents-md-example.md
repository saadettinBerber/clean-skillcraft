# Örnek `AGENTS.md` şablonu

Bu belge, yeni veya çok modüllü bir repoda `AGENTS.md` (ve alt modül `AGENTS.md`) oluştururken uyarlanabilecek örnek şablondur. Proje adları, dosya yolları, araç takma adları, `<proje-cli>` komutları ve denetim araçları yer tutucudur; hedef repoda doğrulamadan kullanma.

## Kök `AGENTS.md` örneği

````markdown
# <Proje Adı>

Bu dosya, depo içindeki kalıcı mühendislik yaklaşımını, yerel araçları, skill akışını, Git disiplinini ve doğrulama kapılarını tanımlar.

## Belgeler ve kararlar

**Yeni bir işe başlamadan önce güncel karar ve plan belgelerini kontrol et.**

- Onaylı geliştirme standartlarını, iş sırasını ve birleştirme kurallarını [<karar-dosyası>](docs/decision.md) üzerinden takip et *(varsayılan `docs/decision.md` veya projenin özel yolu)*.
- Ön koşulları, kabul ölçütlerini ve açık işleri [görev planlarından](docs/plans) oku.
- Alan terimleri ve kavram ayrımları için önce [sözlüğe](docs/dictionary.md) bak; onaylı terimleri tutarlı kullan, sözlüğü sessizce değiştirme. Gerçekten eksik bir terim için görev sonunda tek satırlık tanım öner.
- Kalıcı iş kurallarını ve modüller arası sözleşmeleri [yazılım kaygıları dizininde](docs/concerns/index.md) doğrula; varsayılan erişim salt okunurdur.
- **Karar sınırı:** Kapsam içi ve davranışı koruyan teknik tercihlerde bağımsız ilerle. Yeni iş kuralı, eşik, varsayılan değer, yetki veya hata davranışı değişikliğinde ve belge-kod çelişkisinde ürün sahibinden onay al.
- Modüle özel derleme ve test adımları için ilgili alt `AGENTS.md` dosyasını oku: [core](modules/core/AGENTS.md) · [api](modules/api/AGENTS.md).

## Mimari, dil ve modül sınırları

**Önce davranışın hangi modüle ait olduğunu belirle. Değişikliği o modülde yap ve kullanan modüllerde doğrula.**

- Uygulama kodunda `<dil ve sürüm>` ve `UTF-8` kodlama kullan; derleme profili ve ortam ayarlarını [derleme rehberinde](docs/build.md) doğrula.
- İş kuralları tek sahibi olan alan modellerinde yaşar; UI, ağ, veritabanı ve dosya bağdaştırıcıları iş kuralı taşımaz.
- Kalıcı sınır ve bağımlılık kurallarını yalnızca düz metin olarak bırakma; yapı ve çalıştırılabilir mimari kısıtlarla (mimari test veya statik denetim kapısı) zorla. Henüz otomatik kapısı olmayan bir kuralı açık bir **boşluk (gap)** olarak kaydet.
- Üretim kaynak ağaçlarına test kodu veya geçici `main()` dosyaları koyma.
- Birim testlerini üretim paketini aynalayacak dizine koy; FIRST ilkelerini uygula. Test çiftlerinde sırayla bellek-içi `fake` veya lambda tercih et; `mock` son çare olsun.
- Hata çıktığında önce kök nedenini araştır; engel sürerse yalnızca etkilenen işi bekletip bağımsız hazır işe devam et.

### Çalıştırılabilir mimari kısıt örnekleri (few-shot)

*Aşağıdaki Java/çok-modüllü örnekler yer tutucudur; hedef depoda gerçek paket, modül ve doğrulama komutlarıyla değiştir veya otomatik kapı yoksa boşluk olarak kaydet.*

- **ArchUnit paket / SDK sınırı (`modules/core` → dış bağdaştırıcı yasağı):**
  - *Kural:* `<paket-kökü>.core..` paketleri `<paket-kökü>.api..`, UI, HTTP/SDK veya veritabanı bağdaştırıcı paketlerine bağımlı olamaz.
  - *Otomatik kapı:* `mvn -pl modules/core -Dtest=ArchitectureBoundaryTest test` *(örnek; gerçek test sınıfı ve komutunu doğrula)*.
  - *Örnek kontrol:*
    ```java
    noClasses().that().resideInAPackage("<paket-kökü>.core..")
        .should().dependOnClassesThat()
        .resideInAnyPackage("<paket-kökü>.api..", "java.net.http..", "jakarta.persistence..");
    ```
- **Modül bağımlılık sınırı (`core` modülü `api` modülünü veya web çerçevesini içeri alamaz):**
  - *Kural:* `modules/core/pom.xml` dosyası `api` modülüne veya taşıma/web çerçevesine bağımlılık tanımlayamaz; bağımlılık yönü yalnızca `api` → `core` şeklindedir.
  - *Otomatik kapı:* `mvn dependency:tree -pl modules/core` veya derleme içi yasaklı bağımlılık kuralı (`maven-enforcer-plugin` `bannedDependencies`) *(henüz yapılandırılmadıysa: `Gap: henüz otomatik enforcer kapısı yok — yalnızca elle inceleniyor` şeklinde işaretle)*.

## Geliştirme kaynakları ve yerel araçlar

**İlgili kaynağı ve yerel aracı kullanmadan önce ortamda doğrulanmış yolunu veya adını kontrol et; araç veya kaynak yoksa eksiklik olarak raporla, kural veya sonuç uydurma.**

| Kaynak veya araç | Erişim / komut | Ne zaman kullanılır? |
|---|---|---|
| Proje ilkeleri *(opsiyonel)* | [docs/principles.md](docs/principles.md) *(veya seçili depo içi/dışı ilke kaynağı)* | Mimari, adlandırma, SOLID, Demeter Yasası, test ve refactoring kararlarını gerekçelendirirken |
| Yazılım kaygıları *(düz Markdown)* | [docs/concerns/index.md](docs/concerns/index.md) | Proje iş kuralları, modüller arası sözleşmeler ve eşzamanlılık sınırlarında |
| `<proje-cli>` *(yerel örnek yer tutucu)* | `<proje-cli> <alt-komut> [uygulama]` *(yerel ortamda doğrulayıp doldur)* | Yerel uygulama ve servisleri manuel `java -jar` / `docker` yerine kontrollü başlatmak, durumunu görmek veya log okumak için |
| Kitap / standart referansları *(opsiyonel)* | `<standart-yolu-veya-url>` *(yalnızca seçilmişse)* | İlkeler ve kaygılar dışında kalan derin standart veya kitap doğrulamalarında |
| Derleme ve ortam rehberi | [docs/build.md](docs/build.md) | Çevrimdışı derleme, önbellek veya yerel araç kurulumu sorunlarında |
| Teknoloji yığını | [docs/tech-stack.md](docs/tech-stack.md) | Sürüm, bağımlılık ve test aracı envanterini doğrularken |

### Yazılım kaygıları tutarlılık ve güncellik kuralları

- **Depo konumu ve yetki:** Kanonik kaynak [docs/concerns/index.md](docs/concerns/index.md) altındaki Markdown kayıtlarıdır *(farklı bir depo/ADR/wiki kullanılıyorsa gerçek yolunu yaz)*. Normal görevlerde varsayılan erişim **salt okunurdur**; eskimiş (`stale`) veya kodla çelişen kayıtları düzenlemeden raporla. Yazma yetkisi yalnızca kapsamı onaylanmış bakım veya kapanış adımlarındadır.
- **Ekleme, güncelleme ve silmede 4 maddeli kapı:**
  1. **Kod ve test hizası:** Atıf yapılan her dosya, sembol, ayar veya davranış güncel kod ve testlerle uyuşmalıdır; silme veya yeniden adlandırmada sahipsiz kalan atıfları kaldır ya da güncelle.
  2. **Bağlantı, bağımlılık ve dizin bütünlüğü:** Kırık bağlantı, eksik kayıt veya askıda gelen/giden referans bırakma; `index.md` ve kategori listelerini senkron tut.
  3. **Çelişki ve tekrar denetimi:** Mevcut kaygılarla sessiz çelişki veya kopya kural oluşturma; belirsiz çelişkiyi kullanıcıya bildir.
  4. **Doğrulayıcı / yeniden üretim adımı:** Depo bir bağlantı doğrulayıcısı veya türetilmiş görünüm üreticisi kullanıyorsa çalıştırıp temiz çıktı doğrula; türetilmiş çıktıları elle düzenleme.
- **Atıf biçimi:** Alıntılanan her kaydı gerçek dosya yolu, başlık ve (varsa) kayıt kimliğiyle göster.

### Yerel CLI / launcher sözleşmesi

- **İş bazında komutlar:** Başlatma, durum, log, veri/snapshot veya denetim alt komutlarını amacına göre ayrı belgele; manuel süreç komutlarıyla atlama.
- **JSON ve bayrak konumu:** Yapılandırılmış çıktıda `--json` kullan; global bayrakları aracın istediği konuma yerleştir.
- **Etkileşimsiz çalıştırma:** İnsan gerektiren TUI, pager veya etkileşimli istem çalıştırma (`--no-pager` veya eşdeğeri kullan).
- **Güvenlik modları:** Hedefi yerel geliştirme, salt okunur uzak veya yazma yetkili uzak olarak ayır. Durum değiştiren uzak işlemlerde `--dry-run` → kullanıcı onayı → açık onay bayrağı sırasını uygula.
- **Çıkış kodları:** `0` başarılı · `1` işlem/kural hatası · `2` kullanım/parametre/ortam hatası · `3` politika/onay reddi veya eksik analiz *(hedef araçtan doğrula)*.
- **Eksik araç yedek planı:** Araç kurulu değilse çıktı veya durum uydurma; kendi kendine güncelleme çalıştırmadan önce kullanıcıya sor.

| Belirti / Kod | Çözüm |
|---|---|
| `2` / bilinmeyen bayrak veya yanlış konum | `--help` ile global/alt-komut bayrak sırasını doğrula, komutu yeniden kur. |
| Bağlantı reddedildi / servis hazır değil | Hedef profili ve yerel launcher durumunu kontrol et; elle servis ayağa kaldırma. |
| Araç bulunamadı / eski sürüm | Eksikliği raporla; kurulum veya güncelleme öncesi kullanıcı onayı al. |

## Skill akışı

**Değişikliğin bulunduğu adıma göre ilgili skill’i yükle; ayrıntılı kurallar ilgili `SKILL.md` dosyasındadır.**

| Aşama | Skill | Ne yapar? |
|---|---|---|
| Yönlendirme | `<dil>-next-step` | Mevcut kanıta göre sıradaki uygun adımı ve skill’i önerir |
| Araştırma ve tasarım | `<dil>-thinking-before-coding` | Kod, test ve proje kaynaklarıyla iş mantığını araştırıp tasarım önerir |
| Planlama | `<dil>-planner` | İş sırasını, Green kontrollerini ve refactor noktalarını içeren plan hazırlar |
| Plan inceleme | `<dil>-plan-review` | Planı bağımsız inceleyicilerle salt okunur doğrular |
| Plan formatlama | `plan-formatter` | Onaylı planı karar özeti, iş planı ve alt ajan brief şablonlarına dönüştürür |
| Tekil alt ajan brief'i | `sub-agent-brief` / `sub-agent-brief-development` | Plan dışında tekil geliştirme veya refactor görev brief'ini kendi başına tam üretir |
| Koordinasyon | `<dil>-orchestrator` | Onaylı planı doğrulama ve birleştirme sonuna kadar yürütür |
| Paralel Red | `<dil>-developer-red` | Üretim koduna dokunmadan başarısız Red testini yazar ve kanıtıyla devreder |
| Paralel Green | `<dil>-developer-green` | Doğrulanmış Red testiyle onaylı tasarımı uygular, test + denetimden geçirip devreder |
| Sıralı Red+Green | `<dil>-developer` | Red ve Green adımlarını birlikte yürütür ve planlanan refactor noktalarını izler |
| Refactoring | `<dil>-refactoring` | Testler geçerken üretim ve test kodunu davranışı koruyarak sadeleştirir |
| Belgesiz okuma | `clean-code-test-readability` | Plan olmadan testlerden ve koddan anlaşılan davranışı salt okunur inceler |
| `AGENTS.md` yönetimi | `agents-md` | Kök ve alt modül `AGENTS.md` rehberlerini oluşturur, günceller veya salt okunur denetler |

- **Oturuma skill ile başla:** İlk yanıtta yüklenen skill’i adlandır; görev değişirse uygun skill’e geç.
- **Dil ayrımı:** Alt ajan istemleri, takipler ve devir mesajları İngilizce; kullanıcı iletişimi ve proje belgeleri Türkçedir.

## Alt ajan görev kuralları

- **İlk karakter `/` olsun:** Görev iletisi `/<skill-adı> <iş-kimliği> — <İngilizce başlık>` satırıyla başlar.
- **Tek ve kendi başına tam brief:** Geçerli seçili kaynaklardan gelen gerekçeleri satır içinde özetle; okuma ve yazma kapsamını ayrı yaz; gönderim öncesi yer tutucu bırakma; teslim sınırını (`local` veya `push`) açıkça belirt; geliştirici ve refactor brief’lerine plan veya proje karar dosyası yolu koyma. `plan-formatter` yanında tekil görevlerde `sub-agent-brief` / `sub-agent-brief-development` kullan.
- **Önyargısız refactor brief’i:** Akış veya varsayım dikte etmek yerine `Intent`, `Changes` (`base..tip`), opsiyonel `Constraints`, opsiyonel salt okunur `Sources`, `Scope` ve `Verification` alanlarını kullan.
- **Belgesiz okuma:** `/clean-code-test-readability` ile başlat; yalnızca testleri ve ulaştıkları kodu ver (plan, karar dosyası veya gizli gerekçe verme).

## Geliştirme süreci, Git disiplini ve doğrulama

**Değişiklikleri küçük, atomik, test güdümlü ve incelenebilir adımlarla ilerlet.**

- **Dal adı:** `<tür>/<kapsam>/<eylem-ve-hedef>[-<iş-kimliği>]` (`feat`, `fix`, `test`, `refactor`, `docs`, `build`). Dal adında araç adı öneki kullanma.
- **Commit biçimi:** Atomik Conventional Commits başlığı (`<tür>(<kapsam>): <kısa açıklama>`). Yeni davranışta Red (`test`) commit’i Green (`feat`/`fix`) geçmişinden önce gelir.
- **Commit öncesi kontrol:** `git diff --cached` ile yalnızca amaçlanan değişikliklerin sahnede olduğunu doğrula; tanımlı Git hook’larını çalıştır, izinsiz atlama.
- **Kimlik ve push:** Commit öncesi `git var GIT_AUTHOR_IDENT` ve `git var GIT_COMMITTER_IDENT` değerlerini kontrol et; kimliği ajan kimliğine çevirme. Zorla push yapma ve ana/paylaşılan dallara yetkisiz push atma. Push sonrası `git ls-remote` çıktısını `git rev-parse HEAD` ile karşılaştır.
- **Worktree temizliği:** Geçici worktree’yi yalnızca birleşme ve uzak doğrulama tamamlanınca kaldır.

### Doğrulama ve Law of Demeter kapıları

- **`0`** — Zorunlu kural ihlali yok. *Dikkat (Java):* Çözülmemiş çağrı veya eksik classpath durumunda analiz sessizce eksik kalabilir; çıktı günlüğünü her zaman kontrol et.
- **`1`** — Zorunlu kural ihlali var; commit öncesi düzelt.
- **`2` veya atlanmış analiz (`skipped`)** — Araç, ortam veya kapsam hatası; geçiş sayma, ortamı düzeltip yeniden çalıştır.
- **`3` (eksik analiz)** — Kısmi/eksik analiz; geçiş sayma, eksik bağımlılık veya classpath’i tamamlayıp yeniden çalıştır.
- **Kapsam bayrakları:** `--only` değişen/hedef dosyaları filtreler; `--source` ise tüm analiz kaynağını tanımlar — `--source` kapsamını asla daraltma. Green/değişiklik denetimi için `--since <taban>`, refactor ve kapanış için `--class --since <grup-tabanı>`, uyarı kapısı için `--strict` kullan; Law of Demeter denetimini Red-only adımında değil Green ve sonrasında çalıştır.
- **Çevrimdışı sarmalayıcı örneği:**
  ```sh
  <denetim-aracı> --source <kaynak-kökü> --only <değişen-dosya> --offline
  ```
- **Kök neden sınıflandırması:** Bulguları önce sınıflandır: kapsülleme sızıntısı, hibrit sınıf veya feature envy *(düzeltilmesi gereken)* ile saf DTO/`record`, akıcı API/Builder veya belgelenmiş eski borç *(gerekçeli istisna)*.
- **Çözüm ve gerekçe:** *Tell, Don't Ask* uygula; UI/raporlama sınırlarında dar okuma arayüzü tanımla. Kararı projenin seçili ilke kaynağından gerekçelendir; seçili kaynak yoksa Clean Code ilkeleri ve proje koduyla açıkla. Kapsam veya iş kuralı değişiyorsa ürün sahibine yükselt.
- **Yasak geçici çözümler:** Ara değişkene bölme, kör yönlendirici getter ekleme, testi zayıflatma ve onaysız/belgesiz bastırma (`suppress`) yasaktır.
- **Raporlama:** Her doğrulama sonunda neyin **doğrulandığını** ve neyin **doğrulanamadığını** açıkça ayır.
````

## Alt modül `AGENTS.md` örneği

Çok modüllü repolarda kök kuralları tekrarlama; ilk satırda kök `AGENTS.md` dosyasına yönlendir.

````markdown
# <Modül Adı> — Repository Guidelines

For shared language, encoding, Git, local CLI and verification rules, follow the [root AGENTS.md](../../AGENTS.md).

## Project Structure & Module Organization
- Source lives in `<src/path>`; entry point is `<entry>`; artifacts land in `<build/out>`.
- Do not place tests or ad-hoc `main()` files under production source trees.

## Build, Test, and Run
- `<test cmd>` — runs module unit tests.
- `<build cmd>` — produces the module artifact.
- `<run cmd or <proje-cli> subcommand>` — runs the module locally.

## Coding Style & Naming Conventions
- Indentation, brace style, package/file naming and logger convention.

## Testing Guidelines
- Test directory mirrors production packages; prefer in-memory fakes/lambdas before mocks.

## Commit & PR Guidelines
- Verify staged diff, hooks and author identity per root rules; add only module-specific notes here.

## Security & Configuration Tips
- Never commit secrets, tokens or local runtime configs; redact sensitive payloads from logs.
````
