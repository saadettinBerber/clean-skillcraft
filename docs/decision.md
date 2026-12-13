# clean-skillcraft geliştirme kararları

**Hedef dal** `main`

**Geliştirme dili** Rust

**14 Aralık 2026** · D1, D2 ve D5 tamamlandı. D3, D4 ve D6 açık. Yeni geliştirme duraklatıldı.

## Kaynaklar

| Kaynak | Erişim | Konum |
|---|---|---|
| Proje kuralları | Markdown | [AGENTS.md](../AGENTS.md) |
| Kodlama ilkeleri | Markdown | [Clean Code](../skills/clean-code-principles/SKILL.md) ve [testler](../skills/clean-code-tests/SKILL.md) |
| Yazılım kaygıları | Markdown | [Dosyaların korunması](concerns/integrity.md) ve [doğrulama](concerns/testing.md) |
| Çalışma ortamı | Markdown | [Kaynak sınırları](#kaynak-sınırlarına-göre-çalışma) ve [Codex bağlamı](concerns/context.md) |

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

## Kaynak sınırlarına göre çalışma

| Durum | Önerilen düzen |
|---|---|
| Disk daralıyor | Worktree, derleme çıktıları ve geçici kopyaların toplamını ölç. İki çalışma alanını sırayla kullan. Yalnız izin verilen, kullanılmayan çıktıları ve tamamen birleştirilmiş temiz worktree’leri kaldır. |
| Tek geliştirici ajanına yer var | Aynı ajan ayrı dizinlerde önce Red sonra Green çalışır. Bağımsız refactor için geliştirici durduğunda farklı bir ajan devralır. |
| İstek veya token hızı sınırlı | Ajanların toplam hızını dikkate al. Başlangıçları kaydır. İki ajan olsa bile gerekirse tek seferde yalnız biri istek göndersin. |
| Beş saatlik kota azalıyor | Kalan kullanım ve yenilenme zamanını sağlayıcıdan kontrol et. Final denetimlerine pay ayır. Sonraki adım sığmıyorsa doğrulanmış commit ve kalan işle birlikte devir kaydı bırak. |
| Kota bilgisi yok | Bilinmeyen bir kapasiteye güvenme. Önce sıralı çalış, ölçüm geldikçe yeniden değerlendir. |

Sıralı çalışma istek yoğunluğunu azaltabilir. Toplam kotayı artırmaz. Birden çok sınır varsa hepsini karşılayan düzeni seç.

## Yapılacak işler

Bu tablodaki D1–D6, `4ba9c78` incelemesinin bulgularıdır. Durumlar `main` dalını gösterir. Ayrı worktree’lerdeki denemeler kabul kanıtı sayılmaz.

| İş | Kabul koşulu | Durum |
|---|---|---|
| D1 — CLI yedeği | İçeriği değişmiş yedek veya yerine konan başka bir dosya geri yüklenmez ve silinmez. Kurulum hatası korunur. | Tamamlandı |
| D2 — Geçici dizin | Aynı yere gelen başka dizin ve ilgisiz dosyalar korunur. Değişmiş çalışma alanıyla doğrulama başarılı sayılmaz. | Tamamlandı |
| D3 — Bağlantı hedefi | Planlama sonrası hedefe yalnızca son eğik çizgi eklense bile işlem durur ve düzenlenen bağlantı korunur. | Açık |
| D4 — Açık dosya sınırı | 64 açık dosya sınırında 100 ayrı dizine dosya kurulabilir ve bu dosyalar kalıntı bırakmadan kaldırılabilir. | Açık |
| D5 — Yedek dizini testi | Dosya adı ve içerik aynı kaldığında dizin kimliği denetimini kaldırmak testi bozar. | Tamamlandı |
| [D6 — Çalışan CLI](plans/D6.md) | Aynı içerikle geçici kopya çalıştığında E2E geçer, doğrudan Cargo çıktısı çalıştığında dosya kimliği nedeniyle başarısız olur. | Açık |

## Çalışma sırası

D3 ve D4 için `decisions-red` dalındaki testler hataları yeniden üretiyor. Çalışmaya dönüldüğünde önce bu iki düzeltme doğrulanır. Ardından D6 için çalışan dosyanın kimliği sınanır. Bağımsız inceleme ve uyarı denetimlerinden sonra E2E çalışır.

## Birleştirme kuralları

Orkestratör ortak tabanı ve Red kanıtını kaydeder, birleştirme çakışmalarını çözer ve birleşik sonucu denetler. Aynı dosyaları değiştiren işler sırayla birleşir. Yeni bir işe geçerken önceki işin doğrulama kaydı korunur.

## Karar geçmişi

D1 ve D2 kapsamında [CLI kopyasının](../src/update/cli_copy.rs) kimliği, içeriği ve izinleri doğrulanır. [Geçici dizin](../src/update/snapshot.rs) yalnızca boşsa ve kimliği korunmuşsa kaldırılır. D5 için geçici proje kopyasında dizin kimliği karşılaştırması etkisizleştirildi. [Geri alma ve temizleme testlerinin](../src/install/transaction_tests/identity.rs) ikisi de aynı adlı ve aynı içerikli yedeğin yanlış dizinden kullanıldığını yakaladı.

[CLI güncellemesinde hangi dosyanın çalıştırılacağı](plans/D6.md) ilk olarak bu dosyada kaydedildi. İncelemenin dayandığı sürüm ve test senaryoları bu bağlantıda korunuyor.
