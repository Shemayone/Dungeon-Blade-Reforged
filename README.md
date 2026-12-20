# Dungeon Blade Reforged

A remake of [Dungeon Blade](https://github.com/Shemayone/Dungeon-Blade-old-GML-project), a top-down barrow-looting roguelike first prototyped in GameMaker Studio 2, now written in Rust on Godot 4.

What is left to build, in order, and how to work on the code: [the implementation handout](docs/HANDOUT.md).

![A looter facing the crowned dead on the title screen](docs/title.webp)

## Starting a looter

The [prologue](docs/intro.webp) plays when there is no save or record of the fallen. Click or press Enter, Space or Esc to skip it. Choose **Prologue** on the main menu to see it again. **Continue** appears if you have a living looter.

Choose **New looter** and click a portrait or use ↑ and ↓ to pick a background. **Blank slate** leaves all 40 points to spend. Use − and + to trade ratings, hover over a skill to see what it does, and check the effect on your chances of forcing a door. **Reset** restores the selected background's ratings.

![Barbarian, starting kit, ratings and animated preview in character creation](docs/creation.webp)

Type a name or choose **Reroll**. Press Enter or click **Begin** to [set out for the barrows](docs/loading.webp). If points remain or a living looter would be replaced, choose **Confirm** to proceed. **Back** returns to the menu with your save intact.

![The eight backgrounds and the blank slate, shown at twice their pixel size](docs/looters.png)

![The nine people you can trade or talk with in camp, from Garrow Pell to the veiled buyer](docs/camp-folk.png)

![Barrow on the surface](docs/barrow.png)
![Underground tomb](docs/underground.png)

## State

This first version ports everything the GameMaker prototype could do:

- 100x100 grid map with a surface level and an underground level
- Barrow generation: mound on the surface, entrance hall with a sarcophagus, side room behind a door with random chests and swords
- 8-direction movement, stairs between levels, doors that block until opened
- Structures (statue, chest, sarcophagus, door) and items (sword, torch, chainmail, bag) on tiles
- Left click for the default action, right click for a menu (Examine, Open, Close, Take, Take all)
- Inventory with 8 equipment slots, a grid bag and grid chests, with drag and drop between them and onto the ground

It also has the first parts of the tabletop ruleset from the design sheet:

- Six attributes with three skills each and their cumulative point costs (`dungeon_core::rules`), shown with C
- The full item list with inventory sizes, plus metal (copper to magical alloy) and condition (rusted to pristine) for metal gear
- Tombs hold random finds, and sarcophagi open and hold loot

Milestone 1 of the [implementation plan](https://claude.ai/artifact/SqBhxzysRsunSSRD2BVfqc), clock and actors, is in:

- The player and creatures are one `Actor` type in an arena, with a scheduler that decides who acts next by speed and action cost (100 ticks to a turn)
- Everything the player does goes through `World::perform(Action)`, which charges the action's time, lets everything else act, and returns `Event`s for the front end to play back
- Walking, waiting, opening, taking and moving items each cost a turn. Looking, dropping and rearranging one container are free, and a failed action costs nothing
- Rats wander the surface and the first barrow, and only move when the player does
- A recorded list of actions on the same seed replays to the same world state

Milestone 2, sight and light:

- Field of view by symmetric shadowcasting (`fov.rs`): walls, mounds and shut doors block sight
- Torches (360 turns, 5 cells bright and 2 dim) and oil lamps (1,440 turns a flask, 4 cells bright and 2 dim) burn down turn by turn, in the hand or lying on the ground. A burnt-out torch is gone, and a flame put in the pack goes out
- Underground is black without a light, apart from the cells next to the looter. What has been seen is remembered and drawn dimmed
- A day is 3,600 turns of light, with dusk over the last 120, then 5,040 turns of night on the surface

Milestone 3, checks and character creation:

- Checks (`check.rs`): 2d6 plus attribute plus skill plus modifiers against Easy 8, Standard 10, Hard 12, Severe 14 or Heroic 17, with criticals on double sixes, fumbles on double ones, degrees of success and supporting skills. The log prints every roll in full
- Derived values: stamina pool, carry limit, wound threshold, initiative and Nerve
- Eight backgrounds (`background.rs`), each a spend of the 40 creation points and a starting kit: thief, ranger, warrior, knight, barbarian, mage, sorcerer, gravedigger. Or spend every point by hand
- A character creation screen with the cost of each step, derived values that follow, and a generated name
- Stamina that is spent and comes back with rest
- The first real check: a stuck door is forced with Might against Standard, five turns and a point of stamina a try, with a crowbar or at -4 bare-handed. Walking into a door tries it

Milestone 4, combat and first enemies:

- Attacks (`combat.rs`, `fight.rs`): 2d6 plus attribute plus skill against Defence, which is 6 plus the better of dodge and parry, a shield, guarding, and less for each extra enemy, for wounds and for darkness. Every roll is printed in full
- Weapons with damage, speed, edge (edged, pointed, blunt), reach and two hands; armour that stops damage by location; metal and condition count
- Wounds (`wound.rs`): damage against the wound threshold gives a graze, a light, a serious or a mortal wound to head, body or legs, each with its own effect. Bleeding, dying over five turns per point of Brawn, bandages and treatment with Healing, and a rat bite that can carry sickness
- Strike, heavy blow, aimed blow, shot, shove, guard, step back, and pushing a failed roll for 3 stamina. Turning your back on an enemy gives it a free strike; a spear meets whatever steps up to it
- Three creatures with their own ways: rat packs that leave the hale alone and follow blood, bone-walkers that lie dormant and shrug off blades, shamblers that take hold and crush. They find their way to you (`path.rs`), give up, or break and run
- Death ends the expedition: the screen says what killed the looter and what they carried, and a new one begins

![A fight](docs/m04-fight.png)

Milestone 5, noise and behaviour:

- Every act has a loudness (`noise.rs`): a careful step 1, a walk 2, a fight or a forced door 6, a broken chest 7. Sound loses a point a tile, three more through a shut door, six through a wall, and reaches whoever is left within hearing
- Creatures have states of mind (`ai.rs`): dormant, idle, patrolling, guarding, investigating, hunting, fleeing, returning. They come to look at a noise, linger, and go home; they hunt on sight, call the others, open doors that are not stuck, and give up when the trail is cold. A mark over each shows whether it is looking or hunting
- Sneaking costs time and buys quiet: Stealth against a creature's alertness, worse with a light or in mail, better in the dark. Strike one that has not noticed you and it defends at 6, with the knife and dagger at their best
- The dormant dead look like heaps of bones until something shows otherwise, and stand when the goods of their tomb are touched
- Searching and listening (`explore.rs`): a glance takes in a room for free, a search takes five turns, and listening names what moves out of sight, with its direction and distance. A chest can be broken open with an axe or a mace, loudly
- The barrow answers noise (`wander.rs`): alarm rises with the loudest sound each turn and settles in quiet, and a check every fifty turns underground may bring something wandering in, or only a sign of it, from `data/text/signs.ron`
- Sound and art are wired in: the 96 synthesized sounds in `godot/audio` play where they happen (`audio.rs`), with an ambient bed for each place, and creatures and items use the generated sprite set in `godot/art`

![A forced door is heard](docs/m05-forced-door-is-heard.png)

Milestone 6, tools and obstacles:

- Long tasks (`task.rs`): work that takes many turns starts with one check, which sets how long it will really take, then runs by itself until it is done, the looter is spent, or something comes. Work done stays on the thing worked at, so a capstone half broken today is half broken tomorrow
- Obstacles and their answers: a capstone (pickaxe, loud; or crowbar, quieter and harder), a bricked wall (pickaxe), rubble (shovel or pickaxe), a buried entrance (shovel, most of a day), a portcullis and a sarcophagus lid (bare hands, better with a crowbar), a shaft (rope). Without the tool there is no way in. A mace will do for a pickaxe, badly, and suffers for it
- A rope stays where it is tied, is climbed both ways, costs twice the time and effort with a full pack, and can be taken up again
- Mounds are found in five states: open, sealed, buried, plundered, and collapsed into a hole. Three of the new ones keep a vault shut behind bricks, rubble or a grate
- Pace: careful (+2, twice as long) or hasty (-2, half as long) for anything attempted outside a fight. Working in the dark is -3. Resting is its own act
- Each tool has its own noise: the shovel 3, the crowbar 5, a lifted portcullis 8, the pickaxe 10

![Breaking a capstone](docs/m06-breaking-the-capstone.png)

Milestone 7, items and containers (first part):

- Every item has a weight and a price (`entity.rs`). Gear is priced by its metal and wear, grave goods by what they are made of: copper or clay, bronze, silver, gold. Coins go a hundred to a cell and weigh a stone a hundred; stones of a kind go ten to a cell
- The load (`carry.rs`): 10 stones and 4 more for each point of Strength and of Packing. Over that the looter is burdened (a step and a half, louder, -2 to Agility, no stamina back while walking); over half as much again, overloaded (two turns a step, a point of stamina every five steps, -4, no climbing); over twice, pinned until something is put down. Dropping the pack is free
- Grave goods are rolled when a burial is first opened (`loot.rs`): the rank of the dead sets how many rolls and their worth, the tier scales it, a d100 picks the type, and the state of the tomb sets the wear on metal. A stone lid may hide quiet bones, something that sits up, an empty robbed box, a crossbow, or a false bottom that a search finds
- More ways to goods than a lid: an urn opened, lifted and carried out whole, or smashed (loud, and what is breakable breaks); a coffin pried in 10 turns with a crowbar and 20 without; a niche gone through in 2 turns, or found under plaster by a search; a necklace taken straight off a statue; what a destroyed creature leaves behind
- A stone is an "uncut stone" until one look with Lore names it, or someone at camp does
- The pack window shows the load, and the weight and worth of what the pointer is on

![An urn smashed](docs/m07-urn-smashed.png)

Milestone 7, second part:

- Traps (`trap.rs`): thirteen kinds from the rules table, in the floor (pits plain, spiked and lidded, a scything blade, floor spears, a falling block, a dart wall, three gases, a falling slab) or built into a lid, a door or a seal (a crossbow, a ward). Found by a search or, at -2, by a glance in passing with light to see by; a spear or shovel held out at a sneaking pace adds 2. Disarmed with Crafting in ten turns, and a slip by three or more sets it off. Once known, a trap is not walked onto, only sneaked onto, forewarned
- Falls and falling stone ignore armour; blades and missiles do not. Out of a pit is a rope or a climb at Hard. Gas hangs three tiles wide for twenty turns
- Locks: a key that fits, picks with Crafting, or breaking. A spike under a shut door holds it against what follows, for a while
- The belt: two small things that come to hand without digging in the pack, the first each turn for nothing
- In the pack window a right click turns the held item on its side, and Shift with a click halves a stack

![A pit found and made safe](docs/m07-pit-found.png)

Milestone 8, first part:

- Data files: every item, metal, gem, creature, background and loot table is a row in a RON file under `data/` (`data.rs`), checked on load. A wrong row stops the game with its file and line
- Saving (`save.rs`): the whole world in one small compressed file, with a version, written on the stairs, every 300 turns, when leaving and at once on death. A save from a newer build is refused with a clear message. Dead looters are kept in a list of the fallen
- The main menu offers Continue, New looter, The fallen, Prologue and Quit. Escape during play saves and returns to it
- A workflow runs the tests on every pull request

![The main menu with a saved looter](docs/m08-menu-continue.png)

Milestone 8, second part: the looters' camp.

- A new looter wakes in camp with the silver of their background. The camp is its own map (`data/camp.ron`): alehouse, smithy, outfitter, fence, bonesetter, hedge witch, the old diggers' table and your own tent with a chest for what you leave behind
- Walk into someone to deal with them (`camp.rs`, `camp_ui.rs`). The smith and the outfitter sell, the fence buys anything, names stones and keeps your coin for a fee, the smith buys sound arms and mends worn ones, the witch sells draughts and takes dread off
- One Bargain roll with each trader on each visit moves their prices within bounds
- The bonesetter heals for silver and nights; nights in camp are nights the barrows have to themselves
- A place by the fire, a bed or a room; a meal; drink and dice, songs, the bath-house, a feast. Silver spent on entertainment becomes development points, and points raise skills and attributes at the alehouse. A critical success in the field is a lesson that takes two points off the next step in that skill. Doubles on a night of drink and dice are remembered: robbed, a brawl, a debt, a friend, a wager won, a legend
- The old diggers sell rumours about mounds, true about as often as they cost. They are kept on the character sheet
- The signpost by the south gate is the trail to the barrows: 300 turns each way, during which nothing in the field moves

![The smith's list](docs/m08-smith.png)

![An evening at the alehouse](docs/m08-alehouse.png)

Milestone 9, first part: the field itself.

- A game is now played on a generated field of 360 by 240 tiles: about a hundred mounds set on a loose lattice, each a cairn, a barrow or a great barrow, and each sealed, buried, plundered, fallen in, or only a heap of marker stones.
- Under every mound is a crypt built from the hand-drawn chambers in `data/stamps/crypts.ron`: an entry under the mouth and further chambers hung on its exits, with passages and crossings between. Burials, goods, traps, hidden flagstones and whatever still walks there are set in the chambers' sockets.
- Bog lies toward the edges, standing stones and scrub between the mounds, and the trail from camp comes in from the south.
- Each mound's crypt is a place of its own: the noise made in one stirs that one.
- A field is made in about a quarter of a second and checked before it is used: every mound can be walked to from the trail and every chamber reached from its mouth. Saves are version 3; older saves are refused with a plain message.
- The small field of the earlier milestones is kept for the scripted runs.

![A sealed great barrow](docs/m09-sealed-barrow.png)

![A plundered crypt by torchlight](docs/m09-crypt.png)

Milestone 9, second part: the maze.

- Under a maze field lies a third level: ten to twelve districts on a grid of 80-tile cells, joined by a spanning tree and a few more links, each with a door or an open arch at its threshold.
- A district's tier grows with its distance from the trail, and its theme is dealt for its tier from `data/districts/`: ossuary galleries, kin vaults, keepers' quarters, drowned halls, warriors' rest, old diggings, shrine, kings' row.
- Each theme's layout recipe cuts the corridors (spines, galleries, halls with rooms, rings, an axis, causeways over water, an avenue with courts, wandering cave tunnels). Rooms and side crypts from the theme's stamps are hung on the corridors and on each other, and filled by the theme's table of what rooms hold.
- About a dozen mounds have a stair in their crypt that comes down on a landing in the maze, on the same tile.
- Districts are drawn in their own stone, name themselves when first entered, and show in the status line.
- A field with its maze is made in about a third of a second. Saves are version 4.

![A landing in the kin vaults](docs/m09-maze-landing.png)

![A family vault in the next district](docs/m09-maze-vault.png)

Milestone 9, third part: a field that is checked before anyone walks on it.

- Ten checks in `rust/dungeon_core/src/validate.rs`, each a function from a field to what is wrong with it and each with a test that breaks one thing: mounds counted and reachable, crypts whole, eleven to thirteen stairs that land, every floor of the maze reachable, districts and rooms counted, loops and dead ends and open floor, two to four ways out of a district, danger that rises away from the trail. A field that fails is rolled again.
- `tests/gen_seeds.rs` makes two hundred fields in a release build: all sound, about one in twelve on its second roll, the slowest in a second. `tests/economy.rs` holds that deeper districts are richer and deadlier.
- The maze is fuller: side passages are cut for rooms that found no place, large rooms go in first, cross passages give every district its loops, and passages left leading nowhere are filled in. A field now has about 335 rooms and 280 side crypts in eleven or twelve districts.
- Each stage of the generator draws from its own stream, so a change to what fills the rooms leaves the walls where they were.
- Only creatures within sixty tiles of the looter, in a place whose alarm is up, or after something take turns. The rest are parked and take one coarse step every hundred turns (`sim.rs`).
- A new looter's field is made on another thread while a screen names the stage it is at. Saves are version 5.

![Waiting while the field is made](docs/m09-on-the-trail.png)

Milestone 9, fourth part, first half: gates, the pit and the rules of a district.

- What stands between two districts is dealt from a table weighted by both themes: an open arch, a door (a third of them stuck), a bricked wall, a fall of rubble, a hidden door, a flooded stretch, a portcullis or a locked seal. The ways that hold the maze together only get what a pickaxe, a shovel or wet boots get through; a share of the other ways is hidden. An eleventh check holds a field to that.
- Somewhere the moor has fallen in over the maze: a pit that a rope goes down, and one of the ways in that the field counts.
- A district sets its own rules from its theme file: how far noise carries, how fast a flame burns, how often wanderers are rolled, draughts that put a light out, how much dread it adds, how many braziers still burn, and whether the roof comes down when a wall is broken or rubble cleared.
- Saves are version 6.

![A fall of rubble between two districts](docs/m09-gate-rubble.png)

![The pit in the moor](docs/m09-pit.png)

Milestone 9, fourth part, second half: the map, the way back and the ground in chunks.

- M unrolls the map of the level the looter is on: everything seen, from the whole field down to a district in four steps of zoom, with the names of districts walked, mounds as they were found, stairs and shafts, chalk marks, notes and a pin for every mound the diggers have talked about.
- Enter on the map walks the looter to the cursor by the way they know, a step a turn over remembered tiles only (`travel.rs`). A creature coming into view, a noise, a blow, a wound, a failing light, dusk or anything else worth a line in the log stops the walk, and so does any key. The walk never steps into something standing unseen in the dark.
- K chalks a mark on the stone underfoot, with or without words; it is drawn in the world and on the map, and read in passing. A stick makes twenty marks. N on the map writes a note that costs no time, and Delete strikes it.
- The ground is drawn in chunks of 24 by 24 tiles that are kept until a tile in them changes or is seen for the first time (`chunk.rs`); only what moves, what stands on the ground and the dark are drawn every frame.
- Saves are version 7.

![The map, with a note and the way back](docs/m09-map.png)

![A chalk mark on the stone](docs/m09-chalk.png)

Milestone 10, first part: the roster as data, and the dead of the first two depths.

- All twenty-three creatures of the bestiary are rows in `data/creatures.ron`, each with its family (vermin, risen, spirit, construct, living), group size, dread and traits. Those of the later parts are in the file and the code knows them; until their rules are written the generator sets bone-walkers and shamblers in their places.
- Grave beetles come to a light and lose interest when it goes out. Ghouls numb with every wound (2 off Agility for 60 turns, and at nothing the looter lies paralysed for 10) and a second ghoul comes round to another side. Scavengers chew through a rope left tied.
- Three kinds lie in wait instead of standing about (`roster.rs`): the bog-dead under shallow water, a crypt spider over a door of a dry room, a niche lurker among the bones of one niche wall in six from depth 2. Passing within a tile is a Detection check at Hard; seen, it only rises, unseen it strikes at a flat Defence of 6. A crowbar, shovel or pickaxe in the hand goes into a niche first and takes the ambush.
- Spider venom is a poison: weak (Brawn at Standard every 10 turns for 100, a point of stamina on a failure) or strong at depth 3 and below (Brawn at Hard every 50 turns for 300, a wound). The camp's healer ends it, and so does an antidote from the pack (T).
- Grave mold grows on goods in damp tombs and is plain to see. A hand on the goods bursts it: Brawn at Hard or spore lung, which takes 4 off the stamina pool and makes every step louder with coughing, until the healer sees to it. A flame held to it for 3 turns burns it away, with any linen or parchment under it.
- Stone turns edges and points (3 off, unless it is a pickaxe) and plain weapons pass through spirits; both are in the rules for the parts to come.
- Saves are version 8. Older saves are refused with a message.

![Grave mold on a coffin in the Drowned Cisterns](docs/m10-mold.png)

![A ghoul and a shambler come to look](docs/m10-ghoul.png)

Milestone 10, second part: dread, spirits and the dead that guard something.

- Dread is now a meter with consequences (`dread.rs`). It rises at the first sight of each group of the dead or of spirits (Guts against the creature's tier, Easy to Heroic), by a point for every 30 turns with no light at all, from a restless tomb and from living through a mortal wound. It falls by a point for every 200 turns of daylight on the surface, and at camp as before. Nerve is 6 plus twice Willpower plus twice Guts.
- At half of Nerve the looter is shaken (-1 to Willpower checks, and whispers in the log); at three quarters haunted (-1 to every check and attack, and sounds in the log that are not there). At Nerve they drop what is in their hands, scream at loudness 7 and run for the way in for 3 to 8 turns, and dread falls to three quarters. A second panic in one expedition takes a point of Nerve for good. Guts 4 shrugs off the sight of the lesser dead; Guts 6 turns panic into one frozen turn.
- The mourning shade (`spirit.rs`) goes through walls, senses the living within 10 tiles (through stone if they are shaken), puts out torches within 3 tiles at once and lamps on the toss of a coin each turn, and strikes only in the dark, past armour, for 2 dread a hit. Plain weapons pass through spirits; a lit torch in the hand does half damage and the old alloy all of it.
- Organ jars rattle when lifted. One that breaks in a hasty Take all may loose an urn swarm: a cloud that makes no attack, takes 2 stamina and gives 1 dread to whoever stands in it each turn, and fades after 60 turns.
- A wight (`guardian.rs`) owns the goods laid within 3 tiles of its tomb. Whoever carries one is hunted without needing to be seen, and no soft step shakes it off; goods put down end the hunt, and the wight carries them home. Its wounds take 2 more stamina and a point of the stamina pool until a night's sleep at camp. Its tomb is colder than the passage.
- The masked dead sleeps through noise and looting while the mask is on. Taking the mask (silver or gold, 2 by 2 in the pack) wakes it at once, and it wants the mask back the way a wight wants its goods.
- A stone warden wakes when the looter comes within 4 tiles in plain view, never goes more than 7 tiles from its plinth, and leaves the two cut stones of its eyes when it is broken.
- Saves are version 9.

![A stone warden steps down from its plinth](docs/m10-stone-warden.png)

![The mask is off, and the dead want it back](docs/m10-mask-taken.png)

Milestone 10, third part: whisperers.

- A whisperer (`haunt.rs`) is a ghost that cannot be fought. It is not a creature on the map but a thing the world keeps: it has a name of its own, stands on the nearest tile in view that the light does not reach, and comes to the looter's shoulder when there is no light at all. One follows at a time.
- It comes on a wandering result (86 to 95 on the table), or with a piece of note that is wanted back. Every storied piece remembers the tomb it was laid in; the first time one is carried off, one in three turns out to be wanted, and its owner comes with it.
- About every 100 turns it speaks (70 when the looter is shaken, 40 when haunted), by a d6: a true thing about what lies within 24 tiles (an armed trap not yet found, something waiting out of sight, grave goods, a hidden door, the way up, whether a tomb is restless), a second true thing or a lie when the looter is haunted, a lie that points the wrong way, its own name or its piece, a looter of this save who died here before, or nothing. What it says is written in a colour of its own in the log, from `data/text/whispers.ron`.
- After a hint, the better of Lore and Empathy is rolled at Standard. A success says whether it spoke true; a failure leaves the looter to guess.
- Being followed costs a point of dread every 150 turns, and the dark costs two points where it cost one.
- One that came wandering stops at the door of the next district. One that came with a piece follows anywhere until the piece is laid back within a step of its tomb, which also takes 2 dread off, or is left behind. At camp the fires send it away and the piece is the looter's to sell; one in six follows there instead, stands by the bed so that a night's sleep takes no dread off, and goes out again with the looter unless the witch's cleansing lays it.
- The whispers of the shaken and the false sounds of the haunted now come from the same text file.
- Saves are version 10.

![A pale shape at the end of the passage, and what it said](docs/m10-whisperer.png)

Milestone 10, fourth part: looter gangs.

- The living dig here too (`faction.rs`). A gang is three to five rival looters and a leader, with a name, a light of its own and a tomb in mind. The maze sets one in a district whose theme has them, and the wandering table brings one in on 76 to 85.
- A gang that sees the looter within 8 tiles rolls its mood: wary 40 in 100, greedy 25, friendly 15, hostile 15, desperate 5. What earlier gangs had from the looter moves the roll by 10 a point, from -3 (a robber of the living) to +3.
- A list opens with what can be tried. The wary ask a question: Empathy at Standard keeps it at talk, and failing turns it into a toll; 3 silver a head smooths it over without a roll. The greedy name a toll of a third of the purse, 10 silver at the least: Bargain against the leader halves it once, paying buys a truce, refusing is steel. A threat is Empathy against the leader and their numbers, and ends in their going or in a fight. The desperate have someone bleeding: Healing at Standard makes a friend of the gang and of every gang after it. The hostile do not talk, and whoever they saw first is taken unawares.
- A bargain kept is +1 to the looter's name among the gangs, a threat or a blow at those who had not agreed to anything -1, a blow at those under truce -2, breaking them -1, mending their hurt +2.
- A gang holds or breaks as one, at morale 7, or 5 with its leader down. Broken, it goes out the way it came in good order and remembers. The fallen leave 5 to 30 silver and their share of what the gang has taken.
- Left alone, or under truce, a gang walks to the nearest unopened burial it can reach, works at the lid for 40 turns, which can be heard, and leaves it open and robbed. Then it goes up. Under truce it says where it is bound, so it can be followed, or beaten to the tomb. A friend is also told what to keep clear of.
- Walking into one of a gang that is not at war is talk, not a blow. Striking one from the list of targets still works, and is remembered.
- Saves are version 11.

![A toll, haggled down](docs/m10-gang.png)

Milestone 10, fifth part: the field goes on without you.

- Every return to camp is a restock (`restock.rs`). Each room the looter walked through and left with nothing standing in it rolls once on a hundred: 1 to 60 it stays as it was left, 61 to 75 something new has moved in from the district's own table, 76 to 85 something new that brought goods from elsewhere, 86 to 95 rival looters have been through, and 96 and over the room itself has changed. A room within 20 tiles of a lair, or 12 of the standing dead, adds 15. A room with a door the looter spiked takes 15 off.
- Rivals take everything that was left, open what was shut, and chalk the wall. One time in four one of them is still there, with a dagger, 5 to 30 silver and sometimes a torch and a coat.
- A changed room has fallen in (rubble on a quarter of its floor, to be cleared like any other), stands under shallow water, or has a wall broken through from the room beyond.
- The first time the looter comes back into a room that is not as they left it, the log says so.
- The dead spread: at each restock one to three burials that lay quiet, the deepest first, have something standing by them. About one restock in six a district of the maze rises a tier.
- Two to four other gangs work the field out of the same camp. At each restock a gang opens one to three mounds near its own digging, and goes first to one whose capstone somebody else has already broken. It kills about half of what guarded the crypt, may leave one of its own there (5 in 100 a tier), strips every chamber, leaves the mound plundered with its mark chalked at the mouth, and sells to the fence, who then pays less for the kinds he was sold. The camp says who opened what, and the journal keeps it.
- A gang of three or more tries the maze about one restock in eight and half of those do not come back: their gear lies in a room of a deeper district and they stand there still. A gang down to one is finished, and new gangs come to keep at least two in the field.
- A gang met under the earth is one of the camp's own while any is free to be. Cut down to the last, it does not dig again.
- Saves are version 12.

![The camp's talk after a day away](docs/m10-restock.png)

Milestone 10, sixth part: tomb cultists and the scavenger.

- A gang is now one kind of band (`faction.rs`, `band.rs`). The other two are a cell of the cult and a lone scavenger. All three are met, spoken with and fought through the same list on the screen.
- Tomb cultists keep a rite in cells of three to six, one cell to a district and up to three about a shrine. Fresh candles burn where they keep, and their chanting carries 30 tiles every 40 turns. They do not go after tombs.
- How a cell takes the looter follows what the cult makes of them, from -3 to +3. At -2 or worse it attacks on sight, at +2 or better it welcomes. Between, it rolls: hostile 30 in 100, an offering demanded 20, wary 45, one of them hurt 5, moved by 15 a point. An offering made is +1, a blow at those who had not agreed to anything -1, a blow under truce -2, breaking them -1, mending their hurt +2. What the gangs make of the looter is a separate score.
- One cultist in three knows a rite. At war, such a one throws black fire for 5 damage at 2 to 6 tiles, once in 5 turns for the cell, and raises the fallen: three turns of speaking over remains or a dead looter within 4 tiles and it stands as a bone-walker, with what it carried left where it lay. A blow at the speaker breaks the words. A cell raises three at most. Cult morale is 8.
- A cell at truce sells healing draughts, antidotes, oil and torches at 150 in 100 of their worth (120 to a friend), and buys the three dearest grave goods in the pack at 50 in 100 (60 from a friend), while its own 30 to 120 silver lasts.
- A scavenger carries no light. Within 20 tiles it creeps up on the looter; within 12, unseen, its traces are found (boot prints and a snuffed candle stub). Beside the looter it tries the pack: Detection at Standard, or Hard if it was not in view. Unnoticed, it takes the dearest one-cell thing and runs, and is gone for good once out of sight. Noticed, it gives up on 2d6 over 5 and otherwise runs with nothing.
- Morale 5. Hurt and broken, it gives up five times in six. Walking up to one before it strikes makes it give up at once. A scavenger that has given up hands back what it took, tells one true thing about a mound for 5 silver (it goes in the journal), and can be let go. Killed, it leaves a dagger, 2 to 12 silver, one tool, up to three small finds and anything of the looter's.
- Saves are version 13.

![A cell of the Red Thread, trading](docs/m10-bands.png)

Milestone 10, seventh part: hired help.

- The hiring post takes silver for five trades (`hire.rs`, numbers in `data/camp.ron`, lines in `data/text/hired.ron`): a torchbearer at 5 a day, a porter at 8, a digger at 12, a lore-reader at 20 and a man-at-arms at 25 and a tenth of what the fence pays. Pay is by the day, in advance. A looter keeps half their Empathy in hands, rounded up, three at most. Men-at-arms come only once the camp has its palisade.
- A hand walks the trail with the looter, follows two tiles behind, and comes up and down by the way the looter went. O opens the orders: follow, wait here, hold this spot, dig that, carry this, go back to camp. An order is talk: two turns and as loud. Walking into a hand changes places.
- The torchbearer's torch lights the way with both of the looter's hands free, and carries 10 stones. The porter carries 30 in a pack that is opened from beside them. A hand close by is +1 on the opening check of a job. A digger close by makes a job of toil two thirds as long, and told to dig, clears rubble, a bricked wall, a capstone or a buried entrance alone in the plain time. A lore-reader's Lore of 4 stands in for the looter's when naming a stone or reading a ward, and they point out a ward within two tiles before it is trodden on. A man-at-arms goes to meet what comes for the looter and holds a spot when told.
- Each hand makes the noise of a walker. A creature that finds a hand in its way strikes at the hand, one time in three even with the looter in reach, and what goes to light goes to the torchbearer. Hands have the Defence and hits of their table and die of them. The body lies where it fell, with what it carried beside it, and can be raised like any other.
- Nerve is two dice against morale (5, 6, 6, 5, 8): at the first sight of anything of the third tier, when the looter takes a serious wound, when another hand dies, and at the way down past the crypts, where the lore-reader stops whatever the dice say. A hand that breaks runs and is gone in six turns. One in three of those is never seen again, with the pack.
- A hand near a dying looter tries once to stop the bleeding: their Healing at Severe.
- Home again the hands set down what they carried and are paid off. A day past the one paid for is owed at double. The kin of a dead hand are owed ten days of pay. Leaving camp with that unpaid shuts the post for three visits. Three expeditions prove a hand: +1 morale and a silver less a day. A feast, and a name in the camp, each take a silver off as well.
- A scavenger that has given up can be hired to carry at Empathy, Hard, for half a porter's pay. One in six of them leaves with the pack when out of sight.
- Saves are version 14.

![The orders for a hired torchbearer](docs/m10-hired.png)

Milestone 10, eighth part: the deep dead.

- Three creatures of the fourth tier have their own rules (`deep.rs`) and are placed in the maze in place of their stand-ins. They are in the districts of the middle and far rings; the near field stops at the second tier.
- The wraith is a spirit: plain steel passes through it, and it walks through walls. Frost on the stone is seen within 8 tiles. Any wound it takes sends it back into the stone for 20 turns, and it comes out by a wall near the looter on another side, hurt as it was. Its touch is not turned by armour, and each serious wound it gives takes a point of Endurance until a night at camp: 2 off the stamina pool and 1 off the wound threshold, never below Endurance 1.
- The blood-bound come in twos to fours, have no morale to break, and mend a Hit each time they wound. Any aimed blow with an edge that lands cuts the red thread at the wrist and does no harm: the thrall is itself again, fights no more, and can be questioned once for a digger's word about a mound before going for the daylight.
- The bone heap strikes the looter and every hired hand beside it each turn. A hit throws the looter down for a turn unless Might at Standard holds. It takes in remains, a dead looter or a heap of bones it lies on for 2 Hits each. A burning torch in the hand does double damage to it, and to anything else that burns.
- Where a bone heap lairs the generator stands a ceiling prop in a passage within 40 steps, and only where the passage has a way round. Knocking it out is Toil at Standard, 20 turns, 3 stamina, with a pickaxe, a crowbar or a mace; the work goes on with something in sight and stops only for a blow. The roof comes down on the prop's tile and all within two on the far side of the looter: what stands there is destroyed, what lay there is buried, and the tiles are rock for good.
- The hired hands, the pillar, the throne and the loose flagstone are drawn with their own sprites.
- Saves are version 15.

![A ceiling prop under a cracked lintel](docs/m10-deep.png)

Milestone 10, ninth part: barrow lords.

- The lair of every great barrow of the second tier or deeper, and of a maze district whose theme lists one, holds a barrow lord (`lord.rs`) with a guard of 2 to 4 bone-walkers in mail (2 Hits more than their kind).
- A lord has a name out of the names of the dead. Within 12 tiles of its hall the name is read on the lintels.
- A lord has one bane: bronze, its own sword (a steel sword of note laid in a tomb outside the hall), its true name, or water where there is water near. Met with its bane it is 3 easier to hit and takes double damage after armour. The true name is said from within 6 tiles with Lore at Standard and lasts the fight; a lord whose bane is water will not step into it.
- The bane is written twice. A testament stone stands by a wall within 30 steps of the hall: reading it gives the name, the bane, where the sword lies, and the warning about the door, and is always true. At camp, one rumour in three is of a lord while there is one to tell of: tavern talk gives the name and the mound, a digger's word gives a bane that is right as often as that tier of rumour is.
- A lord notices anyone who steps into its hall. When it does, a slab drops in the nearest doorway (Might at Hard, 40 turns, 6 stamina to heave up; a crowbar helps). A bundle of spikes left on that threshold jams the slab at the cost of one spike.
- Destroyed, it leaves a piece of note where it fell and takes 5 off the looter's dread.
- Saves are version 16.

![Shut in with a barrow lord and its guard](docs/m10-lord.png)

Milestone 10, tenth part: the hands of the lich.

- A maze field whose districts reach the fourth tier holds one hand of the lich (`hand.rs`), seated in the largest lair of its deepest district that has no lord in it. Near fields stop at the second tier and have none.
- It is one of three, chosen by the field: the marshal with a guard of six bone-walkers in mail, two of which walk to the doorways of its hall and hold them; the hierophant with three bone-walkers, which every third turn in sight of the looter snuffs a light within 8 tiles, raises a body lying near as a bone-walker, or throws black fire for 8 at 2 to 8 tiles; and the seneschal with two shamblers and two bone-walkers in mail, which pays every gang on the level that is not a friend to hunt the looter the first time its dead see them.
- It commands the dead of its district and the districts joined to it. They strike at +1, shown in the roll as "the hand's command", and when one of them sees the looter the others within 30 tiles go to look.
- Its name is kept in a jar of black stone under a flagstone in one of its districts, in a room behind a bricked wall, a secret door or a portcullis where there is one. A search beside it finds it; found, it can be smashed, which is loud, and the hand comes.
- Destroyed, it leaves a royal piece of note (the seneschal leaves 20 to 40 gold coins as well), says which district its jar is in, and takes 5 off the looter's dread. With the jar whole it stands again three restocks later. While it stands, each restock turns 1 to 3 quiet tombs in the joined districts restless.
- Saves are version 18.

![A seneschal of the lich takes notice](docs/hand-roused.png)
![The jar under the flagstone](docs/hand-jar.png)

Milestone 11, first part: rites, their prices and the marks they leave.

- Rites are rows of `data/rites.ron`, performed with Witchcraft (`rite.rs`). There is no mana: a rite takes its price whether it works or not. A critical halves a price that can be halved. Z opens the list of rites known and scrolls carried.
- The six prices: blood (a light wound), nerve (dread), an offering (grave goods worth 50 silver for each tier of the place, burned; the cheapest that covers it are taken, and coin does not count), attention (a sound only the dead hear), years (a point of an attribute the looter chooses, for good) and a mark.
- The eight starting rites: Corpse-light (a cold light of radius 4 for 900 turns, both hands free), Speak with the dead (one of four questions to a body in reach, answered truly: it marks traps, shows hidden places, puts the stair on the map, or names what waits in the rooms round about), Ward the threshold (600 turns in which the dead up to the tier of the looter's Witchcraft cannot step onto a doorway), Still the restless (one risen dead within 3 tiles lies down; 8 plus twice its tier), Unseal (a lock, bricked wall, capstone or portcullis opens without a sound), Blood-mend (a serious wound becomes a treated light one, or the dying are held), Bind a whisperer (the following ghost stops weighing on the nerve and tells what is in the next room for 1 dread) and Black fire (rolled against the target's Defence, 6 tiles, 8 damage that armour does not stop and that harms spirits in full).
- A scroll holds one rite. Studying it is Lore at the rite's difficulty and 100 turns. Success teaches the rite and uses up the scroll, failure keeps it until after the next visit to camp, a fumble destroys it. No more rites are held than Wisdom plus Witchcraft.
- A fumbled rite takes its price and rolls a miscast: the price again, the rite reversed (the light is darkness for 100 turns, the ward calls the dead within 20 tiles, the stilled dead rage with 2 more Hits), a whisperer that cannot be bound, every dormant dead within 10 tiles awake, a mark, or the rite at double strength for a point of Endurance.
- Marks are for good. From 1: camp prices 10 percent worse and the dormant dead need 1 more loudness to wake. From 3: 25 percent, the hiring post refuses, an evening's entertainment counts for half, whisperers stop raising dread and the tier 1 dead leave the looter be until struck. From 5: only the fence and the witch deal, the tier 2 dead leave them be too, and every check in daylight is at -1. From 6 the camp is closed and the blood-bound are no enemy.
- The sorcerer begins with one mark, Blood-mend, and a scroll of another rite.
- Saves are version 19.

![The rites screen](docs/m11-rites.png)
![The dead answer by corpse-light](docs/m11-speak.png)

Milestone 11, second part: gathering, brewing and crafting.

- Recipes are rows of `data/recipes.ron` (`brew.rs`). Witchcraft brews, Poisons distils, Crafting builds. B opens the list: what can be gathered in reach, what can be drunk or poured from the pack, and every recipe with what it takes and what is carried of it.
- Gathering: bog herbs at the edge of the bog (Lore at Easy, 20 turns, each stretch once), the gland of a dead crypt spider (Poisons at Standard, 10 turns; a slip spoils it), a sample of grave mold (Poisons at Hard, 10 turns; a slip bursts the patch), linen from an opened burial or old remains (5 turns and 1 dread, once each). A coffin pried open or a chest broken leaves a plank. Salt, wax and small pots are the outfitter's.
- A batch is an evening at camp, or 200 turns away from it with a flame burning beside the work; work for the hands (torches, bandages, a probing pole, an alarm line) wants no flame and 20 to 40 turns. What goes in is used at the start. The check comes at the end: failure wastes it, a pair of sixes makes one more, and a pair of ones does what the recipe says (poison for the maker, a scald, a burn, spores, the thing in the jar let out, or sleep). A batch left can be taken up again on the spot.
- Brews: healing draughts, antidotes, bright oil, fire pot, smoke pot, ghost salt. Poisons: weak venom, strong venom, sleep dust. Crafted: six torches, four bandages (from burial cloth or a linen tunic), an alarm line, a probing pole.
- In use so far: a healing draught takes one wound point off (a bleeding wound first) or stops the dying; a flask of spirits takes 2 dread off once a day and dulls Wits checks by 1 for 200 turns; bright oil fills a lamp that then lights 2 tiles further until it burns dry; antidotes as before.
- The witch sells ghost salt and pays full value for herbs, glands and mold. The outfitter sells smoke pots, bright oil, spirits, salt, wax, small pots and probing poles.
- Saves are version 20.

![The making list](docs/m11-making.png)
![A batch by torchlight](docs/m11-batch.png)

Milestone 11, third part: what the made things do.

- Thrown from the B list at the nearest thing in plain view within 5 tiles (3 for dust), on a Marksmanship check at Standard. A miss by 2 or less still lands; a pair of ones lands it somewhere else.
- A fire pot burns three tiles across for 30 turns: a blow of 3 each turn to whatever stands in it (twice that to what burns well, half to spirits), light for 3 tiles, and nothing but the risen dead will walk into it. A smoke pot hangs three tiles across for 20 turns: nothing sees through it, what breathes in it only coughs and does not act, and it costs the looter stamina too.
- Sleep dust puts the living and vermin within a tile of where it falls to sleep for 30 turns unless they roll 2d6 + might of 12 or more.
- Ghost salt poured from wall to wall stops spirits for 300 turns; thrown at a spirit it does 4 hits, and thrown at a whisperer it sends it off and keeps it off for 300 turns.
- Venom on the weapon in hand lasts three wounding blows: weak venom adds 1 hit to each, strong venom 2, on the living and vermin only.
- An alarm line strung across the floor rings once, loudly, when something crosses it. A probing pole in hand adds 2 to finding traps in a search.
- Saves are version 21.

![A fire pot among the rats](docs/m11-fire.png)
![Smoke between the looter and the dead](docs/m11-smoke.png)

Milestone 11, fourth part: puzzle vaults.

- A puzzle vault (`puzzle.rs`, numbers in `data/puzzles.ron`) is a room with one doorway, shut, holding a tomb of noble rank or better with one piece of note and something to mind it. The parts of its answer lie in the nearest rooms of the same district or crypt, never behind a vault door. A field has about five; no district has two of a kind, and a field uses every kind before one comes again.
- Offering order: a painting shows mourners with three to five gifts, the gifts lie about the district, and an altar stands near the vault. Lore at Standard reads the order; without it the row is plain and its first end is not. Gifts on the altar left to right in the painted order open the door. A wrong row costs 1 dread and 5 alarm, and the third wakes what is in the vault. Take a gift back and the door shuts 20 turns later.
- Light and dark: a door carved with a closed eye opens after 10 turns with no light within 6 tiles, and shuts when light comes back unless a spike holds it. Lore at Standard reads the lintel; a search beside it notices that it alone has no lamp soot. A pit or a guard waits one step in.
- Paired levers: two levers 15 to 30 steps apart. One pulled grinds for 0.7 turns a step of that path, and the other must come down before it stops. Run (J: half the time, a point of stamina a step, louder), wedge the first with a spike on a Crafting check at Standard, or leave a hired hand at one.
- The brute ways: the stone door is a bricked wall at double duration, the grate is lifted with Might at Severe, and the Unseal rite opens either.
- The validator's eleventh check walks from every vault's threshold without opening any vault and wants every part, every gift and both levers reachable.
- Saves are version 22.

![A painting of gifts, and one of them on the floor](docs/m11-painting.png)
![The door with the closed eye](docs/m11-closed-eye.png)

Milestone 11, fifth part: the other three puzzles.

- Statue gaze: three statues on drums (four from the third tier), each looking one of eight ways, and a place in the wall they must all look at. Turning one a step left or right is Might at Easy, 2 turns, loudness 4. When all look at the place, the wall there slides aside. A search finds the mosaic under the dust (Detection at the district's difficulty) and its line says where they are to look; after that each statue's note says which way it should face. The door itself can be found by a search one step harder and broken like any stone door. From the third tier a stone warden may stand among the statues.
- Weight plinth: a room left open, a silver or gold burial mask on a plinth, and a crossbow under it of the district's tier. The plinth holds four cells by two. Lift the mask with something within 1 stone of its weight left beside it and the plinth holds; lift it bare and the trap looses. A search finds the seam, and disarming it is one step harder than a trap of its tier. With Packing 3 the plinth's note gives the weight exactly, otherwise as light, middling or heavy.
- Name of the dead: a seal with three rings of four to six signs, no sign on two rings, and the name in three parts cut in the walls of the nearest rooms. Studying a carving copies its sign into the seal's note; Lore at Standard also says which part of the name it is. Each turn of a ring is one turn. Pressing the seal set to the name opens it; the second wrong setting fires the ward on it, and so does breaking it. At the fourth tier and deeper one more carving is a lie, and only a good reading shows it. Speak with the dead, asked of any body in the district, gives the whole name.
- A plinth weighs what it holds the moment a thing is moved, not at the end of the turn.
- A piece of wall that is a hidden door is wall to walk into: nothing sets about breaking it until it is found.
- The scripted run lays any kind the field went without (`game.puzzle_of_each()`), then works all six.
- Saves are version 23.

![A statue turned on its drum, and the mosaic](docs/m11-statue.png)
![The seal with three rings](docs/m11-rings.png)

Milestone 11, sixth part: sealed testaments, writing in stone, the journal.

- A sealed testament (`testament.rs`, numbers in `data/testaments.ron`) holds one of twenty things, fixed when the clay was sealed: a lasting curse (1-2), a passing affliction (3-5), the district's dead stirring (6-7), dust (8-10), a piece of lore (11-13), the keepers' plan of the halls about with their hidden doors (14-15), the name or weakness of a lord (16-17), a blessing for the rest of the expedition (18-19), a lesson that raises a skill for good (20).
- B lists both things to do with one. Looking over the seal is Lore at Hard, 3 turns, breaks nothing, and says whether it was left as a gift or a warning. Breaking it open is Lore at Standard, 5 turns: a success reads it two places better, a critical four, a fumble three worse.
- A curse puts one skill 1 lower and costs 2 dread; the witch lifts it for 60 silver. Blindness lasts 100 to 300 turns and is darkness with any light. Weakness takes 4 from stamina for 200 to 400 turns. A blessing takes 1 off every dread the looter would gain until they are home.
- A read testament sells for half. The veiled buyer pays the full price for one still sealed.
- Tablets and frescoes can be read where they stand (Use, "Read"): Lore at Standard, 5 turns, a failure can be tried again and a fumble spoils it. About one in three carries a piece of the story, earliest act first, by the depth of the district; the rest carry an inscription.
- Everything read is kept in the journal on U, with what is known of the Wyrm's true name.
- Saves are version 24.

![A testament read, and what it did](docs/m11-testament.png)
![The journal](docs/m11-journal.png)

Milestone 11, seventh part: the last traps, and traps of the looter's own.

- Rising water (`snare.rs`, numbers in `data/snares.ron`), tiers 4 and 5: a stone in the floor of a room that doors can shut. Tread on it and every door of the room slams and jams, and the room fills over 60 turns. Full, it costs 2 stamina a turn, and with none left the next turn is the last. A door has to be forced; the moment one stands open the water goes out. A room too big, with stairs in it, or with a way out that is not a door gets choking gas from the generator instead.
- A falling slab has a lever, 5 to 14 steps from it against a wall. Pulled after the slab has fallen, it lifts it. Pulled before, it pins the slab up and the trap is safe.
- Trap-smith (Crafting 6): a trap that was made safe can be set again (Use, "Set it again"; Crafting at the trap's difficulty, 10 turns; a bad failure springs it). It goes off under the next creature to cross it and never under the looter. Pits, spears, blades, darts and blocks can be set; a blade swings for every creature. Spirits, swarms and hired hands do not set them off.
- A made-safe crossbow can be taken out of its lid (Use, "Take the crossbow out"; Crafting at Hard, 10 turns; a fumble ruins it). The crossbow mechanism is carried, and B sets it at the looter's feet in 5 turns for one bolt at the next creature.
- A trap-smith with a rope, 2 spikes and a rubble pile within reach rigs a deadfall on B: Crafting at Hard, 40 turns.
- What a set trap does to a creature follows the damage it does a looter: 1 hit for a pit or darts, 2 for spears, a blade, a spiked pit or a bolt, 3 for a block.
- The validator's twelfth check: every flooding room can be shut by doors and has no slab that could seal one, and every lever stands by its slab.
- The milestone's done line is a test (`a_sealed_vault_opens_three_ways_and_each_costs_something_else`): one vault opened by pickaxe (hundreds of turns, more than one pickaxe, and the din), by its answer (a few turns, the gifts left on the altar) and by the Unseal rite (at once, in silence, for a year off an attribute).
- Saves are version 25.

![A trap set again goes off under a bone-walker](docs/m11-trap-set.png)
![A room full of water](docs/m11-flood.png)

Milestone 12, first part: the region.

- A new game is a region of twelve burial grounds in three rings round the camp (`region.rs`, numbers in `data/region.ron`): four in the near ring (two cairn scatters, two barrow fields), five in the middle ring (two of each and a maze field), three in the far ring (a barrow field, a maze field and the deep field). A new looter knows only the nearest, which is always a cairn scatter.
- The old diggers sell the way to the next field nobody in camp knows: 20 silver for one in the near ring, 80 in the middle ring, 250 in the far. A testament that turns out to be a map shows one in its margin as well.
- The signpost at the camp gate shows the map of the country once a second field is known (M in camp shows it too). The arrows choose a field and Enter walks there. The walk is the trail's 300 turns to a near field, four times that to the middle ring and ten times that to the far.
- Every field is a world of its own, made the first time it is walked to and kept after that in a file of its own beside the save (`field_NN.sav`), so what was dug, broken, chalked and left lying is there on the way back. The camp is the same camp wherever the trail leads: the looter, what they carry, their hired hands, the camp chest, the bank and everything known come along. Mound rumours belong to the field they were told of.
- A field left alone is not left in peace: for every two days away it is restocked once, as on a return to camp, four times at the most. The same absence always gives the same field.
- Saves are version 26.

![The map of the barrow country with every field known](docs/m12-region-map.png)
![The old diggers sell the way to another field](docs/m12-way-sold.png)

Milestone 12, second part: one looter after another.

- A looter who dies is gone, and the world is not (`legacy.rs`, numbers in `data/legacy.ron`). Enter on the death screen makes the next looter, who wakes at the next dawn in the same camp: the fields as they were left, the camp chest, the bank, the map, the journal and every way that was known. Rites, marks, curses, unspent points and hired hands who were along are lost with the one who had them.
- The body lies where it fell with everything it carried, in the pack on it or on the floor beside it. The camp marks the place on the map.
- A body left alone lies through two restocks. After that, each restock, it gets up (four chances in ten, and only under the earth), or the other gangs go through the pack (three in ten), or it lies a while longer. A looter who died with three sorcerer's marks or more always gets up, and as a wight.
- A risen looter is a creature of the second tier that looks like the looter it was. It carries the pack: put it down and the body lies again with everything on it, and does not get up a second time.
- A body can be laid out (Use, "Heap stones over"; 20 turns): what it carried is set beside it, stones are heaped over it, it stays down, and the looter's own dread is 2 less.
- Later looters have 3 creation points more for each ring beyond the near one that a looter of the camp has walked.
- Saves are version 27.

![The body of the last looter, where it fell](docs/m12-body.png)

Milestone 12, third part: rumours, retirement and a camp that remembers.

- Rumours are statements about the field as it was made and as it now stands, settled true or false when they are told and never marked as either (`rumour.rs`, numbers in `data/rumours.ron`, words in `data/text/rumours.ron`). They cover how a mound stands, which mound has a way down to the maze, which was raised for somebody who mattered, what keeps a mound, what kind of place a district of the maze is, how a kind of trap gives itself away, where a gang means to dig next, a door that passes for wall, a hollow under a floor, where a piece of note lies, the answer to a sealed vault, a piece of the old story, and plain talk.
- The old diggers hold three a visit (four at the palisade, five in the town) at three prices: tavern talk for 10 silver, true seven times in ten; a digger's word for 30, true seventeen in twenty; a sold secret for 100, always true and about a way in, a piece of note or a vault. Most rumours pin the map, the false ones too.
- A true tell is +1 to Detection against that kind of trap in that field; a true warning takes a point off the dread of the first sight. A secret about a piece is sold twice: within three days a gang goes straight for that mound.
- Empathy at Standard while a rumour is told shows whether the teller believes it, which is not the same as its being so. The journal says so beside it.
- The old diggers say where any looter of the camp went down, for nothing, and pin it.
- A living looter can give the barrows up at the alehouse ("Give up the barrows"). The next looter is made as after a death (Escape thinks better of it); what the old one carried goes into the tent's chest or beside the bed, and the old one sits by the rumour table in every field's camp from then on. Asking them costs 20 silver, once a visit, and they are right nineteen times in twenty.
- The camp reacts. Each visit one thing on sale is dear (+20 in the hundred) and one is cheap (-15), and the gate says which. A stall bought out costs 5 in the hundred more for each one after the third, to 30 more. Every 200 silver of business with a trader is a step of standing with them, to 3, and each step is +1 on the Bargain roll against them; the keeper thinks a step less of a looter for each visit a debt stands past the second. The traders greet the marked with their own words.
- Saves are version 28.

![Three things told at the rumour table](docs/m12-rumours.png)
![A retired looter sits with the old diggers](docs/m12-old-hand.png)

Milestone 12, fourth part: sockets and the first hand-made tombs.

- A barrow field keeps one to three rooms as sockets, a maze field four to six and a deep field six to eight, in its great barrows' crypts and in the richest districts of its maze. Each is filled by a tomb from `data/tombs/` that fits its size, field, ring, tier and theme, and no tomb is laid twice in one region; the region remembers which field holds which. A socket nothing fits is an ordinary chamber (`tomb.rs`, legend in `data/tombs/README.md`, words in `data/text/tombs.ron`).
- The Mother's Ear, a small shrine under the near barrows. A bronze ear in the wall breathes a riddle; the answer is one of five things lying on the floor. Laid in its bowl and asked, the right thing opens the reliquary and the Listener's Torc; a wrong one brings dread and the whisperer.
- The Weighing Hall, a long hall of three chained scales. Each wants a weight cut on its beam in strokes and notches, made by two of the eight goods lying in the hall. Knocking the pins out tells which pans sink and which kick up; level all three and the grate of the inner room lifts on a noble's coffin and the Assayer's Chain. The third wrong loosing wakes the two stone weighers at the corners.
- Pieces from a hand-made tomb have their own names and histories, shown when they are looked at.
- The validator's thirteenth check holds every laid tomb to its socket, its puzzle and its reach from the field's entrances.
- Saves are version 29.

![The bronze ear asks its riddle](docs/m12-mothers-ear.png)
![The scales of the Weighing Hall loosed wrong](docs/m12-weighing-hall.png)

Food and water.

- A day runs dawn to dawn. A ration eaten by choice (B) gives back 4 stamina at once, once a day. At each dawn away from camp, a looter who has not eaten or drunk that day takes a ration and a day's water from the pack, if they are there (`provisions.rs`, numbers in `data/provisions.ron`).
- With no food the looter wakes hungry: the stamina pool is halved until they eat, and after the third hungry dawn each one more is a light wound. With no water they wake thirsty: a point off every check for each dry dawn, to 3, and after the second each one more is a light wound. The top line says HUNGRY and THIRSTY.
- A waterskin holds four days' water and is filled at any standing water or bog by standing at it and using it. In camp the looter eats and drinks at the fire and the well fills every skin; days on the trail count as days away. Every looter sets out with a ration and a full skin.
- Saves are version 30.

![Hungry and thirsty after two days on nothing](docs/provisions-hungry.png)

Milestone 12, fourth part continued: the tombs of the deep maze. Milestone 12 is done.

- The text of the tombs names the setting through `[terms]` like the rest of the game's prose.
- The Drowned Choir, a small flooded chapel in the drowned halls. Two masked dead stand in the shallows; a channel too deep to wade cuts off the loft with the cantor's coffin, the Cantor's Cup and two chests of offerings. Two levers carry signs, and a line of the hymn on the wall names one of them in a riddle. That lever drains the chapel to wet stone; the other slams the door and lets the water in, as the rising-water snare does, until the door is forced or the right lever is pulled.
- The Smith-King's Forge, a large hall in a kings' row district from depth 3. Six cold braziers carry the signs of a smith's trade, and the wall gives the order to light them in verses ("the one that breathes", "the one that strikes"). Lit in order, the grate lifts on a royal coffin and the Smith-King's Hammer. One out of turn puts every brazier out and wakes one of the two stone smiths by the grate as a stone warden; putting out a lit one puts them all out.
- The Tithe Gate, a large counting-house in the deepest districts of middle and far maze fields. An iron wall shuts the vault; the words over the gate ask a tenth of all a looter bears, laid in the bronze bowl before it. The gate weighs the gift against everything the looter carries, worn and packed, at its true worth: enough and the gate lifts; too little and it is kept anyway, and the third short tithe wakes the two stone clerks. Behind the gate stands the jar of the field's hand of the lich, in place of the hidden room it would otherwise have, and the coffin of the last reckoner with the Reckoner's Seal. A looter who comes in carrying little pays little.
- Any brazier can now be lit (with the Use key, X: a turn from a flame in reach, three with flint) and put out. A burning brazier lights the room about it, and counts as a light where a puzzle wants the dark.
- A district now takes a tomb of either size that fits it, by chance, so a small tomb is not crowded out by a large one.
- The bronze ear, the reliquary and the scales have sprites of their own (`tools/art/structures_extra.py`).

![The Drowned Choir, before the water goes down](docs/m12-drowned-choir.png)
![The Smith-King's Forge with its six braziers lit and the grate up](docs/m12-smith-kings-forge.png)
![The Tithe Gate paid, the hand's jar in the vault](docs/m12-tithe-gate.png)

Milestone 13, first part: the story spine.

- The story is told in a game of the region (`story.rs`, `data/story.ron`, words in `data/text/story.ron`). It goes from field to field with the looter like their lore, and stays with the world when a looter dies. The practice and lone fields the tests play tell none.
- Thirteen beats, each a condition and what it changes, each firing once, the first time its condition holds after an action: the proclamation on the first turn; the veiled buyer's summons once the fence has paid out 200 silver; her second and third errands as each is done; one of the dead that follows for good once dread reaches half of Nerve under the ground; the second act with the first district of tier 3 or the camp's palisade; the buyer's unveiling when her three errands are done and a hand of the lich has been seen; the keepers' counter-offer after it; a beat for each hand of the lich destroyed, in any field; the third act when the Wyrm's true name is whole or the blood rite is said; the deep. A beat writes a line to the log and an entry in the journal (U).
- The buyer's three errands of the first act are on her list in the red tent: a burial mask, paid at twice what the fence gives; three organ jars, paid in silver and a scroll of Speak with the Dead; and the name cut beside the door of a mound she has marked in a near field, copied there in 20 turns by daylight or a light, which gives the first part of the Wyrm's true name. Each errand done adds to her strength.
- She greets by how the story stands: a stranger, asking, waiting, unveiled, or in the deep.
- The old diggers' tavern talk tells the story's rumours of the act reached. The next looter's extra points are 3 for each act beyond the first, or 3 for each ring walked beyond the near one, whichever is more, at most 6.
- Saves are version 31.

![The veiled buyer's first errand](docs/m13-veiled-buyer.png)
![The name copied beside the marked door](docs/m13-marked-door.png)
![The journal at the end of the first act](docs/m13-journal.png)

Milestone 13, second part, first half: the sorceress's errands and rites.

- Her veil off, the buyer has three more errands (`data/story.ron`): a hand of the lich's black jar, lifted whole out of its hollow (Use on the jar while she asks for it: the hand cannot stand again, as if the jar were broken); the piece a barrow lord lets fall; and a sealed vault in a field past the near ring, opened and left full for her thralls to carry off (she pays for what was in it, the dead still under their lids reckoned). Each pays silver and adds to her strength.
- Three rites no scroll carries, which she alone teaches: Red sight (from the copied name; the living and the risen show through stone within 10 tiles for 50 turns), Bind the risen (from the jar; one of the risen of a tier your Witchcraft can hold follows for a day and strikes at what hunts you), and the blood rite (asked for after four errands; said only under the deepest field, it opens the way down and ties the looter to her).
- What her open errand asks for is promised: the fence, the smith and the witch will not buy it.
- Her strength works in the world: from 2 her blood-bound come among the wandering dead; from 4 the cult cells and her thralls take the looter for one of her own until they are struck.
- Once unveiled, her list carries her name and Examine shows her face.
- Saves are version 32.

![The black jar lifted whole](docs/m13-black-jar.png)
![Her list once she has dropped her veil](docs/m13-unveiled.png)

Milestone 13, second part, second half: the Sealkeepers.

- With the keepers' counter-offer a grey tent is pitched by the lantern post at the top of the camp (`keepers.rs`, numbers in `data/keepers.ron`, words in `data/text/keepers.ron`). The Sealkeepers give three seal-stones a visit and greet by how far they trust the looter.
- A seal-stone is set in the mouth of a mound with Use (X) and seated in 60 turns of work, Crafting at Standard (a crowbar makes it easier). A sealed mound blocks its mouth, never restocks, is never dug by the rival gangs and no longer spreads its dead. Breaking or prying a seal out again costs 3 trust.
- Her letters read in the barrows (`sorceress_letter` fragments, two new ones written) can be shown to the keepers. While an errand of hers is open each one shown costs her a point of strength.
- Trust is the mounds sealed (at most three) and the letters shown (at most three), less 3 for each seal broken, from 0 to 6. At 2 the keepers mark the emptied mounds of each field on the map, at 4 they name the anchors of the Wyrm's rite, at 6 they promise to hold the doorway of the deep.
- Saves are version 33.

![The Sealkeepers' list](docs/m13-sealkeepers.png)
![A mound mouth sealed](docs/m13-sealed-mound.png)
![The journal in the second act](docs/m13-second-act.png)

Milestone 13, third part, first half: the threads of lore and the true name.

- Most pieces of the story belong to one of four threads (`threads.rs`, numbers in `data/threads.ron`, words in `data/text/threads.ron`): the barrow builders, the death goddess and her rites, the Wyrm and its name, and the sorceress's letters. Each has six pieces (four new ones were written for the goddess). The journal (U) heads its list with how many of each are read.
- A thread gives something back at three pieces and again at six. The builders: +1 to Lore for the old tongue, then the tombs cut to be robbed are marked on the map on first entering a maze district. The goddess: the witch's cleansing and curse-lifting at half price, then a rite learned free. The Wyrm: what it fears written in the journal, then the whole true name. The letters: new things to say to her and to ask the keepers about her, then the choice at the end (13e).
- Where a stone or a sealed testament is read decides which thread it gives first: the builders in tier 1 and 2 tombs and the keepers' quarters, the goddess in shrines and by a priest's burial, the Wyrm in the kings' row and tier 5.
- Her letters come with her pay from the second errand on, sewn into the coat of the last of a gang of looters to fall in the second act (a folded letter, read with Use), and from the keepers once a visit when they trust the looter at 2. A hand of the lich destroyed leaves the piece of the true name not yet known.
- The whole name said to the Wyrm's face (Speak the true name, Lore at Severe) makes it 5 easier to strike for the rest of the fight and stops its breath for 20 turns; a failure costs 3 dread.
- Saves are version 34.

![Three pieces of each thread read](docs/m13-threads.png)
![The journal with the whole true name](docs/m13-whole-name.png)

Milestone 13, third part, second half: the creature journal.

- The journal (U) keeps a page for each kind of creature, begun the first time one is seen (`pages.rs`, headings in `data/text/pages.ron`; each creature's signs and lore come from `data/text/creatures.ron`, which the game now reads).
- Four routes fill a page: hearing one out of sight writes its signs; a Lore check when Examining one (Standard to tier 2, Hard to tier 4, Severe beyond, one try a visit to camp) writes what is known of it; a rumour that names it writes whichever of those two is missing; seeing one put down writes how it falls and keeps count. A whole page leads with the creature's numbers.
- Pages belong to the world: they outlive the looter and go with the region from field to field.
- The name puzzles' carvings now read as the old clue-verses, and a stone read in a district whose statues guard a sliding door, when it carries no piece of the story, says where the statues are meant to look.
- Saves are version 35.

Milestone 13, fourth part: the hands in the story and the spread.

- From the day the second act begins, every five days one quiet district of each maze field wakes while that field's hand of the lich stands: first one joined to the hand's own district or to one already awake. Its shut tombs turn restless and two of its dead get up at once (`spread.rs`; numbers in `data/story.ron`, words in `data/text/story.ron`).
- A field nobody is in catches up when the looter comes back, and the diggers at the signpost say what woke. Which district wakes on which round depends only on the field and the day, so the same days give the same field either way.
- A hand that is down stops the spread in its field. Each of the three maze fields of the region holds a different hand: the marshal, the hierophant and the seneschal. The hands still standing are the ones that will come to the last fight.
- The marshal's word reaches all of its dead, however far, and sends half of them round to the far way into the looter's room. The seneschal pays the living for as long as it sees the looter, the cult cells too unless the looter is the sorceress's kin.
- Saves are version 36.

![Two districts of a maze field wake](docs/m13-spread.png)

Milestone 13, fifth part, first piece: the deep.

- The deep field (the farthest of the region) now has a fourth level under its maze (`depths.rs`, numbers in `data/depths.ron`, words in `data/text/depths.ron`). Its stair goes down from a room of the maze's farthest, deepest district.
- A slab cut with the Wyrm's seal lies over that stair. Nothing moves it; it splits on its own once the way down opens in the story.
- The deep is as wide as the maze: a cave at the foot of the stair, then three tier 5 districts one after another (the Root Galleries, the Black Cistern, the Standing Guard), with kings' and nobles' coffins and the oldest dead in mail.
- At the far end is the last tomb, hand-made in `data/tombs/last_tomb.ron`: the Wyrm's hall in the great socket kept for it, with the Wyrm in it and an old shaft going up. Its fight is the next piece.
- The top line names the district of the deep the looter is in. The encyclopedia has a page on the deep.
- Saves are version 37.

![The sealed stair](docs/m13-sealed-stair.png)
![The foot of the stair](docs/m13-deep.png)

Milestone 13, fifth part, second piece: the Wyrm and the princess.

- The Wyrm sleeps in its hall until the looter comes in, or hurts it from outside (`wyrm.rs`, numbers in `data/depths.ron` under `wyrm`, words in `data/text/depths.ron`).
- Grave breath: at most once in 5 turns, a cone 6 tiles long and a quarter turn wide aimed at the looter. Dodge at Severe throws the looter flat; otherwise a serious wound and 4 dread. Hired hands and other living in the cone are caught too. Its spoken true name holds the breath.
- Wingbeat: as it wakes, and every 30 turns while a flame burns in the hall, every flame in the hall goes out.
- Renewal: while the princess lies chained at the far end of the hall, a Hit of its wounds closes every 10 turns.
- The princess is laid by the last tomb's map, chained and asleep. Freeing and carrying her come with the ways to win.
- Saves are version 38.

![Grave breath](docs/m13-grave-breath.png)
![The princess in chains](docs/m13-princess.png)

Milestone 13, fifth part, third piece, first half: three ways past the Wyrm.

- Slay it: when it falls in the fight, the story keeps that it was slain (`ways.rs`, `Story.wyrm_end`).
- Bring the roof down: four pillars of the hall are marked in red. Each takes about 60 turns with a pickaxe (Toil at Standard), worked while the Wyrm hunts. 25 turns after the last one breaks, the roof comes down on everything still in the hall.
- Unbind it: three anchors of its rite are hidden in the floor of the hall. A search within 4 tiles finds one with Lore at Hard (the keepers' word at trust 4 shows all three), and Witchcraft at Severe breaks it in about 10 turns. When the last breaks, the Wyrm falls to dust.
- New sprites for the marked pillar and the anchor of the rite. Numbers in `data/depths.ron` under `ways`, words in `data/text/depths.ron`.
- Saves are version 39.

![A marked pillar](docs/m13-marked-pillar.png)
![An anchor of the rite](docs/m13-rite-anchor.png)

Milestone 13, fifth part, third piece, second half: stealing the princess.

- Her chains are struck off as long work, about 20 turns (Might at Hard, a crowbar helps), and the noise wakes the Wyrm (`steal.rs`, numbers in `data/depths.ron` under `steal`, words in `data/text/depths.ron`).
- Freed, she wakes and follows the looter at half their pace, up stairs too, or is carried on the back as 12 stones of weight ("Carry", "Set her down").
- Out of the deep, a Wyrm that still lives climbs after her a level at a time, six turns behind, until the next dawn sends it home for good. Its breath does her half what it does a looter; four such kill her.
- Brought to the camp, she is home and the Regent's riders take her. The story keeps the day she came out, the day she came home, or that she was lost, for the ending.
- A stair between two dark levels no longer says the looter is back under the sky.
- New sprite for her chains. Saves are version 40.

![The chains struck off](docs/m13-chains-struck.png)
![The Wyrm comes up after her](docs/m13-wyrm-comes-up.png)

Milestone 13, fifth part, third piece, last part: who comes to the end.

- Ten turns after the Wyrm wakes, every hand of the lich still standing in the country comes down behind the looter with half its dead (`gathering.rs`, numbers in `data/depths.ron` under `end`, words in `data/text/depths.ron`).
- At strength 5 or more the sorceress comes herself, with two blood-bound, and binds the Wyrm with her blood in twelve turns unless she is stopped: spoken against once (Empathy at Severe) or killed. With her letters whole, the looter can break her rite or take the binding for themselves. The blood rite said in the hall calls her down at any strength.
- At trust 6 two keepers come into the hall with the looter and hold its mouth, striking at what follows.
- New ends for the Wyrm: bound by her, or held by the looter. A term at the head of any sentence of the deep's words now gets its capital.
- The sorceress and the keepers use the existing `blood_sorceress` and `sealkeeper` sprites. Saves are version 41.

![The keepers hold the mouth of the hall](docs/m13-keepers-hold.png)
![Her binding taken](docs/m13-binding-taken.png)

Milestone 13, fifth part, last piece: the doom clock and the endings.

- From the day the third act opens, the rite on the princess closes in ten days (`ending.rs`, `doom_days` in `data/story.ron`). The status line counts the days down; after them she does not wake.
- The ending comes the first time the looter is in camp with her fate settled. Rescued or lost, aided or opposed, pick one of the four endings in `data/text/lore.ron`. A closing paragraph for the way the Wyrm was dealt with follows it (`data/text/story.ron`, `ending`).
- The ending screen shows who is left as a picture (the princess, the sorceress if she had a hand in it, the Wyrm), the ending, its closing, and the campaign's numbers: days, looters lost and their names, silver brought home, coffins and tombs prised open. Enter goes on playing.
- The done line is a test: one save at the door of the deep, played four ways to the four endings.
- Saves are version 42.

![The quiet moor](docs/m13-ending.png)

Milestone 13, sixth part, first half: the world after the end (`after.rs`).

- The quiet moor: half as much wanders under the ground, prices at the camp fall a tenth, and the keepers stay, selling seal-stones and ghost salt.
- The last of the line: the camp is a town, and twice the rival gangs dig.
- Two queens: marks cost nothing extra at the camp, and her blood-bound walk the near fields and let the looter pass.
- The new serpent: every five days the dead of some part of every field get up, maze district or mound crypt, hand or no hand.
- After any ending the old diggers sell the way to new fields past the far ring, one at a time, for 400 silver; tier 3 to 5, or 4 to 5 after the new serpent.
- Saves are version 43.

![Her patrol lets the looter pass](docs/m13-her-patrol.png)
![The lands beyond on the map of the country](docs/m13-lands-beyond.png)

Milestone 13, sixth part, second half: pictures and music for the end.

- Each ending has its own picture on the ending screen (`godot/art/endings`, drawn by `tools/art/endings.py`).
- The map of the country changes with the ending: a rising sun and warmer moor after the quiet moor, the camp walled as a town, a red moon over two queens, and a red eye open over the deep field after the new serpent. Its title says which ending it is after.
- Six short pieces join the music, each on the suite's horn call (`tools/music/stings.py`): one when the veiled buyer unveils herself, one when the way down opens and the rite's clock starts, and one for each ending. Each plays once, then the place's own music comes back.

![The map after two queens](docs/m13-map-two-queens.png)

![A whole page on the bone-walker](docs/m13-creature-page.png)

Petr's barrow chambers and the looter's own look.

- Three chambers are drawn whole from Petr's own barrow tilesets (`godot/art/chambers`): the eight-sided grave under a small mound, the eight-sided tomb with a passage through it, and the long hall of the dead. They are stamps like any other (`data/stamps/crypts.ron`, tags `art_octagon`, `art_octagon_passage`, `art_hall`) that are never turned or mirrored, so the walls and floor lie as the picture does.
- The world keeps where each was cut (`picture.rs`). The front end lays the picture over the tiles a cell at a time, only on tiles the looter has seen, and only where the tile is still what the picture shows: an opened doorway or a stair is drawn as itself.
- Each background has a 48×48 pixel portrait and a 64×64 looter in `godot/art/player`, with six idle frames each way, a strike and a fallen pose. A blank slate starts as a hooded wanderer.
- Goods of copper, bronze, silver and gold are drawn in their metal where the art set has that picture (`items/<kind>_<metal>.png`).
- Saves are version 17.

![The eight-sided tomb](docs/chambers-octagon.png)
![The long hall of the dead](docs/chambers-hall.png)

Usability pass, from the playtest of 19 December.

- A looter who is down is finished by the first blow that wounds them, instead of taking wound after wound for the length of the dying count.
- The stair underfoot is taken with `<` or `>`, or with the Use key when nothing else is in reach (`Action::TakeStair`): a turn, and a free strike for anything left at the looter's side.
- Escape leaves the Use key's list without opening the menu.
- The two lines of key help are gone from the top of the screen. F1 or `?` shows the keys; the top line has a dark backing and the log has dark edges to its letters. The character sheet is no longer see-through, and the top line says DEAD once the looter is.
- The pack screen shows what lies at the looter's feet, to drag from, drop to, or wear from where it lies. It can be worked from the keyboard: Tab, W, B, D, A. A thing put into a slot that is taken changes places with what was there. A slot's word no longer shows through the thing in it.
- The fence lists what is worn or in hand last, says so on the row, and asks twice before buying it.

![The list of keys](docs/ux-keys.png)
![The pack screen with the strip of what lies at the looter's feet](docs/ux-pack.png)

Graphics are the original sprites, exported from the GameMaker project as frame strips into `godot/art`, plus a generated set in its subfolders (see `godot/art/ART.md`), drawn by `rust/dungeon_godot/src/art.rs`. Anything without a sprite falls back to simple shapes from `paint.rs`.

## Layout

| Path | What |
| --- | --- |
| `rust/dungeon_core` | All game rules. Plain Rust, no engine dependency, unit tested. |
| `rust/dungeon_godot` | GDExtension (godot-rust) that draws the world and handles input. |
| `godot/` | The Godot project: one scene with a `Game` node. |
| `data/` | The game's numbers and text as RON files. See `data/README.md`. |

Rules go in `dungeon_core` and get a test; the Godot crate only shows state and forwards input.

## Running

Needs [Rust](https://rustup.rs) and [Godot 4.6 or newer](https://godotengine.org/download) (standard build, not .NET).

On Windows, double-click `build.bat` in this folder. It builds the library, imports the art and sound, and starts the game. It finds Godot from the `GODOT` environment variable, from `godot` on PATH, or from a Godot exe unzipped next to it (or dragged onto it), and says what to install if Rust or Godot is missing.

By hand, on any system:

```sh
cargo build                    # builds the extension into target/debug
godot --path godot --import    # first time only: lets Godot import the art
godot --path godot             # or open godot/project.godot in the editor and press F5
cargo test -p dungeon_core
cargo test -p dungeon_core --release --test gen_seeds --test economy --test budgets   # 200 fields and the time budgets, two minutes
```

`tools/smoke_all.sh` plays every scripted scenario below in turn and stops at the first that fails (set `GODOT` to the Godot binary; pass `a` or `b` for one half, or scenario names). Each scenario checks what it does, not only takes pictures.

A scripted smoke test plays a short session and saves screenshots:

```sh
godot --path godot --rendering-driver opengl3 res://tests/smoke.tscn -- /tmp/shots --seed=7
```

The opening test checks the prologue, mouse and keyboard controls, both confirmation prompts and returning to a saved looter. Give it a dedicated save directory since the test clears the save, bones and replay files on startup.

```sh
godot --path godot --rendering-driver opengl3 res://tests/smoke.tscn -- /tmp/opening-shots --scenario=opening --seed=7 --save=/tmp/opening-save
```

Add `--scenario=death` for a second script, in which a mage walks into the largest barrow and does not come out, `--scenario=quiet` for a thief who goes there on soft feet and listens in the dark, `--scenario=tools` for a gravedigger breaking into a sealed mound, `--scenario=rope` for a thief lowered into a collapsed one, `--scenario=loot` and `--scenario=traps` for grave goods and a pit. `--scenario=rites` has a sorcerer study a scroll, raise a corpse-light and put a question to the dead. `--scenario=brew` takes linen from a burial, brews healing draughts by torchlight, drinks a flask of spirits and makes bandages. `--scenario=lore` looks over the seal of a testament, breaks it open, reads the journal, then opens the worst and the best of them. `--scenario=snares` sets a made-safe trap again for a bone-walker, takes a crossbow out of a chest lid and sets it down, and stands in a room while it floods. `--scenario=save` followed by `--scenario=continue` saves a thief on quitting and takes them up again from the menu. `--scenario=camp` is the whole loop: buy a pickaxe, take the trail, bring a sword home, sell it, spend an evening at the alehouse; `--scenario=continue` after it wakes the same thief there the next morning. `--scenario=field` plays on the generated field: out by the trail, down a plundered barrow, up again to a sealed and a buried one. `--scenario=maze` sets a barbarian down by a crypt's stair, goes down into the maze and walks through one district into the next. `--scenario=roster` goes down the same way and looks up mold, a niche lurker, the bog-dead, a spider, ghouls and beetles. `--scenario=dread` lets the looter's nerve break, then looks up a stone warden, a wight, a mourning shade and the masked dead, and takes the mask. `--scenario=haunt` carries off a torc that is wanted back, is followed by its owner into another district, hears something true there and lays the torc back. `--scenario=gang` meets a gang that wants a toll, haggles, pays, asks where it is bound and watches it go, then refuses a second gang. `--scenario=restock` goes out, comes home to the talk of what the other gangs opened, walks to a mound with their mark on it, and then restocks every room of the field at once. `--scenario=bands` buys a torch from a friendly cell of the cult, makes an offering to a second, and walks up to a scavenger, who gives up and sells a rumour. `--scenario=hired` hires a torchbearer at the post, goes down a barrow by their light, gives orders, looks in their pack and comes home to pay them off. `--scenario=deep` knocks out a ceiling prop, cuts the thread of a blood-bound and questions them, and looks at a wraith and a bone heap. `--scenario=lord` reads a lord's testament stone and steps into its hall to be shut in. `--scenario=heir` has a thief die under the first barrow, wakes the next looter in the same camp, finds the body, heaps stones over it, dies there too and has a third looter meet the second walking. `--scenario=region` buys the way to a second field from the old diggers, walks there by the signpost's map and home again, then on to the maze field of the middle ring, out to the menu and back in, and back to the first field. `--scenario=hand` makes a far field, stands before its hand of the lich, then finds the jar its name is kept in and breaks it. Add `--save=<folder>` to keep the save out of your own. On a machine without a display, put `xvfb-run -a` in front.

Build before opening the project for the first time, otherwise Godot cannot find the `Game` class.

For playtesting there is a second script, `godot/tests/playtest.gd`, which takes no shortcuts: it plays whatever a file of plain commands tells it (`key ENTER`, `walk 174 213`, `bump 30 3`, `pick iron pickaxe`, `shot name`), prints what the log says after each, and can print the ground round the looter as text (`map`, `dump`) or press random keys (`fuzz 5000`). The commands are listed at the top of the file.

```sh
godot --path godot --rendering-driver opengl3 res://tests/playtest.tscn -- script.txt /tmp/shots --seed=11 --save=/tmp/save
```

## Controls

| Input | Action |
| --- | --- |
| Numpad 1-9, arrow keys, Home/End/PgUp/PgDn | Move; into a creature, strike it; into an obstacle, set to work on it |
| Shift + move | Step back from an enemy without giving it a free strike |
| Tab | Mark the next creature in view |
| F | Strike the marked creature, or shoot it with a bow in hand |
| H | Heavy blow |
| G | Guard for a turn |
| P | Push the last failed roll |
| T | Drink an antidote if poisoned and carrying one; otherwise treat the worst wound |
| Numpad 5, period | Wait one turn |
| S | Sneak: moves become careful steps, slower and quieter |
| J | Run: steps take half the time, cost a point of stamina each and are heard further off |
| X | Use what is in reach, talk to who is in reach, take the trail at a signpost, take the stair underfoot when nothing else is in reach; with several choices, pick one by number, or leave the list with Esc |
| < or > | Take the stair or way down that you stand on |
| F1 or ? | The list of keys |
| , | Pick up what lies at your feet |
| Up / Down, Enter, Esc | In a trader's list: choose, deal, walk away |
| E | Search around you (5 turns) |
| Q | Stand and listen (3 turns) |
| R | Rest until rested or disturbed |
| V | Pace: usual, careful, hasty |
| Any key | Stop long work or rest |
| L | Light a torch or lamp, or put it out |
| Left click | Open/close or examine what is under the cursor; strike a creature |
| Right click | Menu of everything you can do there |
| C | Character sheet |
| I | Inventory (drag items between slots, belt, bag, chest and the strip of what lies at your feet; drop outside the window to put on the ground; right click turns the held item; Shift + click halves a stack). Tab goes to the next thing; W wears or wields it, B puts it in the bag, D drops it; A takes everything out of what stands open, or up off the ground. A thing put where another is worn changes places with it |
| M | The map of the level: arrows move the cursor, + / - zoom, Enter walks there, N writes a note, Delete strikes it, Tab goes to the next mark |
| K | Chalk a mark, with or without words, on the stone underfoot |
| B | Gather what is in reach, use a draught or flask, or make a batch of a recipe |
| O | Orders for the hired hands in earshot; walking into a hand changes places with them |
| + / - | Zoom |
| Esc | Close the inventory; otherwise save and go to the main menu |

## Roadmap

The [game design document](https://claude.ai/artifact/SqBhxzysRsunSSRD2BVfqc) holds the full plan in fourteen milestones. Done: 1 to 12, from the clock and actors to the persistent region of twelve fields. In hand: 13, the story. Then 14, finishing. The order of the remaining parts is in `docs/HANDOUT.md`.

## License

[PolyForm Noncommercial License 1.0.0](https://polyformproject.org/licenses/noncommercial/1.0.0), see [LICENSE](LICENSE). You may use, change and share the game and its source for any noncommercial purpose, as long as the notice at the end of that file goes with every copy. Selling it, or using it in a product or service that is sold, needs the copyright holder's permission.

Versions of this repository up to the commit that changed the licence were published under the MIT License, and copies taken then stay under it.
