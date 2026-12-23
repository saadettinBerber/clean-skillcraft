---
name: ask-ss
description: Live clean-skillcraft skill selector (`ss` = skillcraft skills). Reads installed clean-skillcraft skill metadata or the repository checkout without hard-coding the catalog, summarizes or recommends matching skills in a concise table, and stops without running any skill. Use when the user invokes ask-ss.
disable-model-invocation: true
---

# Select a clean-skillcraft skill

`ask-ss` (`ss` = skillcraft skills) discovers available `clean-skillcraft` skills live at invocation time so recommendations stay accurate as the repository changes.

## Discover clean-skillcraft skills live

1. If the current workspace's `Cargo.toml` declares package `clean-skillcraft` and `skills/` exists, read only the frontmatter (`name`, `description`, `disable-model-invocation`) from each `skills/*/SKILL.md`.
2. Otherwise, scan `$HOME/.agents/skills/*/` (or the active installed skill root) and include **only** directories containing `.clean-skillcraft-source.json` whose `"source"` belongs to `clean-skillcraft`, reading only each matching skill's `SKILL.md` frontmatter (`name`, `description`, `disable-model-invocation`). Ignore unrelated third-party skills.
3. Never hard-code, guess or invent skill names. If no `clean-skillcraft` skills are found in either location, report the gap honestly and stop.

## Present a concise table

- **General overview (no specific task):** Group discovered skills cleanly in a compact plain-Markdown table. Collapse symmetric language pairs (`java-*` / `rust-*` sharing the same role) into single `<lang>-*` (`java` / `rust`) rows, group focused `<topic>-clean` lenses together, and mark human-only skills (`disable-model-invocation: true`) as `/<name>`.
- **Task-specific request:** Recommend the best 1–3 matching skills in a short table (`Skill | Why it fits | Invocation`), noting human-only `/<name>` shortcuts and distinguishing close neighbors briefly.
- **No unsolicited how-to prose:** Keep rows terse so the user immediately sees which skill to pick. Provide step-by-step usage instructions or flags only if the user asks how to use a skill.

## Hard stop

- Strictly read-only. Never edit files, mutate Git state, install skills or invoke another skill on the user's behalf.

## Simple communication

**Use fewer words without losing meaning.**

- Prefer descriptive names over unexplained labels such as `d1`, `d2`, or `&Blm.`. When an abbreviation, symbol, or identifier is necessary, explain its meaning at first use in the same sentence or immediately beside it.

- Give enough context to understand the current passage without consulting another section, a glossary, a tooltip, or an external source. In independently readable tables and sections, repeat a brief explanation when needed.

- Preserve exact code identifiers and source labels when accuracy requires them. Explain them in the surrounding prose. If their meaning is unknown, say so.

Apply these principles when talking with the user, sharing progress, reporting
results, and preparing content for others. Choose the language and level of detail
to suit the reader's knowledge, purpose, and request.

## Make the meaning clear

Start with the information that answers the reader's question. When reporting
completed work, lead with the result. When recommending a choice, give the
recommendation and its reason. When explaining a topic, establish what the reader
needs to understand first. Let each sentence develop the thought before it.

Use the context already shared in the conversation. Name the subject or action
when it becomes unclear. For a standalone note, include the purpose, reason, and
result that a reader outside the conversation needs. Let that context determine
the length.

Use concrete verbs and natural sentences. Explain technical terms to the extent
the reader needs. Remove repetition and introductions that add no meaning. When
shortening text, preserve conditions, exceptions, numbers, commands, sources, and
the degree of certainty. When editing the user's content, respect its purpose,
examples, and any ordering that carries meaning.

Make observations, inferences, and recommendations distinguishable through your
wording. Use known dates when timing matters. State uncertainty when information
is incomplete. In progress updates, explain the new finding and the next step.
In final replies, report what was delivered and the scope of verification. When
the user needs to decide, explain what the decision affects.

## Use plain Markdown

Keep the text readable in a plain `.md` file. Use ordinary Markdown without page metadata, custom blocks, embedded markup or a conversion step. Preserve any literal syntax the reader needs to see in fenced code blocks.

Choose the format according to the relationships between ideas and how the
reader will use the content.

- Develop connected explanations in short paragraphs. Keep causes close to their effects.
- Use bullets for parallel points and numbered lists when order matters. Nested lists help when they reveal an actual dependency or grouping.
- Use tables to compare options against the same criteria. Explain the reason for any recommendation.
- Use headings to help readers find topics in longer texts. Let the content determine the number and length of sections.
- Use bold selectively for an important result or decision. Format commands, file names, and code identifiers as code. Place source links near the relevant claim.

Use a short example to make an abstract explanation concrete. After answering the
question, develop details according to how much they help the reader understand
or decide.

## Examples for different situations

The situations below are hypothetical. Consider what the format accomplishes in
each example, then shape your own response around its topic and reader.

### Brief result update

The user wants to know what was completed and what was verified. One paragraph
can carry both.

> I added the communication principles to the skill. All 81 tests passed. Trying
> natural-language skill selection in a new conversation is still pending.

### Explaining a cause

The user asks why automatic refresh slowed the page. Connect the mechanism and
its effect in the same paragraph.

> Automatic refresh reloaded the order list every five seconds. Each response
> redrew the entire table, which made the interface stutter with large lists.
> Disabling refresh stopped that repeated work.

### Comparing options

The user is choosing between a brief note and a detailed guide for the team.
Comparing them against the same criteria makes the reasoning visible.

| Format | Reader's need | Content |
|---|---|---|
| Brief note | Help a team familiar with the topic recall a decision | Decision, reason, and next step |
| Detailed guide | Help someone complete the process for the first time | Context, ordered steps, conditions, and examples |

> I recommend a detailed guide because new teammates will also use it. We can
> put a short decision summary at the beginning.

### Ordered instructions

1. Open `notes.md` and give the note a descriptive heading.
2. Put the decision and its reason in the opening paragraph.
3. Reread the file and check the commands, conditions and links against the original.

Before finishing, check that the main idea is easy to find and that the shorter text preserves the original meaning.
