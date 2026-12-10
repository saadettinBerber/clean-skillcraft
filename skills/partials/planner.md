## Plan, then stop

---

**This skill researches, writes the plan files and stops.**

- Write no production or test code. Development starts only when the user invokes it.
- Before stopping, run the **plan review** on the plan. Show its findings with the plan and apply the ones the user accepts.
- End with the file paths and the open questions that block an item.

## Plan files

---

**Write four kinds of Markdown file in Turkish, in the findings style above.**

| File | Holds |
|---|---|
| `docs/decision.md` | Open work items, acceptance criteria and order |
| `docs/plans/research.md` | The findings above |
| `docs/plans/D<n>.md` | One work item: test boundary, small journeys, finish |
| `docs/plans/sub-agent/D<n>-Y<m>.md` | One journey's self-contained prompt for the agent that develops it |
| `docs/plans/sub-agent/D<n>-R.md`, `S<k>-R.md` | The prompt for a refactor the standard puts at an item's or a group's end |
| `docs/plans/sub-agent/D<n>-<k>.md` | One slice's prompt for an item without a plan file |

- **Place:** Always under the project's `docs/`; create it when missing. When the project keeps a `decision.md` elsewhere, ask before moving it.
- **Existing plan:** Update it, and rewrite the prompts the change touches. Never renumber or reuse a `D` id.
- **Terms:** A term that needs a definition goes in a `:::terms` block and also appears in the text.
- **Check:** When `notion-page` is installed, convert each file except the prompts into a temporary directory and fix every warning. Keep no HTML.

## docs/decision.md

---

**Ask the user whether the project has its own decision guide; follow it when it does, else the rules below.**

- **Rows:** `**D<n>:**` the behavior and its acceptance criterion in one sentence, then `[Plan](plans/D<n>.md)`.
- **Order:** Items that change the same file run in sequence. Items with separate files and met prerequisites may run in parallel, each in its own worktree. Say why under the table.
- **Decisions:** The user makes each choice in the `Kararlar` table; ask before writing the plan and never choose for the user.
  - `Ajan dağılımı`: `iş başına`, one agent runs an item's journeys in order, or `yolculuk başına`, a new agent for each journey.
- **Standards:** `Standartlar` holds three tables; a symbol names one row across all of them. In `Geliştirme` the user defines each standard and picks one per item in the `Standart` column; a journey that differs goes in the same cell, as `T; Y3: H`. Offer the project's existing standards first; never define or pick one for the user.
  - `Simge`: a short name the user picks.
  - `Yolculuk`: a symbol from `Yolculuk biçimleri`.
  - `Refactor`: `her yolculukta`; `iş sonunda`, once after the item's last journey; or `grup sonunda`, once after every item of the item's group in the order table is merged.
  - `Denetim`: `green'de`, the **change check** also runs before each green commit, or `refactor'da`, it runs only with the refactor.
  - `Belgesiz okuma`: when an agent that has not seen the plan reads the behavior from the tests and code: `her yolculukta`, `iş sonunda`, `grup sonunda` or `bütün iş bitince`.
  - `Ek kural`: the project's own rules for these items, such as a review by a different model before merge.
- **Journey formats:** `Yolculuk biçimleri` says how much one journey covers and which of its parts the plan writes. It starts from the default rows `Tam`, `Kısa` and `Az` in the template; the user changes them or adds rows.
- **Without a plan file:** When the format's `Plan` is `yok`, the item gets no `D<n>.md` and no journey prompts. Its `decision.md` row holds one acceptance sentence the user can check; the main agent writes each slice's prompt from the slice template just before sending it.
- **Agent prompts:** `Ajan istemleri` starts from the default table under "Brief an agent"; show it to the user and write their changes.
- **Changes:** The user may change a standard or an item's choice at any time; rewrite the plan files and prompts it touches before the next journey starts.
- **Clash:** A reading never comes before the refactor of the code it reads. When `Belgesiz okuma` would, ask the user which choice to change.
- **Finish:** A finished item's rows, its plan file and its prompts are deleted after the refactor and the reading that cover it; its tests explain the behavior from then on.

````markdown
---
title: "<Konu>: açık işler"
ikon: 🗂️
ozet: <Konu> işlerinin kabul koşulları ve çalışma sırası.
---

