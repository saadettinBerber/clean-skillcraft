## Brief development and verification agents

---

**A brief supplies the task and its limits. The skill supplies the method.**

- **Standard:** Use the defaults below unless the user or project supplied role-specific instructions. Keep the details in the assigned brief.
- **Language:** Write sub-agent prompts, follow-ups and handoffs in English. Keep user communication and project documents in the project's language.
- **Carries:** The task, permitted reads and writes, relevant checklist and report form. For development and refactor include the full work IDs, branch, base, ownership, handoff, verified project checks and success criteria.
- **Constraints:** Supply the applicable rule and its verified basis inline. Give Red the observable outcome and a case that distinguishes it, Green the approved owner and the guarantee to preserve. A scoped agent needs no bank access. Keep the independent reader blind to the plan.
- **Read scope** — Allow developers and refactorers to follow the affected behavior through relevant project code and tests, including callers and dependencies. Honor explicit limits. Blind readers receive only tests and the code they reach. Never mention or reference external plan, decision or research paths inside a scoped developer, refactor or blind-reader brief.
- **Write scope** — Name the files or symbols the assignee may change. Reading a dependency grants no edit rights. Give read-only reviewers no write assignment.
- **Skills:** An agent that can run the skill starts with its slash command; otherwise the brief carries the sections it applies, never the skill's path. For test writing or test refactoring include the assigned skill’s FIRST section once when supplying those sections inline.

| Ajan | İstem ne taşır | Ajan neyi okur | Rapor |
|---|---|---|---|
| Geliştirici | Yolculuğun tamamı, test sınırı, dokunulan türler, ek kurallar; plansız işte dilimin kabul cümlesi, bilinenler, kapsam dışı | İzin verilen kapsamda davranışın geçtiği kod ve testler | Her ölçüt satırı ya da kabul kanıtıyla, commit'ler, kalanlar |
| Paralel Red | Test sınırı, ortak taban, kabul koşulu | Ayrı worktree’de testler ve başlangıç kodu | Beklenen kırılma, taban ve test commit’i veya doğrulanmış yama |
| Paralel Green | Tasarım, yazılacak kod, Red devri ve denetim döngüsü | Ayrı worktree’de üretim kodu, devirde doğrulanan testler | Birleşik test ve denetim kanıtı, Green commit’i |
| Refactor | Korunacak davranış, ortak taban, bilinen akış, varsayımlar, üretim ve test ölçütleri | Davranışla ilgili proje kodu ve testleri | Her ölçütün kanıtı, yapılan değişiklikler, ayrı ele alınacak bulgular ve kalan riskler |
| Belgesiz okuma | Görev ve test okunurluğu kontrol listesi | Testler ve ulaştıkları kod; `docs/decision.md` ve `docs/plans/` yok | Okuduğu davranış |

### Refactor brief

Use this outline for a scoped refactor, including an inline assignment. Keep it proportional to the change. Separate confirmed constraints from design assumptions. Give the agent starting points and room to find a better design. For an implementation pass after an audit, include only the accepted findings assigned to that worker and the guarantees shared across workers.

````markdown
/<refactoring skill> <point> — <covered work IDs and behavior>

- **Assignment** — <trigger, audit or edit mode, branch, worktree, common base and verified tip>
- **Behavior to preserve** — <observable outcome, rule owner, constraints and state that must survive failure or cancellation>
- **Trace** — <entry points, known producers, transformations, consumers and relevant tests>. Verify the actual path, including alternate callers where relevant.
- **Assumptions to check** — <uncertain design choices, gaps in the evidence or differences between a fake and its real dependency>. Question the current approach even if it matches the proposed design.
- **Read scope** — <related project code and tests, explicit limits>. Identify any blocked link in the trace.
- **Write scope** — <only assigned files or symbols, or none for an audit>
- **Evidence** — <passing baseline, what the tests prove and leave open, production and test checklists, verified commands, scope and warning policy>
- **Handoff** — Report evidence per criterion, changes or reasons to keep the design, remaining risks and the tested revision. Separate safe edits from findings that require new behavior, coverage or a wider assignment.
````
