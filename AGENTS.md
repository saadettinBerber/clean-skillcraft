# clean-skillcraft

Bu dosya, **Decorator tabanlı ve SOLID ilkeleriyle tasarlanan** `clean-skillcraft` skill deposunun mimari gerekçelerini, modüler monorepo sınırlarını, yerel araçlarını, skill üretim kurallarını, Git disiplinini ve doğrulama kapılarını tanımlar.

## Skill tasarım mimarisi (Decorator ve SOLID)

### Neden Decorator yapısı?

- **Tek kaynak, katmanlı uzmanlaşma:** Ortak kurallar tek bir çekirdek veya parçada tutulur; her yeni rol mevcut temeli kopyalamadan üzerine yalnızca kendi davranışını ekler (ör. `codebase-research` → `agents-md` → `agents-md-dev-launcher` veya `clean-code-principles` → `clean-code-formatting` → `clean-code-coding` → `<lang>-developer-green`).
- **Tek başına çalışabilir çıktılar, tek noktadan bakım:** Üretici (`cargo run --locked -- generate`) her katmanı sırayla birleştirip blok include'ları çıktı başına bir kez gömerek kendi kendine yeten `SKILL.md` dosyaları üretir; kural değiştiğinde yalnızca sahip kaynak düzenlenir ve ilgisiz skill'ler etkilenmez.
- **Kapsam izolasyonu:** Yeni bir dil (Java/Rust) veya araç ekosistemi (`dev-launcher`) eklendiğinde ortak çekirdek şişmez; uzmanlaşma kenar Decorator katmanında kalır.

### Neden SOLID ilkeleri?

Skill metinleri de yazılım bileşenleri gibi büyüdükçe tekrar, sorumluluk karmaşası ve yanlış sızıntı riski taşır. SOLID, her çekirdek, parça ve şablonun sınırını korumak için doğrudan tasarım kapısı olarak uygulanır (ayrıntılar: [skills/skill-crafting/SKILL.md](skills/skill-crafting/SKILL.md) ve [docs/skill-decorator.md](docs/skill-decorator.md)):

| İlke | `clean-skillcraft` içindeki karşılığı |
|---|---|
| **SRP** *(Tek sorumluluk)* | Her çekirdek, parça ve şablonun tek bir işi ve tek bir değişim nedeni vardır; bağımsız değişen kurallar ayrılır. |
| **OCP** *(Açık/kapalı)* | Yeni uzmanlaşma mevcut çekirdeği bozmadan Decorator katmanıyla eklenir; çekirdek yalnızca tüm tüketicileri ilgilendiren kuralda değişir. |
| **LSP** *(Yerine geçebilirlik)* | Türetilen skill, miras aldığı kapsamı, güvenlik sınırlarını ve salt okunur denetim davranışını bozmadan korur; çelişiyorsa ayrı kardeş skill olur. |
| **ISP** *(Arayüz ayrımı)* | Her rol yalnızca kendi görevine gereken kuralları alır; salt okunur inceleme/okunabilirlik rolleri uygulama/yazma rollerinden ayrı tutulur. |
| **DIP** *(Bağımlılık tersine çevirme)* | Ortak çekirdek ve parçalar dilden/ekosistemden bağımsız kalır; dil (Java, Rust) ve araç ekosistemi (`dev-launcher`) örnekleri ve bağlamaları yalnızca uç Decorator katmanlarında çözülür. |

## Belgeler ve kararlar

- Projenin karar dosyası: [docs/decision.md](docs/decision.md) (hedef dal, seçili kaynaklar ve geliştirme standartları).
- Aktif/geçmiş planlar: [docs/plans/](docs/plans).
- Proje yazılım kaygıları: [docs/concerns/](docs/concerns) (`context.md`, `integrity.md`, `testing.md`).
- Skill sorumluluk haritası: [docs/skill-review.md](docs/skill-review.md).
- Decorator mimari rehberi: [docs/skill-decorator.md](docs/skill-decorator.md).
- Kapsamlı olmayan yeni bir politika, CLI güvencesi veya ürün davranışı varsayma; belgeler ile kod çelişirse önce kullanıcıya bildir.
- **Yazılım kaygıları tutarlılığı (`docs/concerns/`):** Normal görevlerde salt okunurdur (eski kayıt veya kod çelişkisi düzenlenmeden raporlanır). Yetkili ekleme, güncelleme veya çıkarma yapıldığında 4 kontrol zorunludur: (1) güncel kod/test uyumu ve silinen/değişen sembollerde yetim kayıt kalmaması, (2) bağlantı ve bağımlılık bütünlüğü, (3) mevcut kaygılarla çelişki ve tekrar kontrolü, (4) varsa yapılandırılmış doğrulama/üretim adımının temiz geçmesi.
- **Belge ve katalog veri tutarlılığı:** Skill, parça, şablon veya CLI komutu değiştiğinde [AGENTS.md](AGENTS.md), [README.md](README.md), [docs/skill-review.md](docs/skill-review.md) ve [docs/skill-decorator.md](docs/skill-decorator.md) içindeki skill sayıları, ortak parça sahipliği ve göreli Markdown bağlantıları birlikte güncellenir ve kırık bağlantısız doğrulanır.