**Yalnız açık işleri, kabul koşullarını ve çalışma sırasını izle.**

Hedef: `<repo>` deposundaki `<dal>` dalı. Yollar depo köküne göredir. Bulgu: [plans/research.md](plans/research.md).

<details>
<summary>Kararlar</summary>

| Karar | Seçim |
|---|---|
| Ajan dağılımı | `<iş başına / yolculuk başına>` |

</details>

<details>
<summary>Standartlar</summary>

<details>
<summary>Geliştirme</summary>

| Simge | Yolculuk | Refactor | Denetim | Belgesiz okuma | Ek kural |
|---|---|---|---|---|---|
| `<simge>` | `<Yolculuk biçimleri'nden simge>` | `<her yolculukta / iş sonunda / grup sonunda>` | `<green'de / refactor'da>` | `<her yolculukta / iş sonunda / grup sonunda / bütün iş bitince>` | `<yoksa —>` |

</details>

<details>
<summary>Yolculuk biçimleri</summary>

| Simge | Plan | Boy | Red | Green | Ölçütler | Atıf |
|---|---|---|---|---|---|---|
| Tam | `D<n>.md` | Tek davranış | Test adı, kurulum, beklenen, kırılma nedeni, kural | En küçük değişiklik, eklenmeyecek, ikinci kitap, log | Red, Green, Değişken, Fonksiyon, Tür, Mantık, Log, Denetim | Her satırda sayfa |
| Kısa | `D<n>.md` | İlgili davranışlar birlikte | Test adı, beklenen | Tek cümle | Red, Green, Denetim | Yok |
| Az | Yok | Denenebilen bir davranış; boyu ajan seçer | Davranışı sınayan test; kırıldığı görülür | Testi geçiren kod | Kabul cümlesi, Denetim | Yok |

</details>

<details>
<summary>Ajan istemleri</summary>

| Ajan | İstem ne taşır | Ajan neyi okur | Rapor |
|---|---|---|---|
| `<ajan>` | <...> | <...> | <...> |

</details>

</details>

<details>
<summary>Yapılacak işler</summary>

| Ne yapılacak? | Standart | Yapıldı mı? |
|---|---|---|
| **D1:** <davranış; kabul koşulu>. [Plan](plans/D1.md) | `<simge; farklı yolculuk varsa Y<m>: <simge>>` | Yapılmadı |

</details>

<details>
<summary>Çalışma sırası ve paralel işler</summary>

| Sıra / grup | İş | Ön koşul | Dal / worktree | Dosya sahipliği |
|---|---|---|---|---|
| 1 — <hazırlık / sıralı / paralel> | D1 | Yok | `<dal>` → `.` | `<dosya>` |

<Sıranın ya da paralelliğin nedeni.>

</details>

Tamamlanan işin satırı iki tablodan, plan dosyası ve istemleri `plans/` klasöründen, onu kapsayan refactor ve belgesiz okumadan sonra silinir. Davranışı artık testler anlatır.
````

## docs/plans/D<n>.md

---

**Each item's plan has a test boundary, small journeys and a finish.**

- **Test boundary:** The public interface the tests drive. What it catches, what it leaves to other tests and which existing test to copy.
- **Small journey:** As much behavior as its format's `Boy` says, completed with red → green → refactor. Order journeys so each builds on the last.
- **Format:** The bullets and template below show every part. Write only the parts the journey's format lists in `Red`, `Green`, `Ölçütler` and `Atıf`; drop the rest.
- **Red:** The test in the family's form (its name says the behavior), setup, expected result, why it fails today and the Clean Code TR rule.
  - A test that may pass at once still locks a boundary; say so instead of inventing a failure.
- **Green:** The smallest change, what not to add yet and the second book's items that guide it.
- **Log:** When the behavior must leave a log, name the event, its level by the project's convention, its fields and the test that checks it. Otherwise write no log line.
- **Refactor:** The full checklist belongs to the **refactoring skill**; the criteria table lists only what this journey is likely to raise.
  - With `iş sonunda` or `grup sonunda`, a journey ends at green and its table keeps only the Red and Green rows, and the Denetim row when `Denetim` is `green'de`. The other rows go to the item's `Refactor` section after the journeys; a group refactor checks with `--class --since <group base>` and runs the item's finish checks too.
