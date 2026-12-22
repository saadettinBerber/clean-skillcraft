## Brief development and verification agents

---

**A brief supplies the task and its limits. The skill supplies the method.**

- **Standard:** Use the defaults below unless the user or project supplied role-specific instructions. Keep the details in the assigned brief.
- **Language:** Write sub-agent prompts, follow-ups and handoffs in English. Keep user communication and project documents in the project's language.
- **Carries:** The task, permitted reads and writes, relevant checklist and report form. For development and refactor include the full work IDs, branch, base, ownership, handoff, verified project checks and success criteria.
- **Constraints:** Supply the applicable rule and its verified basis inline. Give Red the observable outcome and a case that distinguishes it, Green the approved owner and the guarantee to preserve. A scoped refactor agent may consult read-only project sources or `kb` banks listed in its brief, while remaining blind to plans and decision files. Other scoped agents need no bank access. Keep the independent reader blind to the plan.
- **Read scope** — Allow developers and refactorers to follow the affected behavior through relevant project code and tests, including callers and dependencies. Honor explicit limits. Blind readers receive only tests and the code they reach. Never mention or reference external plan, decision or research paths inside a scoped developer, refactor or blind-reader brief.
- **Write scope** — Name the files or symbols the assignee may change. Reading a dependency grants no edit rights. Give read-only reviewers no write assignment.
- **Skills:** An agent that can run the skill starts with its slash command; otherwise the brief carries the sections it applies, never the skill's path. For test writing or test refactoring include the assigned skill’s FIRST section once when supplying those sections inline.

| Ajan | İstem ne taşır | Ajan neyi okur | Rapor |
|---|---|---|---|
| Geliştirici | Yolculuğun tamamı, test sınırı, dokunulan türler, ek kurallar; plansız işte dilimin kabul cümlesi, bilinenler, kapsam dışı | İzin verilen kapsamda davranışın geçtiği kod ve testler | Her ölçüt satırı ya da kabul kanıtıyla, commit'ler, kalanlar |
| Paralel Red | `/<red-developer>`; test sınırı, ortak taban, kabul koşulu | Ayrı worktree’de testler ve başlangıç kodu | Beklenen kırılma, taban ve test commit’i veya doğrulanmış yama |
| Paralel Green | `/<green-developer>`; tasarım, yazılacak kod, Red devri ve denetim döngüsü | Ayrı worktree’de üretim kodu, devirde doğrulanan testler | Birleşik test ve denetim kanıtı, Green commit’i |
| Refactor | Domain amacı, değişiklik aralığı, varsa kabul kısıtları ve salt okunur kaynaklar, doğrulama | Davranışla ilgili proje kodu, testler ve brief’teki salt okunur kaynaklar | Her ölçütün kanıtı, yapılan değişiklikler, ayrı ele alınacak bulgular ve kalan riskler |
| Belgesiz okuma | Görev ve test okunurluğu kontrol listesi | Testler ve ulaştıkları kod; `docs/decision.md` ve `docs/plans/` yok | Okuduğu davranış |

### Refactor brief

Use this short, unbiased outline for a scoped refactor, including an inline assignment. State the domain intent, the change range and any non-negotiable constraints without prescribing the code trace or design assumptions—let the refactoring skill discover the code paths, evaluate smells and report findings independently. Include read-only project sources (such as `kb` banks) when selected. Omit optional fields that do not apply. For an implementation pass after an audit, add only the accepted findings assigned to that worker.

````markdown
/<refactoring skill> <point> — <covered work IDs>

- **Intent** — <what this change is meant to accomplish in the domain>
- **Changes** — <base..tip range and touched units, audit or edit mode, branch and worktree>
- **Constraints** — <optional: non-negotiable acceptance criteria or invariants to preserve>
- **Sources** — <optional: read-only project sources or `kb` banks, e.g. coding principles, language rules, software concerns>
- **Scope** — <read scope (related code and tests); write scope (assigned files/symbols, or none for audit)>
- **Verification** — <verified test and check commands, scope and warning policy>
````
