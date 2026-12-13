# Geliştirme düzenini seçme

İlk kez açtığın projede `$development-setup` ile başla. Onayladığın seçimleri `$decision` ile kaydet. Bir özelliği uygulamak istediğinde dilin planlayıcısı bu kaydı kullanır.

## İlk kullanım

> $development-setup Bu projede testleri nasıl çalıştırıyoruz? Diskim sınırlı, en fazla iki geliştirici ajan kullanabilirim. E2E en sonda olsun. Önce seçenekleri göster.

Skill, projedeki komutları ve eldeki kaynakları inceler. Kontrol edemediği bir kotayı tahmin etmez. İlk öneri ayarları değiştirmez.

| Gözlem | Nasıl ilerlenir? | Ne zaman değiştirilmeli? |
|---|---|---|
| İki çalışma alanı ancak sığıyor | Red ve Green için birer worktree kullan. Derleme çıktılarını da hesaba kat. | Yeni işten önce alanı ölç. Aktif çıktıları koru. |
| İstek sayısı sınırlı | Aynı anda tek ajan istekte bulunsun. Red kanıtı kaydeder, Green devralır. | İstek ve token hızı uygunsa bağımsız işlerde kısa süreli örtüşme dene. |
| Beş saatlik kota azalıyor | İşleri sırala. Son denetimler için pay ayır. Sonraki adım sığmıyorsa devir kaydıyla dur. | Sağlayıcının bildirdiği yenileme zamanını bekle. |
| Yalnız bir geliştiriciye yer var | Aynı ajan iki worktree arasında sırayla çalışabilir. | Bağımsız refactor için geliştiricinin işi bitince farklı bir ajan kullan. |

İki geliştiriciye yer varsa Red ilk testi kanıtlayıp devreder. Green bu adımı uygularken Red, ortak dosyalara dokunmayan ikinci işin testini hazırlayabilir. Aynı davranışa bağlı ikinci iş, ilk değişiklik doğrulanana kadar bekler. İki rol kullanmak toplam kotayı artırmaz.

## Seçimi kaydetme ve denetleme

> $decision Kabul ettiğim düzeni docs/decision.md içinde güncelle. Red ve Green ayrı worktree kullansın, E2E en sonda olsun. Diğer kararları koru.

> $decision Mevcut kararların proje talimatlarıyla ve kullanılan komutlarla çelişip çelişmediğini kontrol et. Dosyayı değiştirme.

Örnek biçim için [karar örneğine](decision-example.md), bu projenin etkin seçimleri için [karar kaydına](decision.md) bak.

## Bağlam yönetimi

> $development-setup Ajanlar için kullanılabilir bağlamın %50’sinde otomatik sıkıştırmayı bu projede yapılandır. Hangi ayarların etkin olduğunu doğrula.

Bu açık istek, desteklenen ayarları proje düzeyinde uygulamaya yöneliktir. [Codex ayarlarının sınırlarını ve model değişikliğini](concerns/context.md) kontrol et.