- **Criteria:** Each journey ends with a table of what proves it done, one row per criterion with its evidence and a box the developer ticks: red fails for the planned reason, green adds nothing a later journey needs, the refactor items at variable, function, type, logic and logging level with their rule, and the **change check**.
- **Logic:** Every refactor checks that the rule is still decided in one place and agrees with its tests and concern node.
- **Return:** If refactor broke a test, fix or revert and go back to green. If it needs new behavior, open a new journey that starts with red.
- **Finish:** The item's tests and the dependents' tests pass, the **change check** with `--class --since <branch base>` and the **final check** are clean, the concern node is updated and `kb <bank> render` is clean.
- **Family names:** Write the family's real command, skill and test forms in the plan, not the role names.

````markdown
---
title: "D<n>: <davranış>"
ikon: 🧭
ozet: <Davranış ve kabul koşulu, tek cümle.>
---

**<Davranış ve kabul koşulu, tek cümle.>**

[Açık işler](../decision.md) · [Bulgu](research.md) · Ön koşul: <D... / Yok> · Kaygı: `<bank>` › `<node-id>` · Standart: `<simge>`

## Test sınırı

---

**Test sınırı `<tür.metot>`; davranış bu arayüz üzerinden sınanır.**

- **Yakalar:** <...>
- **Yakalamaz:** <...; hangi testlerde kalır?>
- **Örnek alınacak test:** <...>

## Küçük yolculuklar

---

**Her küçük yolculuk standardın dediği kadar davranışı red → green → refactor ile tamamlar; refactor işin ya da grubun sonundaysa yolculuk green'de biter.**

### Y1 · <davranış>

**Red:** `<test>`

- **Test adı:** <ailenin test biçiminde davranış cümlesi>
- **Kurulum:** <...>
- **Beklenen:** <...>
- **Kırılma nedeni:** <bugün neden kırılır?>
- **Kural:** [<kural>, s.N](<bağlantı>)

**Green:** <en küçük değişiklik; neyi eklemeyiz?>

- [<ikinci kitaptaki madde>, s.N](<bağlantı>): <bu yolculuktaki karşılığı>
- **Log:** <olay, seviye, alanlar ve testi; log gerekmiyorsa bu satır yazılmaz>

**Refactor:** <`her yolculukta` ise: `<refactoring skill'i>` checklist'inin tamamı uygulanır; bu yolculukta göze çarpabilecekler ölçütlerdedir. Değilse: Refactor bölümünde.>

**Ölçütler:**

| Ölçüt | Kanıt | Tamam |
|---|---|---|
| **Red:** `<test>`, <kırılma nedeni> ile kırılıyor | Red commit'indeki test çıktısı | [ ] |
| **Green:** Test geçiyor; <neyi eklemeyiz> eklenmedi | Test çıktısı, green commit'inin farkı | [ ] |
| **Değişken:** <...> [kural, s.N](<bağlantı>) | <bakılacak yer> | [ ] |
| **Fonksiyon:** <...> [kural, s.N](<bağlantı>) | <bakılacak yer> | [ ] |
| **Tür:** <tarif ve tek kaygı düğümü korunuyor mu; alan-metot tablosunda ayrılmak isteyen grup var mı?> [kural, s.N](<bağlantı>) | `research.md`'deki tarif, alan-metot tablosu | [ ] |
| **Mantık:** <kural tek yerde mi; testler ve kaygı düğümüyle aynı şeyi mi söylüyor?> [kural, s.N](<bağlantı>) | <kuralın yeri> | [ ] |
| **Log:** <seviye, içerik, gizli veri, enjeksiyon> [kaynak](<bağlantı>) | <log testi> | [ ] |
| **Denetim:** Her uyarı düzeltildi ya da gerekçesi yazıldı | `<değişiklik denetimi> --since <red commit>~1` çıktısı | [ ] |

**Dönüş:**

- Refactor testleri kırmadıysa Y2'ye geç.
- Bir test kırıldıysa değişikliği düzelt ya da geri al; green'e dön.
- Refactor yeni bir davranış gerektirdiyse yeni yolculuk aç; red ile başla.

