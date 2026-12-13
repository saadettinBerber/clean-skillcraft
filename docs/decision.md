# clean-skillcraft geliştirme kararları

**Hedef dal** `main`

**Geliştirme dili** Rust

## Kaynaklar

| Kaynak | Erişim | Konum |
|---|---|---|
| Proje kuralları | Markdown | [AGENTS.md](../AGENTS.md) |
| Kodlama ilkeleri | Markdown | [Clean Code](../skills/clean-code-principles/SKILL.md) ve [testler](../skills/clean-code-tests/SKILL.md) |
| Yazılım kaygıları | Markdown | [Dosyaların korunması](concerns/integrity.md) ve [doğrulama](concerns/testing.md) |
| Çalışma ortamı | Markdown | [Kaynak kullanımı](../skills/partials/resource-guidance.md) ve [Codex bağlamı](concerns/context.md) |

## Geliştirme standartları

| Karar | Seçim |
|---|---|
| Geliştirme modeli | Red ve Green ayrı worktree’lerde çalışır. Green, doğrulanmış Red üzerine kurulur. |
| Çalışma düzeni | Disk sınırlıysa aynı iki worktree’yi sırayla kullan. Yeni işten önce çıktılar için de yer ayır. |
| Ajan kullanımı | Kota daraldığında işleri sırala. İstek hızı elverirse Red sonraki bağımsız testi hazırlarken Green doğrulanmış önceki adımı uygular. Bağımsız inceleme için kapasite ayır. |
| Bağlam sınırı | Her ajan için kullanılabilir bağlamın %50’sinde otomatik sıkıştırmayı hedefle. Desteği ve etkin ayarı doğrula. Görünmüyorsa doğrulanmış adımda devir kaydı bırak. |
| Refactoring | Her grubun ardından bağımsız ajan üretim kodunu ve testleri birlikte inceler. Orkestratör doğruladığı bulguları kapatır. |
| Green denetimi | İlgili testler, `cargo check --locked --all-targets` ve `rust-check --strict --class --since <Red öncesi commit>` |
| Refactor denetimi | Kapsamdaki tüm testler ve grubun başlangıcından itibaren aynı sıkı denetim |
| Başarı ölçütü | Uyarı kalmaz. Derleyici ve Clippy uyarıları hata sayılır. Üretilen skill’ler güncel olur. |
| Belgesiz okuma | Son refactor sonrasında bağımsız ajanlar davranışı kod ve testlerden çıkarır. |
| Mutation testing | Riskli davranışlarda geliştirici seçilen hatayı geçici kopyada dener. E2E gerektiren denemeler finalde yapılır. |
| Final | Orkestratör biçimi, tüm Rust hedeflerini, üretilen belgeleri, birim ve plan testlerini denetler. Geçici kurulum ve E2E en son çalışır. |

## Birleştirme kuralları

Orkestratör ortak tabanı ve Red kanıtını kaydeder, birleştirme çakışmalarını çözer ve birleşik sonucu denetler. Aynı dosyaları değiştiren işler sırayla birleşir. Yeni bir işe geçerken önceki işin doğrulama kaydı korunur.

## Karar geçmişi

[CLI güncellemesinde hangi dosyanın çalıştırılacağı](plans/D6.md) ilk olarak bu dosyada kaydedildi. İncelemenin dayandığı sürüm ve test senaryoları bu bağlantıda korunuyor.
