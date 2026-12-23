# Dialogue desk

Open [index.html](index.html) directly in a modern browser from this checkout. The editor runs offline and uses the game’s portraits. It needs no web server or installation.

![Writing a first meeting alongside its in-game portrait](editor.png)

1. Choose **Open text folder** and select the project’s `data/text` directory. The folder picker may call this an upload. Files stay on the device. **Open RON** also accepts one or several files, and you can drop files into the window.
2. Select `meetings.ron`, then a speaker. Write the opening line, the player’s optional question and the speaker’s answer. The game supplies its existing choices and any quest or trade details. A first meeting belongs to a particular speaker, so choose someone the looter has yet to meet when testing.
3. The preview follows your edits. Change **Preview looter** to test a long name. Aim for 156 characters per spoken line and 70 for a single-line reply. These are writing guides. Check the actual layout in Godot.
4. Choose **Save as…** or press **Ctrl+S** (Mac **⌘S**). Save each changed book separately. An asterisk marks other files with unsaved edits. If your browser downloads the file, put the copy under its original name in `data/text`. **Revert** restores one field.
5. Restart the debug game to read changes to `meetings.ron` from this checkout. Run `cargo build` after editing other books. Rebuild exports for all text changes.

## Names and slots

Use `[camp]` for a name from `names.ron`. Open the folder or include `names.ron` to enable the name picker, spelling checks and substitutions. Include `camp.ron` for camp speakers’ names. Both files are read locally.

First meetings use `{name}` for the speaker and `{looter}` for the player. Keep `{fee}` in the guide’s quotation. The preview uses a sample fee of 10 silver and role labels when a name depends on the save. Changing preview text never changes rules or prices. Passing burglars and crews use `{greet}` and `{named}`, which come from `temperaments.ron`.

## Other dialogue

The file selector also opens `conversations.ron`, `camp.ron`, `tutorial.ron`, `varashi.ron`, `story.ron`, `burglars.ron`, `hired.ron`, `temperaments.ron`, `keepers.ron`, `parley.ron`, `voices.ron`, `whispers.ron`, `leads.ron`, `elven.ron`, `blade.ron`, `below.ron`, `gate.ron` and `deep_talk.ron`. These show the selected line with its runtime slots. Keep each slot, including repeated uses. You can move it within the line.

For rival expeditions, open `raids.ron` to write warnings and stories about failed, partial or successful raids. Open `restock.ron` for camp gossip, changes in rooms and chalk marks. The game fills in `{gang}` with the crew’s name, `{leader}` with its leader, `{place}` with the destination and `{mound}` with a description of a barrow. Keep chalk marks under 40 characters including the name. The question that prompts these stories is in `conversations.ron` under **General**.

Open `leads.ron` for the quests the camp gives: the clue for each stage, and the talk that moves it. Each section is one exchange, with what the looter says (**Ask**), and what comes back (**Answer**). A few also leave a page in the journal (**Page**). The portrait shows who is speaking. Which exchange follows which, and what each one asks for, stays in the file and is not shown here.

The editor replaces only quoted values in the existing records. It preserves keys, IDs, comments, checks, control bindings, whitespace and unchanged escape sequences. Type quotes normally. Saving escapes them for RON. To add game logic or new speakers, change the relevant Rust and data definitions. The editor understands the syntax used in these dialogue files, including `//` comments and ordinary quoted text. It rejects unsupported syntax.

## Checks for contributors

Run `node --test tools/dialogue/test.js` from the repository root with Node.js 20 or later. Run `cargo test -p dungeon_core --lib meetings::` to check the first meetings with the game’s loader.
