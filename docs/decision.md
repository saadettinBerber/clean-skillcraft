# CLI güncellemesinde doğrulanacak dosyanın seçimi

**14 Aralık 2026 · `main` · Rust · `4ba9c78` incelemesi**

## Karar

`update`, `generate --check` komutunu Cargo çıktısından aldığı bağımsız bir
geçici kopya üzerinde çalıştırır. Kurulum sonunda CLI’ın içeriğini bu kopyayı
oluştururken okuduğu baytlarla karşılaştırır.

Başka bir derleme, kontrol sürerken Cargo çıktısını A sürümünden B’ye
değiştirip tekrar A’ya döndürebilir. Başta ve sonda A’yı okumak, arada hangi
sürümün çalıştığını göstermez. Geçici kopya sayesinde kontrol A üzerinde sürer.
Kontrol bittiğinde Cargo çıktısı hâlâ B ise güncelleme kuruluma geçmeden durur.

## D6 — Testin kaçırdığı hata

**Durum açık.** Mevcut [güncelleme kodu](../src/update.rs#L107) geçici
kopyayı çalıştırıyor. Ancak [birim testi](../src/update/tests/artifact.rs)
kendi kontrol işlevini kullanıyor. [E2E test aracı](../tests/fixtures/update_tool.rs#L60)
ise çalışan dosya ile Cargo çıktısının yalnızca baytlarını karşılaştırıyor.
İçerikleri aynı olduğunda bu karşılaştırma hangi dosyanın çalıştığını ayırt edemiyor.

İnceleme sırasında geçici bir proje kopyasında `build_verified` içindeki
kontrol işlevini, kendisine verilen yolu yok sayıp doğrudan `built` dosyasını
çalıştıracak şekilde değiştirdik. İlgili testler yine geçti. Mutasyon
testinde bu sonuca *surviving mutant* denir.

| Senaryo | Testin doğrulaması gereken sonuç |
|---|---|
| Geçici kopya A, Cargo çıktısı A | Çalışan dosyanın içeriği A ve dosya kimliği Cargo çıktısından farklıdır. |
| Doğrudan Cargo çıktısı A çalıştırılır | İçerik eşleşse bile test aynı dosyanın çalıştırıldığını saptayıp başarısız olur. |
| Cargo çıktısı kontrol sırasında A → B → A olur | Kontrolün okuduğu geçici kopya A olarak kalır. |
| Cargo çıktısı kontrol sonunda B olarak kalır | Kurulum başlamaz. Kurulu CLI ve bekleyen skill dosyaları korunur. |

## Geliştirme standartları

| Karar | Seçim |
|---|---|
| Dosya kimliği | E2E testinde çalışan dosyanın ve Cargo çıktısının dosya sistemi kimliklerini karşılaştır. İki farklı yol aynı dosyayı gösterebilir. |
| İçerik | Mevcut bayt karşılaştırmasını koru. Farklı bir dosyanın çalışması tek başına doğru sürümü kanıtlamaz. |
| Mutasyon testi | Geçici proje kopyasında yalnızca çalıştırılan dosyayı değiştir. Testin dosya kimliği nedeniyle başarısız olduğunu doğrula. |
| Test sırası | Birim testlerini önce, E2E senaryolarını en son çalıştır. |

## Yapılacak işler

| İş | Kabul koşulu | Durum |
|---|---|---|
| D6 — Çalışan dosyanın kimliğini sınama | Aynı E2E testi geçici kopyayla geçer, doğrudan Cargo çıktısıyla beklenen nedenle başarısız olur. | Açık |

## Kaynaklar

| Kaynak | Erişim | Konum |
|---|---|---|
| Yazılım kaygıları | Markdown | [Yerel kurulumların korunması](../README.md#protecting-local-installations) |
| Test ilkeleri | Markdown | [FIRST ve testlerin hataları yakalama gücü](../skills/clean-code-refactoring/SKILL.md#first-for-behavior-tests) |
| Güncelleme senaryoları | Rust | [Derleme değiştiğinde kurulumun durması](../tests/update/replacements.rs) |
