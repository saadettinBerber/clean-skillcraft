---
name: rust-thinking-before-coding
description: Research a Rust change using code, tests and any sources specified in conversation or project instructions. Check business logic and propose a design. Use when the user invokes rust-thinking-before-coding.
---

# Think before coding with clean code

Keep the work at research and system design level. This skill ends with a reasoned design proposal.

## Research the codebase

- Clarify the question, constraints, and unknowns. Read relevant project instructions.
- Find the entry points and responsible modules. Use architecture notes to orient yourself, then verify the code.
- Search filenames, symbols, and domain terms. Read matches in context and let findings guide the next search.
- Trace callers, data flow, dependencies, and configuration to establish which implementation runs.
- Compare implementation, tests, and documentation. Consider alternate paths and failure cases.
- Challenge assumptions with counterevidence. Trace a concrete case and use the smallest safe check that distinguishes explanations.
- When a search misses, reconsider terms, scope, ignored files, and dynamic references before claiming absence.
- Stop when evidence answers the question. Report the conclusion, supporting locations, checks performed, and remaining uncertainty concisely.

## 1. Think Before Coding

**Don't assume. Don't hide confusion. Surface tradeoffs.**

**Before implementing:**

- State your assumptions explicitly. If uncertain, ask.
- If multiple interpretations exist, present them - don't pick silently.
- If a simpler approach exists, say so. Push back when warranted.
- If something is unclear, stop. Name what's confusing. Ask.

## Think in systems

- Define the intended behavior, constraints, invariants, and relevant edge cases.
- Identify which components own the behavior and how data and dependencies cross their boundaries.
- Prefer existing structures. Evaluate responsibility, cohesion, coupling, encapsulation, and testability.
- Separate business rules from infrastructure and construction from use where the design requires it.
- Consider Strategy, Template Method, Factory, Abstract Factory, Adapter, Decorator, Proxy, or Special Case when a concrete need supports them.
- Explain the chosen approach, alternatives, benefits, and added complexity. Keep the design proportional to the problem.

## Present the design

- Describe the current system, proposed changes, affected components, and open questions.
- State acceptance criteria and how the design can be verified. Keep the proposal concise enough to review before coding.

## Rust family

---

**Role names in this skill stand for these Rust skills, commands and conventions.**

| Role | Rust |
|---|---|
| Research skill | `rust-thinking-before-coding` |
| Planner | `rust-planner` |
| Plan review | `rust-plan-review` |
| Refactoring skill | `rust-refactoring` |
| Developer | `rust-developer` |
| Orchestrator | `rust-orchestrator` |
| Next-step skill | `rust-next-step` |
| Change check | `rust-check` |
| Final check | `rust-final` |
| Types | Structs, enums and traits, with their `impl` blocks |
| Test | A `#[test]` function whose snake_case English name states the behavior; unit tests sit in the module's `#[cfg(test)] mod tests`, tests through the public API under `tests/` |
| Source reference | `src/file.rs:42` |
| Build | Cargo |

- **Change check (`rust-check`):** A local command that checks only the Rust code changed since `HEAD`, or since a given commit with `--since`, so old debt stays out of the way. It runs rustfmt and Clippy with Clean Code thresholds (function length, argument count, flag arguments, panics, printing, ignored results, wildcard imports). `--class` widens it to the whole changed files.
- **Final check (`rust-final`):** Runs once when the work ends, over everything changed since the branch's merge base, committed or not. It runs the whole test suite, then cargo-mutants, which finds code the tests do not really check. Surviving mutants are warnings. Execution or test failures exit 2. A change to tests alone mutates nothing. It needs Cargo and cargo-mutants and leaves `Cargo.toml` untouched. When the branch did not start from the default branch, run `rust-final <base>`.
- **Missing command:** When a command is not installed, explain what it does and ask the user which checks take its place.
- **Law of Demeter:** The `law-of-demeter` CLI reads only Java; check envy and navigation by hand.

## Project sources

---

**Apply Clean Code principles in every project. Let the user and the project identify the sources.**

- Use names that reveal intent, focused responsibilities and explicit boundaries. Keep related behavior together, dependencies visible and tests readable.
- Resolve each topic independently from the current conversation, applicable `AGENTS.md` and any existing `decision.md` (including `docs/decision.md`). Respect explicit task choices and the scope of project rules. Ask about an unresolved conflict only if it affects the decision.
- A decision file, external reference and knowledge bank are all optional. Never create a file just to discover sources. With no specified source, use the code, tests and these principles. Distinguish observations from inferences and state any consequential gaps.
- If a selected source is unavailable, report the gap. Continue independent work without inventing a replacement, citation or bank alias.

