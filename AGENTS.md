# clean-skillcraft

Bu dosya, `clean-skillcraft` deposunun modüler monorepo sınırlarını, yerel araçlarını, skill üretim kurallarını, Git disiplinini ve doğrulama kapılarını tanımlar.

## Belgeler ve kararlar

- Projenin karar dosyası: [docs/decision.md](docs/decision.md) (hedef dal, seçili kaynaklar ve geliştirme standartları).
- Aktif/geçmiş planlar: [docs/plans/](docs/plans).
- Proje yazılım kaygıları: [docs/concerns/](docs/concerns) (`context.md`, `integrity.md`, `testing.md`).
- Skill sorumluluk haritası: [docs/skill-review.md](docs/skill-review.md).
- Decorator mimari rehberi: [docs/skill-decorator.md](docs/skill-decorator.md).
- Kapsamlı olmayan yeni bir politika, CLI güvencesi veya ürün davranışı varsayma; belgeler ile kod çelişirse önce kullanıcıya bildir.

## Mimari, dil ve modül sınırları

- **Dil ve araç:** Rust edition `2024`, `rust-version = "1.88"` ([Cargo.toml](Cargo.toml)). Formatlama [rustfmt.toml](rustfmt.toml) ile uyumlu tutulur.
- **Modüler monorepo ayrımı:**
  - `skills/` — **yalnızca** 42 kurulabilir standalone skill (`skills/<ad>/SKILL.md`). Buraya `cores/`, `partials/` veya `templates/` koyma. `skills/codebase-research/SKILL.md` ve `skills/simple/SKILL.md` dışındaki 40 skill üretilir; elle düzenleme.
  - `skill-sources/` — skill üretim çekirdekleri (`cores/`), alanlarına ayrılmış parçalar (`partials/{clean-code,development,java,rust,writing,crafting}/`) ve şablonlar (`templates/`).
  - `sub-agent-templates/` — bağımsız alt-ajan görev şablonları (`partials/agent-prompts.md`).
  - `agents-md/` — bağımsız `AGENTS.md` standardı (`partials/agents-md-standard.md`, `partials/local-cli-contract.md`, `templates/agents-md.template.md`, `examples/agents-md-example.md`).
  - `src/` — Rust CLI (`generate`, `install`, `update`, `ownership`, `locking`).
  - `tests/` — entegrasyon ve kontrat testleri (`cli.rs`, `planning.rs`, `update.rs`).
- **Üretim kuralları:** Her blok `{{include:...}}` kendi paragrafında durur; üretici aynı blok include'ı çıktı başına bir kez ekler, satır içi include'ları korur. Parçalar başka `{{include:...}}` veya `{{core}}` içeremez.
- **Hata yaklaşımı:** Bir test veya kontrol kırıldığında önce kök nedeni incele; ilgisiz kodu ve testleri gevşetme.

## Geliştirme kaynakları ve yerel araçlar

| Kaynak veya araç | Erişim / komut | Ne zaman kullanılır? |
|---|---|---|
| `clean-skillcraft` CLI | `cargo run --locked -- generate` · `generate --check` · `install` · `update` | Skill üretme, güncellik denetimi, yerel kurulum (`~/.agents/skills`) ve güncelleme |
| `kb` *(opsiyonel)* | `kb <bank> top --json` · `search "<metin>" --json` · `list --json` · `show <id> --full --json` · `stale --json` · `dependents <id> --json` | Ortamda doğrulanmış ilke veya kaygı bankası kullanılacaksa (varsayılan salt okunur; banka adı uydurma, `KB_NO_UPDATE_CHECK=1`) |
| `law-of-demeter` *(opsiyonel)* | `law-of-demeter --rust Cargo.toml --package clean-skillcraft` | Rust/Java kaynak değişikliğinde LoD/melez sınıf denetimi (`0` temiz, `1` ihlal, `2` araç/kullanım hatası, `3` eksik analiz — `3` geçiş sayılmaz; araç yoksa eksiklik olarak bildir) |

## Skill akışı

| Aşama | Skill | Ne yapar? |
|---|---|---|
| Skill ekleme, revizyon, inceleme | `skill-crafting` | İsim, sorumluluk sınırı, Decorator katmanı ve üretici doğrulaması |
| `AGENTS.md` düzenleme / denetim | `agents-md` | Kök ve alt modül `AGENTS.md` rehberlerini kanıta dayalı oluşturur, günceller veya salt okunur denetler |
| Karar dosyası | `decision` | `docs/decision.md` oluşturur, günceller veya doğrular |
| CLI değişikliği (`src/`) | `rust-*` ailesi | `rust-planner`, `rust-developer-red`, `rust-developer-green`, `rust-developer`, `rust-refactoring` |

- Alt-ajan istemleri, takipler ve devir mesajları İngilizce; kullanıcı iletişimi ve proje belgeleri Türkçedir.

## Geliştirme süreci, Git disiplini ve doğrulama

