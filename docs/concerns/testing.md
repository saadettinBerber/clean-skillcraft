# Test hangi hatayı yakalıyor?

Bir korumayı sınarken diğer koşulları aynı tut. Test hem doğru davranışın geçtiğini hem de hedeflenen yanlış davranışın beklenen nedenle başarısız olduğunu göstermeli.

| Koruma | Ayırt edici deneme |
|---|---|
| Yedek dizininin kimliği | Dizin değişsin. Yedeğin dosya adı ve içeriği aynı kalsın. Geri alma ve temizleme yeni dizine dokunmasın. |
| Çalışan dosyanın kimliği | İçeriği aynı tutup doğrudan Cargo çıktısını çalıştır. E2E testi çalışan dosyayı ayırt etsin. [D6 deneyi](../plans/D6.md) |
| Açık dosya sınırı | 64 açık dosya sınırında önce tek dizindeki 100 dosyayı, sonra 100 ayrı dizindeki dosyaları kaldır. Başlangıç ve bitiş durumlarını denetle. |

Seçilen hatayı geçici bir kopyada tek başına uygula. Derleme hatası veya ilgisiz test hatası kanıt sayılmaz. Geçen denemede davranış gerçekten eşdeğerse gerekçesini kaydet. Gerçek fark varsa testi güçlendir ve aynı denemeyi tekrarla.
