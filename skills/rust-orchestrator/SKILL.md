---
name: rust-orchestrator
description: Coordinate a Rust change from approved plan through verification and merge. Follow the selected worktree and conflict policy and project sources. Use when the user invokes rust-orchestrator.
---

# Orchestrate a Rust change

Delegate feature development. Own integration and edit code only to reconcile merges under the selected policy.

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

## Execution standards

---

**Use the approved plan in the conversation, project instructions or decision file. A scoped agent follows its brief.**

- Read `Geliştirme standartları` as decision/value pairs. For multiple choices, match the standard beside the item in `Yapılacak işler` and apply any journey override first. Carry forward existing choices when adapting an older plan.
- Match the item's ID in `Çalışma sırası` with its detailed plan or brief. Read shared constraints in `Birleştirme kuralları`. Distinguish worktree scheduling, development model, agent reuse and refactoring.

**Keep work items distinct.**

- Match the entire `D<n>-<git-username>` ID exactly across the plan, dependencies, work order, refactor coverage, briefs, reports and handoffs. Keep it stable when the assignee changes. Include the full ID in new item-specific branch and worktree names.
- Treat the username as part of the ID even when it contains hyphens. An unqualified number is ambiguous when several people have used it. Resolve the full ID before acting. Preserve older IDs as recorded.
- On completion remove only the exact item's rows and associated files. Never delete by number or filename prefix. Retain shared refactor briefs until all covered work is verified.

**Worktrees and integration**

- With `sıralı`, process one item at a time. With `paralel worktree`, start ready items of the same order in separate worktrees from a recorded common target commit.
- Record prerequisites, branches, paths, file or symbol ownership, shared contracts, merge order, combined tests and relevant concerns. Sequence dependent edits. Assign an integration owner for independent changes to a shared file.
- Apply one conflict policy per group. With `dur ve bildir`, pause on conflict. With `orkestratör çözer`, reconcile the changes using the approved plan, tests and software concerns. Preserve the pause policy for older plans without a choice.
- During orchestration only the orchestrator updates shared plan state.

**Development and handoff**

- For `Ardışık Red ve Green` the same agent performs both steps. Follow `Ajan kullanımı` for subsequent journeys.
  - Use one agent per item or per journey when selected.
  - For context-based reuse, continue until the chosen `Bağlam sınırı`. If usage is unavailable, agree on an observable handoff point.
  - Give the next agent a fresh brief with the branch, base, last verified commit, test and check evidence, open warnings, pending refactors and next step.
- For `Paralel Red ve Green`, start two agents in separate worktrees at the same journey base. Include role, ownership and handoff in each brief.
  1. Red writes tests and proves the expected failure against unchanged production code. Green may draft production code concurrently in isolation.
  2. Apply the draft to verified Red in the item worktree. Preserve Red before Green. If a hook prevents a Red commit, keep the failing test patch and output.
  3. The Green agent verifies the combined work inside Green. Apply the selected conflict policy if needed. The orchestrator verifies the result before advancing.

**Green includes the check loop for every journey and slice.**

1. Implement the approved behavior and design using Clean Code.
2. Run affected tests and the change check with `--since <journey base>` from the commit before Red. Inspect warning logs and fix or justify warnings.
3. Fix failures and repeat both on the same revision until tests pass and the check has no errors. A tool failure is not a pass. Only then commit Green.

**Refactoring is mandatory.**

- Map every journey or slice to a refactor point during planning. Use journey, item or group ends, or exact `R<n>` steps in `Çalışma sırası`. A point can fall within an item or span items.
- Record its trigger, covered range, pre-change base, worktree and checklist evidence. For a cross-branch range integrate all covered changes first and use their common pre-change base.
- Pause the affected sequence at each point. Apply the full checklist, run covered tests and verify `--class --since <base>`. Record the result even when no edit was needed. Never close work with an uncovered or pending refactor.

## Start

---

**Find the current step from the traces, confirm it with the user, then continue from there.**

