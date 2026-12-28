# Dialogue desk

Open [index.html](index.html) from a checkout in **Edge or Chrome**. The desk works offline without installation. Choose **Open game folder** and select the checkout or its `data` folder for the full editor. Choosing `data/text` opens the words and branches alone.

| Tab | What you can edit |
| --- | --- |
| **Branches** | Branching conversations, replies, skill checks, conditions, journal pages and quest effects in `data/text/leads.ron` |
| **Text** | All 91 books in `data/text`, including names, fixed conversations, lore, the codex, item descriptions, hints and menus |
| **Quests** | Journal stages, linked conversations, objectives, costs, rewards, timers, reputation and story thresholds |

## Saving your work

- **Save** (Ctrl+S) writes all edited files in an opened folder. The desk checks all drafts before it starts. If something changed a file on disk, you can decline to overwrite that file and keep its draft. A disk failure can leave earlier files saved. The message lists them and the remaining edits stay open.
- **Open files** and drag-and-drop work on individual files. **Save as** exports only the active file. Browsers without direct write access offer a download. Put the result in the path shown above the form. For example, `data/jobs.ron` and `data/text/jobs.ron` have different jobs. The desk asks before discarding unsaved changes when you switch folders or replace files.
- Restart the debug game for `data/text/leads.ron`, `data/text/meetings.ron` or either `story.ron`. For other changes run `build.bat`. Release builds need a rebuild for any change.

## Quests

![Editing a village job and finding the conversations that move it](quests.png)

Pick a quest or storyline on the left. For **The other glove**, choose **Journal stages** to change what the looter writes and **Outcomes and rewards** to set the village’s response and skill reward. Follow a **Related branches** link to change the exchange, its conditions or what it does. Return to **Quests** to continue where you left off. Both tabs work on the same draft.

Each buyer errand groups its journal entry, offer, handover and payment. **Story beats and the buyer** holds thresholds, dialogue checks, the doom clock and the king’s audience. If you change a number, review any prose that spells it out. Use **Text** to search across files.

Quest settings come from eleven files in `data` beside the text folder. The editor keeps the order of the acts, objective kinds, permanent identifiers and links the engine relies on. New kinds of quest, speaker or effect still require Rust. Conversations whose choices are built in Rust have editable words and fixed destinations.

## Branches

![A conversation map with an exchange open for editing](editor.png)

Each person is on the left, with the topics of their first page. The map shows a topic from left to right. A card is one exchange: what the looter says, and what comes back. Solid lines go to the replies it leads to. Dotted lines go to replies that are already on the map. Click a card to open it.

| To | Do this |
| --- | --- |
| Change what is said | Write in the two boxes. **Insert a name** puts in a name from `names.ron`, such as `[lover]`. |
| Add a reply | Click the **+** on a card, or **New reply**. |
| Lead to a line that exists | Drag the **+** onto its card, or **Link to a line**. |
| Change the order of replies, or cut one | The arrows and **×** under **Replies it leads to**. The line itself stays until you delete it. |
| Start a new topic | **New topic** in the list on the left. |
| Say when a line is offered | **Add a condition**. All of them must be true. *One of these is enough* holds several of which one will do. |
| Roll dice | **Saying this rolls the dice** makes a second line for a failure. |
| Change regard, leave a journal page, move a quest | **What it changes**. |

**Undo** (Ctrl+Z) goes back as far as you opened the file, also past a save.

**Play** runs the conversation as a trial. It remembers what was said and moves the regard. Under *What is true in this trial* you set how far the quests are. *Show replies that are not offered now* says what each one waits for. **Play from the chosen line** sets things up so that this line can be said.

**Problems** lists what is wrong. Red problems block saving, including an unreachable line, an empty answer, a missing link or an unknown name. The others are advice, such as a line too long for the page.

Each saved line keeps its short name because saved games know it by that name. The game also looks up 21 lines by name. Their words can change and the desk protects them from deletion.

## Text

Search for a word, a name or a field across the books you opened. Select a match to jump to the line or branch. Choose a file to browse by section. **Revert** restores the saved version of one field. An asterisk marks a file with unsaved edits.

Keep placeholders such as `{fee}`, status conditions such as `{?penalty}`, and the destination of a codex link such as `[[article|words]]`. Change the displayed words after the vertical bar. In `names.ron`, edit the name itself and use curly quotes for quoted names. The Wyrm’s full name must agree with its four pieces. Renaming a first-field adventurer can affect old saves because the game records the fallen by name.

`meetings.ron` has the first words with each speaker: up to 400 characters a line and 70 for the reply, which has one row. The game’s window grows with the line, also at the largest text size. Passing burglars and crews use `{greet}` and `{named}`, which come from `temperaments.ron`. `raids.ron` and `restock.ron` tell of rival crews: `{gang}`, `{leader}`, `{place}` and `{mound}` are filled in, and chalk marks stay under 40 characters. `leads.ron` has the clues of the quests and the greetings here, and its talk under **Branches**.

`cart.ron` holds the prologue. Start with **Ride** or choose **Index** to review the three lessons. Each page previews the speaker, the tip and the looter’s replies together. Use the arrow beside a reply to follow it. **End** closes the conversation in the game. You can edit the words while the destinations stay fixed. Keep `{looter}`, `{field}` and the keys in braces. The preview shows default keys and the game uses the player’s bindings.

The editor replaces only what you change. Comments, order, line endings and every other line of a file stay as they were.

## Checks for contributors

Run `node --test tools/dialogue/test.js` from the repository root with Node.js 20 or later. It also compares `vocabulary.js` with the Rust source, so a new speaker, condition or effect in `talk.rs` has to be described there. It checks that every text book is covered, edits and reopens each one, and exercises quest data and save conflicts. Run `cargo test -p dungeon_core --lib talk::` to check the conversations with the game's loader.