## Refactor

---

**<Yalnız standardın Refactor'ı `iş sonunda` ya da `grup sonunda` ise yazılır.> `<refactoring skill'i>` checklist'inin tamamı <işin bütün yolculuklarına / S<k> grubunun bütün işlerine> uygulanır; göze çarpabilecekler ölçütlerdedir.**

**Ölçütler:**

| Ölçüt | Kanıt | Tamam |
|---|---|---|
| **Değişken, Fonksiyon, Tür, Mantık, Log:** <yolculuk tablosundaki gibi, her biri ayrı satır, bütün yolculuklar için> | <bakılacak yer> | [ ] |
| **Denetim:** Her uyarı düzeltildi ya da gerekçesi yazıldı | `<değişiklik denetimi> --since <ilk red commit>~1` çıktısı; grup sonundaysa `--class --since <grubun başladığı commit>` | [ ] |

**Dönüş:** Bir test kırıldıysa değişikliği düzelt ya da geri al. Yeni davranış gerektiyse yeni yolculuk aç; red ile başla.

## Bitiş

---

**D<n>, testler davranışı anlattığında ve son kontroller geçtiğinde biter.**

- [ ] Yolculukların testleri geçiyor; etkilenen düğümlerin testleri de koşuldu.
- [ ] Kural tek yerde karar veriyor; kod, testler ve kaygı düğümü aynı şeyi söylüyor.
- [ ] Değişen her tür tek iş yapıyor: 25 kelimelik tarifi tutuyor, tek kaygı düğümüne hizmet ediyor.
- [ ] `<değişiklik denetimi> --class --since <dalın ayrıldığı commit>` temiz.
- [ ] `<son denetim>` temiz.
- [ ] Belgesiz okuma standardın dediği zamanda yapıldı; bulduğu eksikler kapandı.
- [ ] `<node-id>` düğümü güncellendi; `kb <bank> render` uyarı vermiyor.
- [ ] Refactor standardın dediği yerde yapıldı; ölçütleri işaretli.
- [ ] D<n>'in satırları `decision.md`'den, bu dosya ve istemleri `plans/` klasöründen silindi.

:::terms
- **Test sınırı:** Davranışın gözlendiği açık arayüz. Test bu arayüzün içine girmez.
- **Küçük yolculuk:** Standardın dediği kadar davranışı red, green ve refactor ile tamamlayan adım.
- **Standart:** `decision.md`'de kullanıcının tanımladığı yolculuk biçimi, refactor zamanı, denetim yeri ve ek kurallar.
:::
````

## docs/plans/sub-agent/D<n>-Y<m>.md

---

**Each journey gets a self-contained prompt; the agent that gets it opens no plan file.**

- **Holds:** The whole journey (red, green, criteria table and return), the item's test boundary section, the `Değişen türler` rows of the types the journey touches and the standard's `Ek kural` rules the agent must follow, all copied from `D<n>.md`, `research.md` and `decision.md`. Nothing the agent needs is left to read elsewhere.
- **Refactor prompt:** With `iş sonunda`, `D<n>-R.md` holds the item's `Refactor` section instead of a journey. With `grup sonunda`, `S<k>-R.md` (k: the group's number in the order table) holds every group item's `Refactor` section, test boundary and touched types. Its first line starts the **refactoring skill**: `/<refactoring skill> D<n> · Refactor` or `/<refactoring skill> S<k> · Refactor`.
- **Copy:** Word for word, except that the journey's `Dönüş` names the report instead of the next journey.
- **First line:** The **developer** as a slash command, `/<developer> D<n> · Y<m>: <davranış>`, with the family's real skill name. A DSH session receives the file with `dshctl send <id> - < <prompt>.md`.
- **Limits:** The prompt forbids opening `docs/plans/`, `docs/decision.md` and the concerns bank, and lets the agent read in the code only the files it lists and the types they use directly.
- **Source:** The prompts come from the same source as the plan: write them in the same pass, and rewrite every prompt a plan change touches, so the plan stays the single source of truth. A prompt that differs from its plan is wrong.
- **Boxes:** The agent reports each criteria row with its evidence and ticks nothing; the main agent verifies the report and ticks the boxes in the plan file.
- **Form:** Plain Markdown without front matter; the family's real skill and command names.
- **Use:** The **orchestrator** hands it to the agent `Ajan dağılımı` names.

````markdown
/<geliştirici skill'i> D<n> · Y<m>: <davranış>

**Yalnız bu yolculuğu yap, sonra rapor ver; sonraki yolculuğa geçme. Gereken her şey bu istemde: plan dosyalarını (`docs/plans/`, `docs/decision.md`) ve kaygı bankasını açma; kodda yalnız aşağıdaki dosyaları ve onların doğrudan kullandığı türleri oku.**

- **Yer:** `<worktree>`, `<dal>` dalı; push yok.
- **Dosyalar:** `<dosyalar ve klasörler>`.
- **Adımlar:** Red, green ve refactor ayrı commit'lenir; `<değişiklik denetimi> --since <red commit>~1` <`Denetim` green'deyse green commit'inden önce ve refactor'dan sonra, değilse yalnız refactor'dan sonra> her uyarı düzeltilerek ya da gerekçesi yazılarak geçilir.
- **Bitti:** Ölçüt tablosunun her satırı tutuyor; `<test komutu>` geçiyor.
- **Rapor:** Ölçüt tablosunun her satırı kanıtıyla, commit'ler, kalanlar. Kutuları işaretleme; ana ajan raporu doğrulayıp plan dosyasında işaretler.

## Test sınırı

<D<n>.md'deki "Test sınırı" bölümünün içeriği>

## Yolculuk

<D<n>.md'deki Y<m> bölümü: başlık, Red, Green, Refactor, Ölçütler, Dönüş>

## Ek kural

<Standardın bu ajanı ilgilendiren ek kuralları; yoksa bu bölüm yazılmaz>

## Değişen türler

<research.md'deki "Değişen türler" tablosunun başlığı ve bu yolculuğun dokunduğu türlerin satırları>
````

**Slice prompt:** For an item whose format has no plan file. The main agent fills it from the acceptance sentence, what it already knows and what earlier slices added, commits it, then sends it.

````markdown
/<geliştirici skill'i> D<n> · dilim <k>: <davranış>

**Yalnız bu dilimi yap, sonra rapor ver. Plan dosyası yok; gereken her şey bu istemde.**

- **Kabul:** <kullanıcının deneyebileceği tek cümle; `decision.md`'deki D<n> satırından>
- **Bilinenler:** <dosyalar ve türler, kuralın ayrıntıları, düzeltmeyse nedeni, önceki dilimlerin eklediği>
- **Kapsam dışı:** <bu dilimin yapmayacağı; sonraki dilimlere kalan>
- **Red:** <testlerin yeri: kabulü gösteren test ve her kuralın birim testi>
- **Adımlar:** Red ve green ayrı commit'lenir; <`Denetim` green'deyse green commit'inden önce `<değişiklik denetimi> --since <red commit>~1`>.
- **Ek kural:** <standardın bu ajanı ilgilendiren kuralları>
- **Rapor:** Kabulün kanıtı (red ve green çıktısı), denetim uyarıları gerekçesiyle, commit'ler.
````

## References

---

**Cite these pages; check the page before citing anything else.**

Links follow `https://github.com/saadettinBerber/clean-code-tr/blob/main/data/pages/page-N.js`.

| Level | Clean Code TR |
|---|---|
| Test | One assert s.130, one concept s.131, F.I.R.S.T. s.132, T1–T4 s.313, T5–T9 boundaries s.314 |
| Variable | N1 descriptive names s.309, N4 unambiguous names s.312 |
| Function | F1–F4 arguments s.288, G30 one thing s.302, G33 boundary conditions s.304, G34 one level of abstraction s.304 |
| Type | Single responsibility s.138, cohesion s.140 |
| Logging | Error information s.107, log library behind a boundary s.116–118, cross-cutting concern s.160 |
| Logic | G2 obvious behavior s.288, G3 boundaries s.289, G5 duplication s.289, G11 inconsistency s.292, G17 misplaced responsibility s.295, G22 logical dependencies s.298, G26 be precise s.301 |

Logging rules beyond the books come from the [OWASP Logging Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html). The second book's pages follow in its own table.
