# Dialogue desk

The editor for everything people say in the game. It is a page of its own, outside the game. Open [index.html](index.html) from this checkout in **Edge or Chrome**. It works offline and needs no installation.

![The map of a conversation, with one line open beside it](editor.png)

1. Choose **Open game folder** and pick the checkout, or its `data/text`. The browser asks once whether the page may change files there.
2. **Branches** has the conversations that branch. **Other lines** has every other line.
3. **Save** (Ctrl+S) writes what you changed into the folder. If a file was changed by something else in the meantime, it asks first.
4. Start the debug game again. It reads `leads.ron` and `meetings.ron` as it starts. After changes to other files, run `build.bat`. A release needs a build for any change.

Firefox and Safari cannot write into a folder. There, Save downloads the file, and you put it into `data/text` under its own name.

## Branches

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

**Play** runs the conversation as the game would. It remembers what was said and moves the regard. Under *What is true in this trial* you set how far the quests are. *Show replies that are not offered now* says what each one waits for. **Play from the chosen line** sets things up so that this line can be said.

**Problems** lists what is wrong. The red ones would make the game refuse the file, so they keep it from being saved: a line nothing leads to, an empty answer, a link to nowhere, a name that does not exist. The others are advice, such as a line too long for the page.

What it cannot do, because it takes a change to the rules: add a person, a new kind of condition, or a new effect on a quest. A line that was saved keeps its short name, as saved games know it by that. Eighteen lines the rules look for by name can be rewritten but not deleted.

## Other lines

Choose a file, then a speaker or section. These lines have a fixed place in the game, so only their words change. The preview follows your edits. Keep the slots in braces, such as `{fee}`, which the game fills in. An asterisk marks a file with unsaved edits, and **Revert** restores one field.

`meetings.ron` has the first words with each speaker: up to 400 characters a line and 70 for the reply, which has one row. The game’s window grows with the line, also at the largest text size. Passing burglars and crews use `{greet}` and `{named}`, which come from `temperaments.ron`. `raids.ron` and `restock.ron` tell of rival crews: `{gang}`, `{leader}`, `{place}` and `{mound}` are filled in, and chalk marks stay under 40 characters. `leads.ron` has the clues of the quests and the greetings here, and its talk under **Branches**.

`cart.ron` holds the prologue. Start with **Ride** or choose **Index** to review the three lessons. Each page previews the speaker, the tip and the looter’s replies together. Use the arrow beside a reply to follow it. **End** closes the conversation in the game. You can edit the words while the destinations stay fixed. Keep `{looter}`, `{field}` and the keys in braces. The preview shows default keys and the game uses the player’s bindings.

The editor replaces only what you change. Comments, order, line endings and every other line of a file stay as they were.

## Checks for contributors

Run `node --test tools/dialogue/test.js` from the repository root with Node.js 20 or later. It also compares `vocabulary.js` with the Rust source, so a new speaker, condition or effect in `talk.rs` has to be described there. Run `cargo test -p dungeon_core --lib talk::` to check the conversations with the game's loader.