| Trace | Step | Next |
|---|---|---|
| No plan yet | Research or new change | Run the **planner** using existing decisions and research only what remains open |
| A plan exists without approval | Plan waiting for approval | Run the **plan review** unless this conversation shows its review, then stop for approval |
| A merge is in progress or integration checks are pending | Integration | Resume the integration policy on the recorded branches and base. Keep all involved plans |
| A planned `R<n>` is due and unverified | Refactor pending | Integrate its prerequisites, verify the whole range before resuming |
| The plan is approved, an open item has no branch | Item not started | Develop it |
| The item's branch exists; some of its criteria boxes are open | Item in progress | Resume in the same worktree from the last step commit: after `test` comes green, after `feat` or `fix` comes refactor, or the next journey when the standard refactors later |
| The item has passed all checks due before integration and is not merged | Waiting for verification | Verify, then merge |
| Every item of a `grup sonunda` group is merged; its `S<k>-R.md` remains | Group refactor waiting | Run the group refactor |
| No open item and finish checks still pending | Finish | Run the finish checks |

- **Traces:** The conversation, applicable `AGENTS.md`, any decision file and plan files, `git log` on the target branch, `git worktree list`, `git branch`, each item's worktree and its step commits.
- **Confirm:** Tell the user the step you found, its evidence and the next action; ask before acting. For example: "D1-ayse is merged. Two of three journeys in D1-mert are done. Continue with its third journey?"
- **User first:** The user's words win over the traces, such as "skip D2-ayse" or "the plan changed". Ask when the traces contradict each other.
- **Items:** Items can be at different steps; take each from its own step, group by group.
- **Runner:** Ask which agents develop the items, unless the user has already set a working style; then keep it.
  - Claude Code sub-agents.
  - DSH sessions through dsh-bridge (`dshctl`). Check `dshctl health` first.
  - Paseo agents.
  - Any other style the user names, with its model and effort.
- **Checks:** The agents run the family's two local commands, the **change check** and the **final check**; the family table says what each runs. Ask whether they are available; when they are not, explain them and ask which checks take their place.
- **Decisions:** Use the approved `Geliştirme standartları` and per-item overrides. Ask only for missing decisions needed for the next step.
- **Target:** `main` or an existing branch the user names. Keep the approved `Hedef dal` selection.

## Plan

---

**Run the planner, then stop until the user approves the plan.**

- The **planner** runs the **plan review**. Show the work items, selected sources, agent and worktree assignments, merge order, conflict policy, mandatory refactor points, open questions and review findings.
- Apply the findings the user accepts through the **planner**.
- Apply corrections and show the plan again.
- After approval, commit any plan files on the target branch. For an inline plan, retain the approved summary and hand off equivalent self-contained briefs without requiring a decision file.

## Develop

---

**Assign journeys according to `Geliştirme modeli` and `Ajan kullanımı`. Follow `Çalışma sırası` and `Birleştirme kuralları`.**

- Before each dispatch, recheck the current decisions in conversation, applicable project instructions and any target-branch decision file. Refresh affected plans and briefs through the **planner** if sources, standards, group membership or order changed. Deliver updated briefs directly to existing worktrees. Never run a stale copy.
- Start each ready group from its recorded base in the planned worktrees. Verify prerequisites and shared contracts first. Track each branch tip, agent and covered journey separately. Keep the targets of parallel writes isolated. Do not start dependent work before integration and any due refactor.
- Respect the chosen reuse and context threshold. For parallel Red and Green give each role its own brief. Verify Red on the recorded base before the Green agent combines its draft with Red. A Red-only report never completes a journey.
- Send the assigned inline or saved brief as the first message. For a saved brief in DSH use `dshctl send <id> - < <prompt>.md`. Use the family's **developer** or **refactoring skill** command, or include its relevant sections when the runner cannot invoke it.
- For an item without a plan file, prepare each slice’s brief from its acceptance sentence. For file-based plans commit it before dispatch. Include the source constraints, Green loop and mandatory refactor point.
- Apply group-level extra rules yourself. Keep shared files, checkboxes, concerns and cleanup under one owner. For each brief, record reports with the tested revision and range.

## Verify

---

