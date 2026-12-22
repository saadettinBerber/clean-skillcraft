# `dev-launcher` Kullanan Projeler İçin Örnek `AGENTS.md` Bölümü

Bu örnek, `dev-launcher` araç ekosistemiyle çalışan bir projede kök `AGENTS.md` içindeki **Geliştirme kaynakları ve yerel araçlar** bölümünü uyarlamak için hazırlanmıştır. Tüm araçları kopyalamak yerine yalnızca hedef depoda gerçekten kullanılan alt kümeyi seçin ve ayrıntılı bayrak listelerini her aracın kendi skill'ine veya `--help` çıktısına bağlayın.

## Salt okunur keşif (yazma ve güncelleme öncesi)

Ajanlar masaüstü uygulaması olan `launcher-app` arayüzünü kullanmaz; yalnızca başsız (headless) `dev-launcher-cli` komutlarını `--json` ile çalıştırır:

```sh
dev-launcher-cli list --json
dev-launcher-cli status --json
dev-launcher-cli show <id> --json
dev-launcher-cli doctor --json
dev-launcher-cli config get --json
```

> **Kural:** `install`, `update`, `uninstall`, `tool add|edit|reset|remove` ve `config set` gibi durum değiştiren komutlar açık kullanıcı onayı gerektirir. Eksik veya eski sürüm araçları otomatik kurma/güncelleme; yalnızca boşluk olarak raporla ve `dev-launcher` üzerinden kurulum/güncelleme öner.

`dev-launcher-cli` ortamda kurulu değilse `PATH` ve `~/.local/share/knowledge-bank` yollarını kontrol ederek yerel olarak doğrulayabildiğin araçları raporla; doğrulanamayan araç veya banka takma adı uydurma.

## Kök `AGENTS.md` içine uyarlanacak bölüm örneği

Aşağıdaki tablo, 8 araçlık katalogdan yalnızca ilgili örnek projede (ör. `.check-it` kapısı ve `kb` bankası kullanan bir Java/Rust deposu) gerekli olan alt kümenin nasıl seçileceğini gösterir:

````markdown
## Geliştirme kaynakları ve yerel araçlar

**Araçların kurulum durumunu `dev-launcher-cli list --json` ve `status --json` ile doğrula. Masaüstü `launcher-app` arayüzünü açma; eksik araçları otomatik kurma veya güncelleme, kullanıcıya eksiklik olarak raporla.**

| Kaynak veya araç | Erişim / komut | Ne zaman kullanılır? | Ayrıntılı sözleşme |
|---|---|---|---|
| `kb` (`knowledge-bank`) | `KB_NO_UPDATE_CHECK=1 kb <banka> search "<konu>" --json` · `show <id> --full --json` | Tasarım, inceleme ve refactor sırasında ilke ve kaygı sorgularında | `kb` skill / `kb --help` |
| `coding-principles` *(doğrulanmış banka adı: ör. `principles`)* | `KB_NO_UPDATE_CHECK=1 kb <banka> top --json` | Kademe 1 Clean Code, SOLID, adlandırma, LoD, test ve refactoring gerekçelerinde | `kb` skill |
| `<proje>-concerns` ([docs/software-concerns/index.md](docs/software-concerns/index.md)) | `KB_NO_UPDATE_CHECK=1 kb <proje>-concerns stale --json` · `show <id> --full --json` | Kademe 2 kalıcı iş kuralları, modüller arası sözleşmeler ve yaşam döngüsü değişmezlerinde | `kb` skill + `rules.md` |
| `law-of-demeter` | `law-of-demeter --help` *(Java'da derlenmiş sınıf/classpath ile)* | Green ve refactoring adımlarında Demeter Yasası ve hibrit sınıf denetiminde (`0` temiz, `1` ihlal, `2` hata, `3` eksik Rust analizi) | `law-of-demeter` skill / `--help` |
| `check-it` | `.check-it` yapılandırması ile `--since` · `--class` · `--strict` | Commit/PR öncesi değişim odaklı çoklu araç doğrulama kapısında (`0` temiz, `1` zorunlu ihlal, `2`/atlanan araç hatası) | Repo yapılandırması + `check-it --help` |

*Opsiyonel ekosistem araçları (yalnızca depoda aktif olarak kullanılıyorsa tabloya ekle):*

- `clean-software-concerns` — proje kaygılarını ortak `catalog` taksonomisi ve `rules.md` ile denetlerken (`kb` + `rules.md`).
- `clean-skillcraft` — Java/Rust veya yazım skill iş akışı yönetiliyorsa (`clean-skillcraft` CLI & kurulu `SKILL.md` dosyaları).
- `dsh-bridge` (`dshctl`) — yalnızca DSH üzerinden orkestre edilen alt-ajan oturumları çalıştırılıyorsa (bağlı devir rehberi / `dshctl --help`).
- `notion-page` — `kb <banka> render` veya çevrimdışı Notion benzeri HTML dokümantasyon üretiliyorsa (`notion-page` skill / `notion-page --help`).

### Yazılım kaygıları (`kb`) tutarlılık ve güncellik kapısı

Normal görevlerde `<proje>-concerns` bankası **salt okunurdur**; `stale` veya kodla çelişen kayıtları düzenlemeden raporla. Betik ve ajan çağrılarında `KB_NO_UPDATE_CHECK=1` kullan; yetkili ekleme, güncelleme ve silmede şu 4 kontrolü `kb` ile doğrula:

1. **Kod ve test hizası:** Önce `kb <bank> stale --json` ve `show <id> --full --json` ile kural metnini güncel kod ve testlerle karşılaştır; silinen/yeniden adlandırılan sembollerin sahipsiz atıflarını güncelle.
2. **Bağlantı, bağımlılık ve dizin bütünlüğü:** `kb <bank> missing --json`, `depends-on` ve `dependents` ile geçişli etkiyi ve kırık bağlantıları kontrol et; `index.md` kaydını senkron tut.
3. **Çelişki ve tekrar denetimi:** `kb <bank> search` ile mevcut kaygılarda kopya veya sessiz çelişki olmadığını doğrula.
4. **Yeniden üretim adımı:** Değişiklik sonrası `kb <bank> render` çalıştır ve temiz çıktı doğrula; üretilmiş `html/` dosyalarını asla elle düzenleme.
````

## Eksik araç raporlama örneği

```markdown
- **Doğrulanamayan / eksik araç:** `check-it` ortamda kurulu değil (`dev-launcher-cli status --json`).
- **Öneri:** Otomatik kurulum yapılmadı; `.check-it` doğrulama kapısını çalıştırmadan önce kullanıcı onayıyla `dev-launcher` üzerinden kurulabilir.
```
