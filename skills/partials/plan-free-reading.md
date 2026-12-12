## Read without the plan

---

**An agent that has not seen the plan reads the behavior from the tests and code, at the time the user chose.**

| `Belgesiz okuma` in the item's standard | When and what |
|---|---|
| `her yolculukta` | After each journey's refactor, that journey's tests and code |
| `iş sonunda` | After the item's refactor, the item's tests and code |
| `grup sonunda` | After the group's refactor, every group item's tests and code together |
| `bütün iş bitince` | Once after the last item, every item's tests and code together |

- **Choice:** Use the user's `Belgesiz okuma` choice under `Geliştirme standartları` or in the approved instructions. Ask only when the timing is still unresolved.
- **After refactor:** A reading never runs before the refactor of the code it reads. When the item's standard refactors later than the chosen time, ask the user which choice to change.
- **Reader:** An agent who has seen neither the plan (including any inline summary) nor the acceptance criteria reviews the tests and the code they reach with `clean-code-test-readability` and writes the behavior it reads. Give the reader only the relevant code and tests and the readability criteria. Ask for the inferred behavior, unclear cases and evidence.
- **Compare:** Check that against the rows it covers. A behavior it missed or misread gets a clearer test or code name, or a missing test as a new journey; record lasting rationale in the designated project concerns source when available.
- **Delete:** Keep each item's rows, plans and prompts until all covering refactors, readings and dependent integrations have been verified. Preserve `Kaynaklar` and `Geliştirme standartları` when present. With `grup sonunda` they wait for the group's reading and with `bütün iş bitince` for the last item; so do those lines of each item's finish list.
