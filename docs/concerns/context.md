# Codex bağlamını yönetme

**Karar** Her ajan için kullanılabilir bağlamın %50’sinde otomatik sıkıştırma hedeflenir. Bu değer iki ayrı zamanda uygulanır.

- Tur sonunda Codex kullanılabilir bağlamın %50’sine ulaşan konuşmayı sıkıştırır.
- Tur içinde Codex toplam etkin bağlamı belirlenen token eşiğiyle karşılaştırır. Uzun bir araç çıktısı eşiği tek seferde aşabilir. Eşik, kullanımın her an %50’nin altında kalacağını garanti etmez.

## İncelenen yapılandırma

14 Aralık 2026 tarihinde Red ve Green worktree’lerinde Codex CLI 0.177.4, proje katmanından aşağıdaki değerleri okudu. Bu kayıt, ayarların yüklendiğini gösterir. Bir sıkıştırma olayını gözlemlemedik. Ayarlar [proje yapılandırmasında](../../.codex/config.toml) yer alıyor. Genel kullanıcı profili değişmedi.

```toml
model_post_turn_compact_threshold_percent = 50
model_auto_compact_token_limit = 129200
model_auto_compact_token_limit_scope = "total"
```

## Model değiştiğinde

1. Etkin modelin pencere boyutunu ve kullanılabilir oranını doğrula. Codex CLI’da `codex debug models` kataloğunu ve varsa `model_context_window` ayarını kontrol et. Modelin desteklediği en büyük pencere etkin pencereden farklı olabilir.
2. Tur içi sınırı `floor(pencere × kullanılabilir oran × 0,50)` olarak hesapla. Bu projedeki ilk değer `272000 × 0,95 × 0,50 = 129200` token. Model veya pencere değiştiğinde bu sabit sayı kendiliğinden değişmez. Farklı model kullanan ajanlar için eşiği ayrı hesapla. Kullanılabilir pencere zaten bildiriliyorsa oranı ikinci kez uygulama.
3. Ayarı destekleyen Codex sürümünde `codex app-server --strict-config --print-startup-config` ile yapılandırmayı doğrula. Yeni oturumda `config/read` sonucunda proje katmanının etkin olduğunu ve beklenen değerleri kontrol et. Güvenilmeyen çalışma dizinlerinde veya farklı profil kullanan ajanlarda aynı ayarların yüklendiğini varsayma.
4. Tur içi eşik doğrulanamıyorsa bu sınırlamayı bildir. Doğrulanmış adım sonunda dalı, commit’i, test sonucunu, açık riski ve sonraki işi kaydet. Gerekirse yeni ajana devret. Bağlam sıkıştırma istek hızını veya beş saatlik kotayı yenilemez.

Ayar adları ve öncelikler için [Codex yapılandırma referansına](https://developers.openai.com/codex/config-reference/) ve [proje ayarlarına](https://developers.openai.com/codex/config-basic/) bak.
