# Ürün arama sonuçlarını sıralama

**Hedef dal** `main`

**Geliştirme dili** Rust

## Kaynaklar

| Kaynak | Erişim | Konum |
|---|---|---|
| Kodlama ilkeleri | KB | `coding-principles` |
| Yazılım kaygıları | Markdown | `docs/CONCERNS.md#sıralama` |
| Rust ilkeleri | KB | `rust-principles` |

## Geliştirme standartları

| Karar | Seçim |
|---|---|
| Yolculuk biçimi | Kısa |
| Geliştirme modeli | Ardışık Red ve Green |
| Ajan kullanımı | Bağlam sınırına kadar aynı ajan |
| Bağlam sınırı | %75 |
| Çalışma düzeni | Paralel worktree |
| Çatışma çözümü | Orkestratör çözer |
| Refactoring | Çalışma sırasındaki R1 ve R2 adımlarında |
| Green denetimi | Etkilenen testler ve `rust-check --since <Red öncesi commit>` |
| Refactor denetimi | Kapsamdaki testler ve `rust-check --class --since <ortak taban>` |
| Başarı ölçütü | Testler geçer, denetim hatasız biter, uyarılar giderilir veya gerekçelendirilir. |
| Belgesiz okuma | Her grubun refactor adımından sonra |
| Final | Karar verilmedi |
| Mutation testing | Karar verilmedi |

## Yapılacak işler

| İş | Kabul koşulu | Durum |
|---|---|---|
| `D1-saadettinBerber` — Fiyata göre sıralama | Ucuz ürün önce gelir. Fiyatlar eşitse kimlik sırası korunur. | Bekliyor |
| `D1-ayse` — Tarihe göre sıralama | Yeni ürün önce gelir. Tarihler eşitse kimlik sırası korunur. | Bekliyor |
| `D2-saadettinBerber` — Varsayılan sıralama | Sıralama seçilmediğinde mevcut sıra korunur. | Bekliyor |

## Çalışma sırası

| Sıra | İş | Worktree | Ön koşul |
|---|---|---|---|
| 1 | `D1-saadettinBerber` | `D1-saadettinBerber-price` | Onaylı ortak taban |
| 1 | `D1-ayse` | `D1-ayse-date` | Onaylı ortak taban |
| 2 | R1 — Ortak sıralama kurallarını sadeleştir | `integration` | `D1-saadettinBerber` ve `D1-ayse` birleşti |
| 3 | `D2-saadettinBerber` | `D2-saadettinBerber-default` | R1 doğrulandı |
| 4 | R2 — Varsayılan sırayı gözden geçir | `integration` | `D2-saadettinBerber` birleşti |

## Birleştirme kuralları

- Fiyat ve tarih sıralamasını geliştiren ajanlar aynı commit’ten başlar.
- Orkestratör önce `D1-saadettinBerber`, ardından `D1-ayse` dalını birleştirir.
- `src/sort/mod.rs` dosyasında çatışma çıkarsa iki kaydı ve varsayılan sırayı korur.
- Plan ve yazılım kaygıları birbiriyle çelişirse ilgili birleştirmeyi bekletip kullanıcıya sorar.
- Her birleşmede etkilenen testleri ve değişiklik denetimini çalıştırır.