## Mimari, dil ve modül sınırları

- **Dil ve araç:** Rust edition `2024`, `rust-version = "1.88"` ([Cargo.toml](Cargo.toml)). Formatlama [rustfmt.toml](rustfmt.toml) ile uyumlu tutulur.
- **Modüler monorepo ayrımı:**
  - `skills/` — **yalnızca** 62 kurulabilir standalone skill (`skills/<ad>/SKILL.md`). Buraya `cores/`, `partials/` veya `templates/` koyma. `skills/codebase-research/SKILL.md` ve `skills/simple/SKILL.md` dışındaki 60 skill üretilir; elle düzenleme.
  - `skill-sources/` — skill üretim çekirdekleri (`cores/`), alanlarına ayrılmış parçalar (`partials/{clean-code,development,java,rust,writing,crafting}/`) ve şablonlar (`templates/`).
  - `sub-agent-templates/` — bağımsız alt-ajan görev şablonları (`partials/{brief-contract,development-brief,agent-prompts}.md`, `templates/{sub-agent-brief,sub-agent-brief-development}.template.md`, `examples/`).
  - `agents-md/` — bağımsız `AGENTS.md` standardı (`partials/agents-md-standard.md`, `partials/agents-md-interview.md`, `partials/local-cli-contract.md`, `templates/agents-md.template.md`, `examples/agents-md-example.md`).
  - `dev-launcher/` — bağımsız `dev-launcher` araç ekosistemi alanı (`partials/dev-launcher-tools.md`, `templates/agents-md-dev-launcher.template.md`, `examples/agents-md-dev-launcher-example.md`).
  - `src/` — Rust CLI (`generate`, `check-brief`, `install`, `update`, `ownership`, `locking`).
  - `tests/` — entegrasyon ve kontrat testleri (`cli.rs`, `check_brief.rs`, `planning.rs`, `update.rs`).
- **Üretim kuralları:** Her blok `{{include:...}}` kendi paragrafında durur; üretici aynı blok include'ı çıktı başına bir kez ekler, satır içi include'ları korur. Parçalar başka `{{include:...}}` veya `{{core}}` içeremez.
- **Hata yaklaşımı:** Bir test veya kontrol kırıldığında önce kök nedeni incele; ilgisiz kodu ve testleri gevşetme.

## Geliştirme kaynakları ve yerel araçlar

| Kaynak veya araç | Erişim / komut | Ne zaman kullanılır? |
|---|---|---|
| `clean-skillcraft` CLI | `cargo run --locked -- generate` · `generate --check` · `check-brief` · `install` · `update` | Skill üretme, güncellik denetimi, alt-ajan brief doğrulama (`0` geçerli, `1` ihlal, `2` kullanım/okuma hatası), yerel kurulum (`~/.agents/skills`) ve güncelleme |
| `coding-principles` *(Kademe 1 — ilke bankası)* | `kb principles top --json` · `search "<metin>" --json` · `show <id> --full --json` · repo: https://github.com/saadettinBerber/coding-principles | Günlük Clean Code, SOLID, adlandırma, LoD, test ve refactoring ilkelerini doğrularken ve skill kurallarını gerekçelendirirken |
| `clean-software-concerns` *(Kademe 2 — kaygı kataloğu, opsiyonel)* | `kb catalog list --json` · `show <id> --full --json` · repo: https://github.com/saadettinBerber/clean-software-concerns | Ortak yazılım kaygıları taksonomisi ve kurallarını kontrol ederken |
| `clean-code-tr` *(Kademe 3 — birincil kitap)* | `gh` / https://github.com/saadettinBerber/clean-code-tr *(Java dil ekleri için:* https://github.com/saadettinBerber/effective-java-tr*)* | Clean Code skill ve parça kurallarında derin gerekçe, bölüm veya sayfa doğrulaması gerektiğinde |
| `law-of-demeter` *(opsiyonel — bilinen eksiklik)* | `law-of-demeter --rust Cargo.toml --package clean-skillcraft` | Rust/Java kaynak değişikliğinde LoD/melez sınıf denetimi (`0` temiz, `1` ihlal, `2` araç/kullanım hatası, `3` eksik analiz — `3` geçiş sayılmaz; araç yoksa eksiklik olarak bildir). **Bilinen denetim boşluğu:** `Cargo.toml` yalnızca `[[bin]]` hedefi (`src/main.rs`) tanımladığı için bir `[lib]` hedefi eklenene kadar bu komut `2` çıkış koduyla başarısız olur (`package clean-skillcraft must have one normal library target`) |