**Verify evidence for each assigned scope and execute refactors when due.**

- Match Red's failure to the planned reason. Check the `test` commit precedes `feat` or `fix` on the integrated history. For a boundary that already passes or a hook that forbids a failing commit, require the developer's recorded evidence for that exception.
- Confirm tests and the change check passed together inside Green on the submitted code. Verify the commands, revision, diff, warnings and criteria. Re-run missing, stale or inconsistent checks. Return gaps to the responsible agent. Record only verified rows. Commit them when tracking progress in plan files. For a slice use the acceptance sentence.
- At each planned trigger assign the **refactoring skill** to a developer with its scoped brief, using `R<n>.md` for a saved explicit range. Pause covered work, verify the full checklist and tests, record the integration commit or branch tip and check evidence. Schedule the independent reading as specified. Do not wait until item end for an intermediate point.
- Before merging, require the item's tests and all checks due on that branch. At item end verify the whole branch with `--class --since <branch base>` and the **final check** against the planned target. When a refactor spans branches, merge the verified Green work into the planned integration branch first. Run the finish checks on the combined scope after its refactor. Keep those items open until then.
- A changed acceptance criterion or new requirement goes back to the **planner** for approval. Continue unaffected work.

## Merge

---

**The orchestrator integrates verified changes in the approved order and owns conflict resolution.**

1. Check the target tip, full item IDs and both branch bases against the order table. Keep both records when only the numbers match. If the same full ID refers to distinct work, pause that merge and reconcile the IDs and dependent paths before resuming. Protect unrelated edits. Integrate one branch at a time in the designated clean worktree. Keep the pre-merge tip, incoming commit and common ancestor. Use a pending merge or isolated integration branch so an unverified result cannot advance the target. For a cross-item refactor integrate into the planned worktree, complete the point, then resume any unfinished journeys from that verified revision.
2. For conflicts under `dur ve bildir`, report the paths and affected items and pause that merge. Under `orkestratör çözer`, inspect each conflicted path at the common ancestor and both tips, including renames and deletions. Compare the plans, acceptance tests and intended changes of both items with the applicable software concerns from the selected guidance and code. Check affected dependents and the selected coding and language rules.
3. Resolve only the integration edits needed to preserve both approved behaviors and their boundaries. Never select a whole side blindly, drop a test, weaken an assertion or invent business precedence. If the evidence is missing, contradictory or requires a new product decision, preserve the worktrees and report the exact unresolved choice, alternatives and impact. Pause the affected merge pending the user's decision.
4. Stage only the resolved paths. Check the whole combined diff, including cleanly merged files, for lost behavior or conflicting rules. Require no unresolved index entries or conflict markers. Verify both sides’ acceptance tests, affected dependents, planned integration tests and the change check with `--class --since <pre-merge tip>` on the combined tree. Reuse evidence only for the identical tree, base and command. After conflict resolution, run these checks on the resolved tree. Reconcile failures and repeat verification before completing the merge. Never mark failed or skipped checks as passed.
5. Report the conflicting paths, affected items, source sections or node IDs, resolution, test/check evidence and resulting commit. Promote only verified results in order. If the target moves, reconcile and reverify against its new tip. Keep earlier plans available until their last dependent integration is verified.
6. Apply any authorized project concern updates. After merge, all covering refactors, required readings and integration checks, remove completed rows and prompts, preserving sources, standards and pending ranges. Update remaining prerequisites. Remove only clean worktrees created for the task and delete only merged branches with `git branch -d`. Push nothing unless requested.

## Finish

---

**The change is done when the last item is merged and the target branch passes every check.**

- Run the full test suite and the **final check** on the target branch. If the final check finds no changed files relative to its base, report that scope and retain the pre-merge evidence. Do not count an empty comparison as validating the merged changes.
- With `bütün iş bitince`, run the reading without the plan on every item, fix its gaps on the target branch, then delete the rows and plan files.
- When no item is left, remove the temporary research file if present and commit any cleanup.
- Report each item, its branch, refactor evidence, conflict decisions, tests, check results, merge commit and anything left with its reason.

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