- **Commit biçimi:** Atomik Conventional Commits (`type(scope): açıklama`; en çok 72 karakter, sonda nokta yok — commit hook aktif). Commit öncesi `git diff --cached` ve `git var GIT_AUTHOR_IDENT` / `GIT_COMMITTER_IDENT` değerlerini kontrol et; kimliği ajan adına çevirme.
- **Push:** Zorla push yapma; push sonrası `git ls-remote` çıktısını `git rev-parse HEAD` ile karşılaştır.
- **Doğrulama komutları:**

```bash
cargo run --locked -- generate --check
cargo fmt --all -- --check
cargo check --locked --all-targets
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --test planning --test cli --test update
cargo test --locked --bin clean-skillcraft
```

- *Ortam notu:* `retiring_one_hundred_support_files_works_with_64_open_files` testi `ulimit -n 64` kullanır; kabukta miras alınan açık dosya tanıtıcısı sayısı 64'ü aşıyorsa temiz FD'lerle çalıştır (ör. `python3 -c 'import subprocess, sys; sys.exit(subprocess.call(["cargo", "test", "--locked", "--bin", "clean-skillcraft"], close_fds=True))'`).
- Yeni skill veya paketleme değişikliğinde ek olarak geçici dizine `cargo run --locked -- install --skills-dir <tmp>` ile kurulum ve `.clean-skillcraft-source.json` makbuzlarını doğrula.

## Generated skills source map

Explain why each skill name describes the task and how its Decorator extends its core when creating, revising or reviewing skills.

- `skills/simple/SKILL.md` is the plain Markdown writing core (`skill-sources/templates/<ad>.template.md` → `skills/<ad>/SKILL.md`):
  - `simple` → `readable` → `basic-make-notes`.
  - `simple` → `turkish-writing` and `simple` → `markdown-page`.
  - `markdown-page` + Turkish writing template → `generate-markdown`.
  - `generate-markdown` + `skill-sources/partials/writing/markdown-review.md` → `generate-markdown-with-review`.
  - `simple` + `skill-sources/partials/writing/markdown-review.md` → `visual-verification`.
  - `generate-markdown-with-review` + `skill-sources/partials/writing/notes-review.md` → `verified-notes`.
  - `simple` + `skill-sources/partials/writing/notes-review.md` → `verified-notes-reviewer`.
- `skill-sources/cores/skill-design.md` + `skill-sources/templates/skill-crafting.template.md` + `skill-sources/partials/crafting/skill-verification.md` → `skills/skill-crafting/SKILL.md`.
- `skill-sources/cores/decision-management.md` + `skill-sources/templates/decision.template.md` → `skills/decision/SKILL.md`.
- `skills/codebase-research/SKILL.md` + `skill-sources/templates/development-setup.template.md` → `skills/development-setup/SKILL.md`.
- `skills/codebase-research/SKILL.md` + `agents-md/templates/agents-md.template.md` + `agents-md/partials/agents-md-standard.md`, `agents-md/partials/local-cli-contract.md`, `skill-sources/partials/clean-code/law-of-demeter.md`, `skill-sources/partials/development/document-style.md` and `skill-sources/partials/development/sources.md` → `skills/agents-md/SKILL.md`.
- `skills/codebase-research/SKILL.md` + `skill-sources/templates/thinking-before-coding.template.md` → `skills/thinking-before-coding/SKILL.md`.
- `skill-sources/cores/clean-code-principles.md` + `clean-code-principles.template.md` + `solid`, `design-principles`, `dependency-boundaries`, `lifecycle` → `clean-code-principles` → `clean-code-formatting` → independent siblings (`clean-code-test-readability`, `clean-code-tests`, `clean-code-coding`, `clean-code-production-refactoring`, `clean-code-test-refactoring`, `clean-code-refactoring`).
- Language families (`java-*` and symmetric `rust-*` twins):
  - `thinking-before-coding` → `<lang>-thinking-before-coding` → `<lang>-planner`.
  - `clean-code-refactoring` → `<lang>-refactoring`.
  - `clean-code-formatting` + tests, coding, production refactoring, test refactoring and combined refactoring templates → `<lang>-developer`.
  - `clean-code-tests` → `<lang>-developer-red`.
  - `clean-code-coding` → `<lang>-developer-green`.
  - `skill-sources/cores/<plan-review|orchestrator|next-step>.md` → `<lang>-<name>`.
- Shared ownership highlights:
  - `sub-agent-templates/partials/agent-prompts.md` — planners and orchestrators.
  - `skill-sources/partials/development/` — `decision-format`, `development-standards`, `planner`, `resource-guidance`, `workflow`, `sources`, `verification`, `developer-{scope,red,green,sequential}`, `closure`, `progress`, `plan-free-reading`, `research`, `refactoring`, `document-style`.
  - `skill-sources/partials/clean-code/` — `objects-and-data`, `null-safety`, `error-handling`, `concurrency` (coding); `design-tests` (test writing); `code-smells`, `complexity` (production refactoring); `first` (test writing & test refactoring); `refactor-common`, `refactor-checklist`, `test-refactor-checklist` (refactoring); `law-of-demeter` (`agents-md`, Green developers, sequential developers, `<lang>-refactoring`; excluded from Red-only).
  - Skills refer to the project's decision file by role, defaulting to `docs/decision.md` only for new files when unspecified.