**Verify only the selected references.**

- **Markdown or URL** — Read the relevant section and linked definitions. Cite the actual path or URL, heading and revision where relevant. Follow incoming references to assess impact.
- **Knowledge bank** — Only for a selected `kb` source, use `kb "<bank>" search "<topic>"` and `kb "<bank>" show <id>`. Read the node's Markdown under `${XDG_DATA_HOME:-$HOME/.local/share}/knowledge-bank/<bank>/` for the rule. Cite the bank and node ID.
  - For project concerns use `dependents <id>`. Check `stale` when the bank tracks code. Verify affected paths and tests against the working revision.
- **Handoff** — The main agent passes relevant rules, boundaries and verified locations in each scoped brief. A developer or refactor agent with such a brief uses it alone. The orchestrator rechecks relevant evidence at integration.
- **Closure** — Update only a designated writable project concerns source. Verify Markdown links or edit the bank node and run `kb "<bank>" render` if configured. For read-only sources, report proposed updates. Leave reference material unchanged.

## Write for the reader

---

**Make project documents easy to scan in plain Markdown.**

- Use concise Turkish. Explain an unfamiliar identifier beside its first use. Preserve commands, conditions, exceptions, evidence and order.
- Use a short heading for a group of related decisions. Put single facts on their own lines with bold labels. Keep all content visible without collapsible sections.
- Use a narrow table when rows share the same fields. Use bullets for independent rules and numbers for ordered actions. Keep each condition with its action.
- State a decision once. Link long reasoning, validation evidence and agent instructions from the relevant step. Omit unused sections and empty placeholders.
- Use `title` front matter for documents rendered by `notion-page`. Keep agent prompts plain Markdown. Check that the final document still conveys every applicable requirement.

## Announce the research plan

---

**Before the first search, say which sources you will read and how many sub-agents will help.**

- Write the plan as a table: source, what to look for, who reads it (`Ana ajan` or `Sub-agent n`).
- Give each independent area its own sub-agent, such as code and tests or the selected concerns source, briefed as the `Araştırma` row says.
  - Keep the synthesis, source verification and the design with the main agent.
  - When one area answers the question, use no sub-agent and say why.
- State the plan and start. Ask first only when the scope is unclear.

## Check the sources

---

**Trace actual behavior through code and tests. Compare it with selected project guidance where available.**

- Identify affected consumers and their tests. Record gaps or stale evidence.
- Look up the project's logging guidance and current library, levels, message format and request ID. Report missing guidance.
- For parallel work, identify shared contracts, files, state and test fixtures. Record the concern and invariant each branch must preserve when integrated.

## Check business-logic consistency

---

**Each business rule is decided in one place, and every place that applies it agrees.**

- Find every place that decides or repeats the rule: code, tests, the concern and its dependents.
- Report each disagreement as a finding:
  - The same rule written twice, or with different conditions.
  - Similar cases handled in different ways or under different names.
  - A boundary treated differently in two places.
  - The rule sitting where a reader would not look for it.
- Compare documented boundaries with actual behavior when available. Report disagreements and the evidence for each.

## Map the types the change touches

---

**For every type the change will touch, say what it is for and which concern it serves.**

- **Types:** The family table names them, such as classes or structs.
- **Description:** Describe the type in about 25 words without "if", "and", "or", "but". A description that needs them shows a second responsibility.
- **Concern:** Cite the evidence for this responsibility. When only code and tests are available, label the inferred concern. A type serving two concerns, such as business logic and persistence, has two reasons to change; report it as a finding.

## Write the findings

---

**Write the findings in Turkish, in the format below.**

- **Style:** Use the shared document style. Keep the sections that help explain this change.
- **Evidence:** Each observation names its source: a file and line, an explicit user decision or a verified source location. Mark inferences as `Çıkarım`.
- **Lifetime:** The permanent rationale belongs in the designated project concerns source when available. Findings are temporary.

````markdown
---
title: <Konu> bulgusu
ikon: 🔎
ozet: <Bugünkü davranış, ilgili kaygılar ve öneri, tek cümle.>
---

## Araştırma planı