- *`kb` notu:* Kayıtlı banka adını ortamda doğrula (ör. bu makinede `principles` ve `catalog`; banka adı uydurma). Bankalar varsayılan salt okunurdur; betik ve ajan çağrılarında `KB_NO_UPDATE_CHECK=1` kullan.

## Skill akışı

| Aşama | Skill | Ne yapar? |
|---|---|---|
| Skill ekleme, revizyon, inceleme | `skill-crafting` | İsim, sorumluluk sınırı, Decorator katmanı ve üretici doğrulaması |
| `AGENTS.md` düzenleme / denetim | `agents-md` | Kök ve alt modül `AGENTS.md` rehberlerini kanıta dayalı oluşturur/günceller (3 gruplu görüşme ve çalıştırılabilir mimari kısıtlarla) veya salt okunur denetler |
| `dev-launcher` tabanlı `AGENTS.md` düzenleme / denetim | `agents-md-dev-launcher` | `agents-md` kurallarını `dev-launcher` araç ekosistemi, `PATH`/`kb` doğrulaması ve Grup 2 profiliyle genişleterek kök ve alt modül `AGENTS.md` dosyalarını oluşturur, günceller veya salt okunur denetler |
| Karar dosyası | `decision` | `docs/decision.md` oluşturur, günceller veya doğrular |
| Plan ve brief biçimlendirme | `plan-formatter` | Onaylanmış serbest biçimli planı ve geliştirici/refactor brief’lerini şablonlara dönüştürür |
| Alt-ajan brief yazımı | `sub-agent-brief` / `sub-agent-brief-development` | Genel amaçlı veya geliştirme/refactor odaklı alt-ajan görev metnini ortak brief sözleşmesiyle hazırlar |
| CLI değişikliği (`src/`) | `rust-*` ailesi | `rust-planner` (serbest plan → onay → `plan-formatter`), `rust-developer-red`, `rust-developer-green`, `rust-developer`, `rust-refactoring` |
| İnsan-tetiklemeli kısa yollar | `confirm-understanding`, `verify-and-ship`, `clean-code-cited-review`, `review-recent-work`, `swarm-dispatch`, `audit-concerns`, `ask-ss` | Yalnızca kullanıcı açıkça çağırdığında çalışır (`disable-model-invocation: true` + `agents/openai.yaml` içinde `allow_implicit_invocation: false`): hizalama onayı, doğrulayıp gönderme, kaynaklı Clean Code eleştirisi, son iş incelemesi, paralel swarm dağıtımı, salt okunur kaygı denetimi ve canlı `clean-skillcraft` skill seçici |
| Odaklı Clean Code denetimleri (`<konu>-clean`) | `first-clean`, `constraints-clean`, `solid-clean`, `demeter-clean`, `errors-clean`, `smells-clean`, `concurrency-clean`, `naming-clean`, `decision-clean` | Yalnızca kullanıcı açıkça çağırdığında çalışır (`disable-model-invocation: true` + `agents/openai.yaml` içinde `allow_implicit_invocation: false`): `clean-code-cited-review` tabanlı, tek konuya odaklı, doğrulanmış birincil kaynak alıntılı ve salt okunur Clean Code denetimleri |

