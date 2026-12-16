## Brief development and verification agents

---

**A brief carries the whole task; the agent never reads a skill or a plan file to learn it.**

- **Standard:** Use the defaults below unless the user or project supplied role-specific instructions. Keep the details in the assigned brief.
- **Language:** Write sub-agent prompts, follow-ups and handoffs in English. Keep user communication and project documents in the project's language.
- **Carries:** The task, permitted reads and writes, relevant checklist and report form. For development and refactor include the full work IDs, branch, base, ownership, handoff, verified project checks and success criteria.
- **Constraints:** Supply the applicable rule and verified source reference inline. Give Red the prohibited action and expected result, Green the approved enforcement point and refactor the guarantees to preserve. A scoped agent needs no bank access. Keep the independent reader blind to the plan.
- **Read scope** — Allow developers and refactorers to follow the affected behavior through relevant project code and tests, including callers and dependencies. Honor explicit limits. Blind readers receive only tests and the code they reach. Never mention or reference external plan, decision or research paths inside a scoped developer, refactor or blind-reader brief.
- **Write scope** — Name the files or symbols the assignee may change. Reading a dependency grants no edit rights. Give read-only reviewers no write assignment.
- **Skills:** An agent that can run the skill starts with its slash command; otherwise the brief carries the sections it applies, never the skill's path. For test writing or test refactoring include the assigned skill’s FIRST section once when supplying those sections inline.

| Ajan | İstem ne taşır | Ajan neyi okur | Rapor |
|---|---|---|---|
| Geliştirici | Yolculuğun tamamı, test sınırı, dokunulan türler, ek kurallar; plansız işte dilimin kabul cümlesi, bilinenler, kapsam dışı | İzin verilen kapsamda davranışın geçtiği kod ve testler | Her ölçüt satırı ya da kabul kanıtıyla, commit'ler, kalanlar |
| Paralel Red | Test sınırı, ortak taban, kabul koşulu | Ayrı worktree’de testler ve başlangıç kodu | Beklenen kırılma, taban ve test commit’i veya doğrulanmış yama |
| Paralel Green | Tasarım, yazılacak kod, Red devri ve denetim döngüsü | Ayrı worktree’de üretim kodu, devirde doğrulanan testler | Birleşik test ve denetim kanıtı, Green commit’i |
| Refactor | Refactoring skill’i, ortak taban, üretim kodu ve test ölçütleri, ek kurallar | Kapsamdaki kod ve testleri | Her ölçüt satırı kanıtıyla, commit'ler, kalan uyarılar |
| Belgesiz okuma | Görev ve test okunurluğu kontrol listesi | Testler ve ulaştıkları kod; `docs/decision.md` ve `docs/plans/` yok | Okuduğu davranış |