---

**<Alan sayısı, ajanların görevleri ve bulguları birleştirecek kişi>**

| Kaynak | Ne aranır? | Kim? |
|---|---|---|
| Kod ve testler | <...> | Sub-agent 1 |
| <yazılım kaygıları belgesi veya bankası> | <...> | Sub-agent 2 |
| <kodlama ilkeleri ve dil kaynakları> | Uygulanacak kurallar ve kaynak konumları | Ana ajan |

<Bölmenin nedeni, tek cümle.>

## Bulgular

---

**Gözlem kaynağıyla yazılır; çıkarım ayrıca belirtilir.**

- **Gözlem:** <...> (`<dosya:satır>`)
- **Gözlem:** <etki ve kanıtı> (`<kod, test veya seçilen kaynağın konumu>`)
- **Çıkarım:** <...>

## Mantık tutarlılığı

---

**Her iş kuralı tek yerde karar verilir; onu uygulayan her yer aynı şeyi söyler.**

| Kural | Karar veren | Uygulayan ya da tekrar eden | Tutarlı mı? |
|---|---|---|---|
| <kural> | <yer ya da Yok> | <yerler> | <Evet / Hayır: neden> <kural ve kanıt> |

## Değişen türler

---

**Dokunulacak her tür tek bir iş yapar ve tek bir kaygıya hizmet eder.**

| Tür | 25 kelimelik tarif | Kaygı kaynağı | Tek iş mi? |
|---|---|---|---|
| `<Tür>` | <ve, veya, eğer, ama olmadan tarif> | `<kod, test veya seçilen kaynağın konumu>` | <Evet / Hayır: hangi ikinci iş> |

## Varsayımlar ve açık sorular

---

**Kararı değiştirebilecek bilinmeyenler burada durur.**

- **Varsayım:** <...>
- **Açık soru:** <...; hangi işi engeller?>

## Tasarım önerisi

---

**<Seçilen tasarım, tek cümle.>**

- **Seçilen:** <...>
- **Seçilmeyen:** <...; neden?>
- **Bedel:** <...>
````

## Brief an agent

---

**A brief carries the whole task; the agent never reads a skill or a plan file to learn it.**

- **Standard:** Use the defaults below unless the user or project supplied role-specific instructions. Keep the details in the assigned brief.
- **Carries:** The task, permitted reads and writes, relevant checklist and report form. For development and refactor include the full work item IDs, applicable rules, any verified source locations, branch, base, ownership, role and handoff. Keep the independent reader blind to the plan.
- **Reads:** Only what the work itself reads: the files in its scope. The plan goes only to an agent whose work is the plan.
- **Skills:** An agent that can run the skill starts with its slash command; otherwise the brief carries the sections it applies, never the skill's path.

| Ajan | İstem ne taşır | Ajan neyi okur | Rapor |
|---|---|---|---|
| Geliştirici | Yolculuğun tamamı, test sınırı, dokunulan türler, ek kurallar; plansız işte dilimin kabul cümlesi, bilinenler, kapsam dışı | İstemdeki dosyalar ve onların doğrudan kullandığı türler | Her ölçüt satırı ya da kabul kanıtıyla, commit'ler, kalanlar |
| Paralel Red | Test sınırı, ortak taban, kabul koşulu | Ayrı worktree’de testler ve başlangıç kodu | Beklenen kırılma, taban ve test commit’i |
| Paralel Green | Tasarım, yazılacak kod, Red devri ve denetim döngüsü | Ayrı worktree’de üretim kodu, devirde doğrulanan testler | Birleşik test ve denetim kanıtı, Green commit’i |
| Refactor | İlk satır refactoring skill'i; kapsam, ölçütler, ek kurallar | Kapsamdaki kod ve testleri | Her ölçüt satırı kanıtıyla, commit'ler, kalan uyarılar |
| Araştırma | Soru, alan, aranacaklar | O alanın dosyaları ya da kaynağı | Gözlem ve çıkarım ayrı, dosya ve satırıyla |
| Plan inceleme | Mercek ve kontrol listesi bölümleri | Plan, ilgili kod ve seçili kaynaklar | Yer, düzey, bulgu, kural, öneri |
| Belgesiz okuma | Görev ve test okunurluğu kontrol listesi | Testler ve ulaştıkları kod; `docs/decision.md` ve `docs/plans/` yok | Okuduğu davranış |