- Alt-ajan istemleri, takipler ve devir mesajları İngilizce; kullanıcı iletişimi ve proje belgeleri Türkçedir.
- `disable-model-invocation: true` taşıyan her skill (toplam 18: `java-next-step`, `rust-next-step`, 7 insan-tetiklemeli kısa yol ve 9 `<konu>-clean` odaklı denetim skill'i) boş olmayan UTF-8 `skills/<ad>/agents/openai.yaml` dosyası gerektirir.

## Geliştirme süreci, Git disiplini ve doğrulama

- **Commit biçimi:** Atomik Conventional Commits (`type(scope): açıklama`; en çok 72 karakter, sonda nokta yok — commit hook aktif). Commit öncesi `git diff --cached` ve `git var GIT_AUTHOR_IDENT` / `GIT_COMMITTER_IDENT` değerlerini kontrol et; kimliği ajan adına çevirme.
- **Push ve yerelde bırakmama:** Doğrulanan her değişiklikten sonra yerelde bekleyen değişiklik veya push edilmemiş commit bırakma; atomik commit oluşturup mutlaka `origin/main` dalına push et (zorla push yasak). Push sonrası `git ls-remote` çıktısını `git rev-parse HEAD` ile karşılaştır; skill değişikliğinde `cargo run --locked -- install` ile `~/.agents/skills` senkronunu yap.
- **Doğrulama komutları:**

```bash
cargo run --locked -- generate --check
cargo fmt --all -- --check
cargo check --locked --all-targets
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --test planning --test cli --test check_brief --test update
cargo test --locked --bin clean-skillcraft
```

- *Ortam notu:* `retiring_one_hundred_support_files_works_with_64_open_files` testi `ulimit -n 64` kullanır; kabukta miras alınan açık dosya tanıtıcısı sayısı 64'ü aşıyorsa temiz FD'lerle çalıştır (ör. `python3 -c 'import subprocess, sys; sys.exit(subprocess.call(["cargo", "test", "--locked", "--bin", "clean-skillcraft"], close_fds=True))'`).
- Yeni skill veya paketleme değişikliğinde ek olarak geçici dizine `cargo run --locked -- install --skills-dir <tmp>` ile kurulum ve `.clean-skillcraft-source.json` makbuzlarını doğrula.

## Üretilen skill haritası

Skill oluştururken, revize ederken veya incelerken adın görevi neden anlattığını ve Decorator katmanının çekirdeğe ne eklediğini açıkla. Doğrudan kaynak skill'ler `skills/codebase-research/SKILL.md` ve `skills/simple/SKILL.md`'dir; kalan 60 skill aşağıdan üretilir (`java-*` ve simetrik `rust-*` ikizleri `<lang>` olarak gösterilir).

| Çekirdek / Taban | Şablon / Ek katmanlar | Üretilen skill(ler) |
|---|---|---|
| `simple` | `readable.template.md` → `basic-make-notes.template.md` | `readable`, `basic-make-notes` |
| `simple` | `turkish-writing.template.md`, `markdown-page.template.md` | `turkish-writing`, `markdown-page` |
| `markdown-page` | + `turkish-writing.template.md` → `generate-markdown.template.md` | `generate-markdown` |
| `generate-markdown` / `simple` | + `skill-sources/partials/writing/markdown-review.md` | `generate-markdown-with-review`, `visual-verification` |
| `generate-markdown-with-review` / `simple` | + `skill-sources/partials/writing/notes-review.md` | `verified-notes`, `verified-notes-reviewer` |
| `skill-sources/cores/skill-design.md` | `skill-crafting.template.md` + `crafting/skill-verification.md` | `skill-crafting` |
| `skill-sources/cores/decision-management.md` | `decision.template.md` | `decision` |
| `skill-sources/cores/plan-formatting.md` | `plan-formatter.template.md` + `document-style`, `decision-format`, `plan-templates`, `sub-agent-templates/partials/{brief-contract,development-brief,agent-prompts}` | `plan-formatter` |
| `skill-sources/cores/sub-agent-brief.md` | `sub-agent-templates/templates/sub-agent-brief.template.md` + `sub-agent-templates/partials/brief-contract` | `sub-agent-brief` |
| `skill-sources/cores/sub-agent-brief.md` | `sub-agent-templates/templates/sub-agent-brief-development.template.md` + `sub-agent-templates/partials/{brief-contract,development-brief,agent-prompts}` | `sub-agent-brief-development` |
| `codebase-research` | `development-setup.template.md` | `development-setup` |
| `codebase-research` | `thinking-before-coding.template.md` + `architectural-constraints` | `thinking-before-coding` |
| `codebase-research` | `agents-md/templates/agents-md.template.md` + `agents-md/partials/*`, `law-of-demeter`, `architectural-constraints`, `document-style`, `sources` | `agents-md` |
| `agents-md` | `dev-launcher/templates/agents-md-dev-launcher.template.md` + `dev-launcher/partials/dev-launcher-tools.md` | `agents-md-dev-launcher` |
| `skill-sources/cores/clean-code-principles.md` | `clean-code-principles.template.md` + `solid`, `design-principles`, `dependency-boundaries`, `architectural-constraints`, `lifecycle` → `clean-code-formatting.template.md` | `clean-code-principles` → `clean-code-formatting` |
| `clean-code-formatting` | İlgili tekil şablonlar (`test-readability`, `tests`, `coding`, `production-refactoring`, `test-refactoring`, `refactoring`) | `clean-code-test-readability`, `clean-code-tests`, `clean-code-coding`, `clean-code-production-refactoring`, `clean-code-test-refactoring`, `clean-code-refactoring` |
| `thinking-before-coding` | `<lang>-thinking-before-coding.template.md` → `<lang>-planner.template.md` | `<lang>-thinking-before-coding`, `<lang>-planner` |
| `clean-code-refactoring` | `<lang>-refactoring.template.md` + `<lang>-boundary-tests`, `<lang>-architectural-constraints` | `<lang>-refactoring` |
| `clean-code-formatting` | + `tests`, `coding`, `production-refactoring`, `test-refactoring`, `refactoring` şablonları + `<lang>-boundary-tests`, `<lang>-architectural-constraints` | `<lang>-developer` |
| `clean-code-tests` / `clean-code-coding` | `<lang>-developer-red.template.md` + `<lang>-boundary-tests` / `<lang>-developer-green.template.md` + `<lang>-architectural-constraints` | `<lang>-developer-red`, `<lang>-developer-green` |
| `skill-sources/cores/<rol>.md` | `<lang>-<rol>.template.md` (orchestrator: + `sub-agent-templates/partials/brief-contract`) | `<lang>-plan-review`, `<lang>-orchestrator`, `<lang>-next-step` |
| `simple` | `confirm-understanding.template.md` *(insan-tetiklemeli)* | `confirm-understanding` |
| `skill-sources/cores/verify-and-ship.md` | `verify-and-ship.template.md` + `verification`, `closure` *(insan-tetiklemeli)* | `verify-and-ship` |
| `skill-sources/cores/clean-code-principles.md` | `clean-code-cited-review.template.md` + `sources` *(insan-tetiklemeli)* | `clean-code-cited-review` |
| `codebase-research` | `review-recent-work.template.md` + `verification` *(insan-tetiklemeli)* | `review-recent-work` |
| `skill-sources/cores/swarm-dispatch.md` | `swarm-dispatch.template.md` + `sub-agent-templates/partials/brief-contract` *(insan-tetiklemeli)* | `swarm-dispatch` |
| `codebase-research` | `audit-concerns.template.md` + `sources` *(insan-tetiklemeli)* | `audit-concerns` |
| `skill-sources/cores/ask-ss.md` | `ask-ss.template.md` *(insan-tetiklemeli)* | `ask-ss` |
| `clean-code-cited-review` | `first-clean.template.md` + `first` *(insan-tetiklemeli)* | `first-clean` |
| `clean-code-cited-review` | `constraints-clean.template.md` + `architectural-constraints` *(insan-tetiklemeli)* | `constraints-clean` |
| `clean-code-cited-review` | `solid-clean.template.md` + `solid` *(insan-tetiklemeli)* | `solid-clean` |
| `clean-code-cited-review` | `demeter-clean.template.md` + `law-of-demeter`, `objects-and-data` *(insan-tetiklemeli)* | `demeter-clean` |
| `clean-code-cited-review` | `errors-clean.template.md` + `error-handling`, `null-safety` *(insan-tetiklemeli)* | `errors-clean` |
| `clean-code-cited-review` | `smells-clean.template.md` + `code-smells`, `complexity` *(insan-tetiklemeli)* | `smells-clean` |
| `clean-code-cited-review` | `concurrency-clean.template.md` + `concurrency`, `lifecycle` *(insan-tetiklemeli)* | `concurrency-clean` |
| `clean-code-cited-review` | `naming-clean.template.md` *(ek parça yok; Ch. 2–3 odak, insan-tetiklemeli)* | `naming-clean` |
| `clean-code-cited-review` | `decision-clean.template.md` *(ek parça yok; iki yönlü gerekçeli karar açıklaması, insan-tetiklemeli)* | `decision-clean` |

### Ortak parça sahipliği

| Alan / Konum | Sorumluluk ve tüketiciler |
|---|---|
| `sub-agent-templates/partials/` | `brief-contract.md` (`sub-agent-brief`, `sub-agent-brief-development`, `plan-formatter`, `<lang>-orchestrator`, `swarm-dispatch`); `development-brief.md`, `agent-prompts.md` (`sub-agent-brief-development`, `plan-formatter`, `<lang>-orchestrator`) |
| `agents-md/partials/` | `agents-md-standard.md`, `agents-md-interview.md`, `local-cli-contract.md` (`agents-md`, `agents-md-dev-launcher` tarafından miras alınır) |
| `dev-launcher/partials/` | `dev-launcher-tools.md` (`agents-md-dev-launcher`) |
| `skill-sources/partials/development/` | `decision-format`, `development-standards`, `planner`, `plan-templates`, `resource-guidance`, `workflow`, `sources` (`clean-code-cited-review` ve 9 `<konu>-clean` türevi, `audit-concerns` dahil), `verification` (`verify-and-ship`, `review-recent-work` dahil), `developer-{scope,red,green,sequential}`, `closure` (`verify-and-ship` dahil), `progress`, `plan-free-reading`, `research`, `refactoring`, `document-style` |
| `skill-sources/partials/clean-code/` | `solid` (`clean-code-principles` ve türevleri, `solid-clean`); `objects-and-data` (kodlama, `demeter-clean`); `null-safety`, `error-handling` (kodlama, `errors-clean`); `concurrency` (kodlama, `concurrency-clean`); `lifecycle` (`clean-code-principles` ve türevleri, `concurrency-clean`); `design-tests` (test yazma); `code-smells`, `complexity` (üretim refactor, `smells-clean`); `first` (test yazma, test refactor, `first-clean`); `refactor-common`, `refactor-checklist`, `test-refactor-checklist` (refactor); `law-of-demeter` (`agents-md` ve ondan türeyen `agents-md-dev-launcher`, Green geliştiricileri, sıralı geliştiriciler, `<lang>-refactoring`, `demeter-clean`; Red-only hariç); `architectural-constraints` (dilden bağımsız çekirdek — kurallar hafızada değil kod tabanında yaşar: derleme zamanı yapı/kapsamlılık G27, otomatik mimari sınır ve birlikte değişiklik/parite testleri Ch. 8, deterministik statik kapılar, erken kısıt ekleme ve açık boşluklar; `clean-code-principles` ve türevleri, `thinking-before-coding` ve türevleri `<lang>-thinking-before-coding`, `<lang>-planner`, `agents-md` ve ondan türeyen `agents-md-dev-launcher`, `constraints-clean`) |
| `skill-sources/partials/java/` | `java-architectural-constraints.md` (derleme zamanı kapsamlılık: Java 21+ `sealed` + `default`-suz pattern-matching `switch`, Java 17–20 notu, `package-private` görünürlük ve statik kapılar: `law-of-demeter`, Checkstyle, Error Prone; `java-developer-green`, `java-developer`, `java-refactoring`; Red-only hariç); `java-boundary-tests.md` (Java 11+ / JUnit 5 ArchUnit mimari sınır testleri ve birlikte değişiklik/parite testleri; `java-developer-red`, `java-developer`, `java-refactoring`); diğer Java aile parçaları (`java-family.md`, `java-references.md`, `java-test-example.md`, `java-refactoring.md`) |
| `skill-sources/partials/rust/` | `rust-architectural-constraints.md` (derleme zamanı kapsamlılık: `enum` + wildcard-suz `match`, private/`pub(crate)` görünürlük, `cargo tree` ve statik kapılar: `law-of-demeter`; `rust-developer-green`, `rust-developer`, `rust-refactoring`; Red-only hariç); `rust-boundary-tests.md` (`tests/architecture_boundaries.rs`, `tests/domain_language.rs` entegrasyon sınır testleri, birlikte değişiklik/parite testleri ve `cargo tree`; `rust-developer-red`, `rust-developer`, `rust-refactoring`); diğer Rust aile parçaları (`rust-family.md`, `rust-references.md`, `rust-test-example.md`, `rust-refactoring.md`) |
| Karar dosyası kuralı | Skill'ler projenin karar dosyasını rolüyle anar; yalnızca belirtilmeyen yeni dosyalar için `docs/decision.md` varsayılır |
