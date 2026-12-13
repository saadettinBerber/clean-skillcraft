# Kurulumda dosyaların korunması

Aşağıdaki koşullar açık işler için kabul ölçütleridir. Uygulama durumu [karar kaydında](../decision.md) izlenir.

## Geri alma

CLI yedeği yalnızca alınan dosyanın kimliği, türü, içeriği ve izinleri doğrulandığında kullanılabilir. Kurulumun başarılı olması, yedek yoluna sonradan konmuş bir dosyayı silme yetkisi vermez. Asıl hata ile kurtarma sorunu birlikte görülebilmelidir.

## Sahiplik

Geçici çalışma alanı taşınırsa aynı konuma gelen başka bir dizin önceki işlemin malı sayılmaz. Temizleme yalnızca doğrulanmış dosyayı ve boş kalan, kimliği doğrulanmış dizini kaldırır. Başka dosyaları korur.

Beceri kaldırılırken bağlantının yazılı hedefi ve çözülmüş hedefi birlikte korunur. Hedefe eklenen son eğik çizgi bile planlamadan sonraki bir kullanıcı düzenlemesi olabilir.

## Kaynak sınırları

İşlem günlüğü dizinleri doğrularken açık tanıtıcı sayısının dizin sayısıyla birlikte büyümesini önler. Başarısız bir işlemde önceki dosyalar geri alınır. Dosya sayısı ve dosyaların dağıldığı dizin sayısı ayrı sınanır.
