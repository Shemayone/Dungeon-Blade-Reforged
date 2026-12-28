# Dungeon Blade Reforged

A top-down, turn-based roguelike about robbing barrows. From a tent camp at the edge of a haunted moor, choose where to dig, how much light to carry and when to turn back. Each barrow is generated afresh for your world. You can read the dice rolls in the log. Beneath the mounds lies a maze of the old builders’ halls, and under that, something that should not be woken.

A remake of [Dungeon Blade](https://github.com/Shemayone/Dungeon-Blade-old-GML-project), first prototyped in GameMaker Studio 2, now written in Rust on Godot 4.

![A looter facing the crowned dead on the title screen](docs/title.webp)

## Playing

**[What’s new in 0.85](tools/release/notes/v0.85.md)** — Look for a second stair in the first cairn field. Below it lie narrow stone bridges and trapped vaults. The **New** art style adds [17 portraits](docs/play/country-portraits-heroic.png) to match your looter. Both styles share [20 redrawn outdoor props](docs/play/outdoor-props.png) around the Grubstake, the homesteads and Ashlode.

Download 0.85 for [Windows](https://github.com/Shemayone/Dungeon-Blade-Reforged/releases/download/v0.85/DungeonBlade-v0.85-windows.zip) or [Linux](https://github.com/Shemayone/Dungeon-Blade-Reforged/releases/download/v0.85/DungeonBlade-v0.85-linux.zip). Extract the whole ZIP and start `DungeonBlade.exe` on Windows or `./DungeonBlade.x86_64` on Linux. Keep the other files beside it. The archive includes `PLAYING.txt` with the first steps and save locations.

The Windows build is unsigned, so Windows may show an unknown publisher warning.

The game starts fullscreen on first launch. Choose a window size under **Options** to keep it for later launches. When reporting a bug, include the version and short Git hash shown below the title.

**Upgrading?** Quit the game and copy the entire `Dungeon Blade` folder below to a safe place. Version 0.85 loads saves from format 48 onward and uses the same save format as 0.84 (**94**). Use your backup if you go back to 0.83 or earlier.

The game saves as you play, when you open the menu and when you quit. Each world has one living looter at a time. **Continue** resumes your looter without replaying the cart ride. Existing maps keep their layouts. The new stairs appear when the game generates a fresh first field.

| Platform | Game data folder |
| --- | --- |
| Windows | `%APPDATA%\Godot\app_userdata\Dungeon Blade\` |
| Linux | `~/.local/share/godot/app_userdata/Dungeon Blade/` |

**Try a fresh world and keep your old one.** After a death, a new looter inherits the same world. To explore the new lower halls separately, follow these steps after making your backup.

1. With the game closed, rename the `save` subfolder inside `Dungeon Blade` to an unused name such as `save-original`.
2. Launch 0.85 and choose **New looter**. Click **Quick start** or make your own character and click **Begin**.
3. To return to your original world, quit, rename the new `save` folder to `save-0.85` and rename `save-original` back to `save`. Keep the two folders separate.

## Starting a looter

The [crowned lich](docs/play/lich.png) fades into darkness before [The King's Audience](docs/intro.webp) plays. Press **Esc**, Enter or Space, or click, to skip the animation or the current film. Choose **Prologue** on the menu to watch **The Hollowmoor**, the animated tale of the old pact, or replay **The King's Audience**. **Continue** appears if you have a living looter.

Choose **New looter** and click a portrait or use ↑ and ↓ to pick one of nine backgrounds. **Blank slate** leaves all 40 points to spend. Use − and + to trade ratings, hover over a skill to see what it does, and check the effect on your chances of forcing a door. **Reset** restores the selected background's ratings.

Open **Appearance** to change your looter’s build, face, hair and colours. With the **New** art style, the portrait follows those choices and the gear you wear. Compare the [nine backgrounds and blank slate](docs/play/player-portraits-heroic.png) or meet [eleven familiar faces from camp](docs/play/camp-portraits-heroic.png). Choose **Old** under **Options → Art style** for the original portraits.

![A knight in a green surcoat beside the matching portrait on the Appearance screen](docs/play/player-portrait-picker.png)

Type a name or choose **Reroll**. Press Enter or click **Begin** to [set out for the barrows](docs/loading.webp). If points remain or a living looter would be replaced, choose **Confirm** to proceed. **Back** returns to the menu with your save intact.

## A trip to the barrows

Start a new world with a custom looter or **Quick start**. You share [the dawn cart to the Grubstake](docs/play/cart-ride.png) with **Radnar the Redhair**, Wren Softstep and Noll Pick. Press **Enter** for the first reply on each page to hear all three lessons, or choose another reply by number or mouse. **Esc** takes you straight to camp. The ride costs no time or silver.

1. **Camp orientation** — Find your tent, meet the buyers and pack for your first dig.
2. **Country map travel** — Locate the nearest graves, follow a route and leave enough daylight to walk home.
3. **Cairns** — Choose an entrance, light a torch, check for traps and get home with your finds.

In camp Radnar [walks up to your tent](docs/play/radnar-approach.png) and offers to guide your first trip for **10 silver**. If you hire him, he’ll point things out as you go, including [the route on your country map](docs/play/cart-country.png). Press **F4** to review the lessons you’ve reached, even after you part. If you go alone, **F4** lets you pick any of the three lessons from the cart. You can also review them while stopped on the country map.

For free advice, find Radnar beside the alehouse after you decline or finish the trip. Ask about learning rites, the price of magic or who can help you in camp. Ask **Who should I meet in camp?** to find his cart lessons again.

If you load an older save with Radnar’s offer still open, he’ll wait until you return to camp. The game keeps paid lessons and recorded refusals. Some early saves treated a refusal like an invitation you never got. In that case he may ask once more.

**[Read the clock](docs/play/clock-midday.png)** at the top of the screen. Each day starts in early morning and ends just before dawn. The sun and moon show how far the day or night has gone. At dusk the light fades. By evening the moor is dark. Trail times are shown in hours and minutes.

**Sleep in your tent** by clicking your bed or using **X** beside it. Confirm to sleep until dawn for free and regain stamina. Stop any bleeding first. Camp provides food and water. Away from camp, keep rations and water in your pack for dawn. Hunger halves your stamina pool and thirst makes checks harder.

**Light wounds heal in one day.** Sleep, travel and exploring all count. Press **T** to bandage a wound. Success lifts a light wound’s penalty at once and halves its remaining healing time. A serious wound needs treatment. After three days it becomes a bandaged light wound and closes twelve hours later. Press **C** to see [both recovery dates](docs/play/dressed-wounds.png).

**At the alehouse**, the keeper shows how each meal will affect you before you pay. Thin broth and stale bread lower mood by 1. A hot meal raises it by 1 and roast mutton by 2. Only the best food, drink and rest of the day count. Hunger and thirst bring your spirits down. Press **C** to check your mood. Positive mood adds 1 to skill checks, negative mood takes 1 off and neutral mood leaves them unchanged.

Buy a beer in a wooden mug and press **B** to drink it. Keep the mug for a cheaper refill. Bring an empty waterskin for four servings of beer or free water. The keeper has a wash tub if you want to pour out spare water. You can also use **B** beside the camp well for free water. Check your supplies before setting out. Skins stay empty until you fill them, and beer lifts your spirits but leaves you thirsty.

Passing burglars stop for a drink, fill their skins and turn in at their own tents after dark. **Drink and dice** takes an hour. You can leave the table and keep playing. Take a bed or a place by the fire for the night at the bar, or sleep in your own tent.

The camp lies in a half circle below a bog. Follow the painted signs to the smith, outfitter, fence, bonesetter, witch, hiring post and alehouse. Walk into a tent to trade. The old diggers sell directions to new fields.

Press **M** anywhere in camp to preview the country map. To set out, use **X** beside the signpost at the south gate. **Tab** cycles through known fields. Press **Enter** to walk the route and **Enter** again on arrival to go in. You can also leave camp on foot in any direction.

Carts bring goods up the east road, fighters practise in the ring, and from the third day a palisade goes up. Aldith Crane at the timber pays a silver for a shift of four hours and a little for every stake you bring.

![A cart unloading in the yard of the camp, the fighting ring beside it](docs/play/camp.webp)

Look for [Varashi](docs/play/varashi.png), the half-orc with the sword, beside the hiring board. She’ll teach **Melee** and **Dodge** for silver, up to 3, or join your party for a daily wage and a share of sales. Everybody with a trade teaches something: ask them. You can learn one skill and raise one attribute per camp visit. Past 3 you need a master, and some of those have to be found first. If you want a lesson and a travelling companion, train before you hire her.

Once she has trained you or gone out with you, ask her what she’s counting. Her lover [Vergevil](docs/play/vergevil.png) went into a sealed tomb with a crew that came back without him. She’ll come with you for nothing. Bringing him home is the first half of it.

**Leads.** Press **U** for what the camp has asked of you: who asked, the last you heard, and how many days are left. **Tab** turns to everything you’ve read. A red ring on the map (**M**) marks a place a lead points to, and **Tab** on the map jumps to it.

![The Leads page, with a promise to Varashi open](docs/play/leads.png)

**Pouring.** Right-click a waterskin, a mug or an amphora to pour what's in it into another vessel. Somewhere under the middling mounds stands a silver cup of blood that never dried. It won't pour for you. Radnar, by the alehouse, will know that you've seen one before you tell him.

![A cup of fresh blood in a burial chamber](docs/play/cup.png)

**The Dungeon Blade.** Each of the three great dead who serve the Wyrm was buried with a third of the sword that was made to kill it. Show a piece to Hild at the smithy. With all three you can ask her down to the forge, where she has never been and does not want to be. What the Blade cuts does not close, on the Wyrm as on anything else. Two people in camp would like to make something more of it, each in their own way, and that can be done only once.

![Hild at the Smith-King's forge, choosing her brazier](docs/play/blade.png)

**The people below.** In the first maze you walk into, somebody has trimmed the lamps. Look for a room with a table laid for thirty, and mind which chair you take. You can sleep there, and nothing dead will cross the lamplight. The ghouls next door keep a table too. Leave a body at their three skulls and they let you walk through. They have an arrangement with the people of the lamps, and it is coming apart. You can mend it, end it with a sword, or tell the hiring post where the room is and be paid.

![The lit room in the maze, with its long table](docs/play/below.png)

**Who opened the gate.** The king's daughters were taken through a gate that was opened from inside. His chamberlain comes to the camp with six riders to find out by whom. There is a dead rider on the moor with a letter in his satchel, a sergeant who got further than he did, and a key. What you do with a name once you have it is up to you, and it follows you all the way down. Dealing with the Wyrm is no longer the last thing you have to do.

![The king's chamberlain at the hiring post](docs/play/gate.png)

Check her combat stats in the conversation before hiring. Varashi has Defence 15 and can take three hits. In the field, press **O** and select one of her orders to see her remaining hits and contract. A graze or light wound costs a hired hand one hit, a serious wound costs two and a mortal wound kills. Hired hands die when they run out of hits. They do not bleed.

Across from the alehouse, Oda Venn buys figurines, burial masks and vessels. Silas Marr buys jewellery and gems. Point at a find in your pack to see the offer. A green border means the buyer will pay. A red one means the buyer fears a curse. Listen to the warning for a clue about where to try next. Garrow still buys general loot at the wagon.

When you first meet someone, you can ask an extra question about them. At a stall the first reply still opens the counter or the list of services. A personal question is free. A reply marked **Willpower**, **Empathy** or **Bargain** shows your odds before you commit. The answer stays in your journal even if you fail.

Watch for passing burglars on the camp roads, by the trailhead and among the mounds. On the field map (**M**), teal hoods mark those in sight. Some call out to you. You can also click one nearby or use **X** and choose **Talk to**. Friendly travellers will share a tip. Press **Esc** to carry on walking. In the barrows, a crew may hail you first. Walk up to a peaceful crew or click a nearby member to speak. You can ask for news or ask them to let you pass. Attacks remain available on the right-click menu.

On the first cairn field you can meet up to **ten named adventurers**. Watch for [a probing rod](docs/play/cairn-probe.png) before the shovel goes in. A pair opening a cairn may [offer you blue glass beads](docs/play/cairn-help.png) for ten turns of hauling spoil. Their work and yours count toward the same entrance. If you turn them down, you can still ask about the job while they’re digging.

Carry at least 50 silver worth of ordinary grave goods in your pack and someone may [demand a piece](docs/play/cairn-demand.png). Hand over the named item or stand your ground. **Esc** means you stand firm. You keep the item, but a failed **Guts** check can raise your dread. Coins and equipped gear stay out of the reckoning.

Passing burglars and crews at truce or on friendly terms offer three more replies.

- **Trade** for a torch, bandage or rations with the silver in your purse. Show them your pack to sell one lot of supplies or grave goods. Friends give better prices.
- **Exchange rumours** to pass on your latest lead and get one in return. If you haven't heard anything yet, tell them the price of a torch. You keep both leads.
- **Invite them along** for one expedition. Pay wages or offer a share of the loot. A neutral burglar asks for 20% and a friend asks for 15%. Choose **Bargain** once to lower the share by five percentage points or the wage by a quarter. If you fail, you can still accept the original terms.

With a share, you pay nothing upfront or overnight. Each returning partner asks for their percentage of the loose coin found together, even if you spent it or hid it. If you're short, the hiring post records the debt. You can try to bluff your way down to half with a Hard **Bargain** check. Get caught and your reputation suffers. Refusing to pay leaves the debt on the books and shuts you out of hiring for three expeditions.

The fence, figurine collector and goldsmith also split the proceeds of sales with your partners until you set out again. The counter shows the deduction before you sell. Wage hires still charge extra for nights out.

**Keeping a treasure?** At the camp signpost, each partner asks for a cut of unsold grave goods, jewellery, gems and notable finds you brought home together. They use the fence's usual rate. Pay in silver, inspect the prices and offer a piece from your bag, or go back to sell first. A partner takes the whole piece or stack without giving change, so check the offer before agreeing. You can also bluff, refuse or record a debt if you're short. Stashing a find in camp won't hide it. Paying for it clears that partner's claim if you sell it later this visit.

![Offering a share of the loot on the camp road](docs/play/loot-share.png)

![The two buyers and passing burglars outside the alehouse](docs/play/market.png)

Bring home a **burial mask** to get the veiled buyer's attention. If you haven't found one yet, her guard will come looking for you once your sales to the fence, collector and goldsmith total 200 silver. The guard offers directions to the red pavilion. One mask is kept out of sales and settlements until you hand it over. You can sell any extras. Transfer the mask from a porter into your own pack before visiting her.

One sentry stands [by the entrance](docs/play/pavilion-outside.png) to the red pavilion. A second stays [inside with the buyer](docs/play/pavilion-inside.png). Each has a story to tell.

In the red tent, walk up to the veiled buyer and speak to her. Press a reply's number, click it, or use **Up**, **Down** and **Enter**. **Esc** leaves. Stand firm with Willpower and Guts, read or flatter her with Empathy, or negotiate with Bargain. The percentage is your chance of success. Each checked reply gets one try and goes into the journal (**U**). You can always ask about work or choose **Let's do business**.

![The veiled buyer and the looter discussing a burial mask](docs/play/dialogue.png)

Burial fields lie in ten different ways: along a ridge, round a mere, in ranks, or in rings about a [round central hill](docs/play/barrow-rings.png). Between cairns you may come across [fragments of a paved road](docs/play/old-road.png) or standing stones set in a [circle](docs/play/stone-circle.png), an arc or two facing rows. Look for the richest burials on its [crown](docs/play/crown.png) and rings of smaller mounds beyond. Some of the outer cairns have already been picked over. A stone cap takes a pickaxe or a crowbar. If the entrance lies buried, bring a shovel.

Stand beside any face of a buried mound and press **W**, then a direction, or right-click the mound and choose **Dig out the buried entrance**. The map records the entrance when you finish. On ordinary soil, press **W** then **5** to dig underfoot. A fresh patch might hold a small find. Pick it up with **,**. Press **E** to search the walls of cairns and crypts for hidden doors.

Even a plundered cairn can hide a loose stone, a plastered niche or a secret door. Walk within two tiles of a visible wall for one chance to spot it. Look for a direction in the log and [gold corners on the tile](docs/play/passing-glance.png). Step beside it and press **X** or click to open it. If you suspect you missed something, bring a light and press **E** to search. Behind a secret door, watch for a guard and check the coffin lid for traps.

**Lower cairns.** A few cairns on the first field have a second stair. Once you know the entrances of three upper crypts, ask a named adventurer on the moor about deeper cairns. Take your bearings from where you spoke. The lead points to a mound with a second stair you have yet to see.

Step onto the stair or press `>` beside it to descend into [older halls and side chambers](docs/play/first-field-lower-cairns.png). Light a torch with **L** and press **E** to search for floor traps before approaching a grave. In some freshly generated cairns an earthen track starts at the landing and goes the long way around the hall. Return up the same stair with `<`. Both floors share the cairn’s disturbance.

At a [stone bridge over a pit](docs/play/lower-cairn-bridge.png), lighten your pack until you’re unburdened, then press **S** to sneak across without a balance check. Press **S** again to walk normally. If you fall, move towards a clear stretch of bridge or bank to climb out. Carrying a rope saves you a hard **Dodge** check.

**Keep a way out.** Save a point of stamina to back away under guard with **Shift** and a direction. Trying to run on foot when spent turns into a walk. Walking out of reach can give each pursuer a free blow unless they are winding up a heavy attack or left open.

If you fall, the report shows your last recorded trouble or condition, where to look for your gear, and what you keep. On the marked level, open the map with **M** and cycle through marks with **Tab**. In Forgiving mode, **Continue** also completes your rescue if you quit before waking up.

Noise, looting and damage raise **Cairn disturbance**. Each cairn remembers its score. Every ten turns inside, a bone-walker may claw up from the floor or a ghost may appear. The higher the score, the greater the risk. In tier 1 and 2 crypts, each ghost has a 98% chance to be a poltergeist and a 2% chance to be a mourning shade. Poltergeists hurl loose goods, stones and bones. Each throw raises Dread. Break their line of sight or wait for them to fade. Pick up any thrown treasure at your feet.

Ask the alehouse keeper, passing burglars or a peaceful crew about other expeditions. Use **U** to check their latest stories. A crew preparing for the maze names its destination. Watch for [their lantern at the trailhead](docs/play/rival-expedition.png) on the way out. You can follow them across the moor and down the stairs, stop them to talk or fight, or get to the room first to spoil their dig. A hasty retreat can leave coins and tools behind.

After your first trip home, look for a [crew leaving camp](docs/play/crew-camp.png). The journal (**U**) lists who carries the lantern, who fell and what the survivors remember. Diggers taking the same trail start at peace unless their leader holds a grudge or thinks poorly of you. Helping a digger can pay off later if they take charge.

At peace with a crew, choose [**Talk about this dig**](docs/play/crew-terms.png). Walk through their cairn freely. If they see you trying to open a grave, heed the warning or expect a fight. You can buy the claim, try to talk them out of it or agree to work together. Take **40%** of the ordinary finds or bargain once for **60%** and risk getting **25%**. Follow them to the same lid and stand beside it. The work goes faster together, but a trap can still catch you. Your share waits at the grave. Pick it up before leaving.

[**Bogwalkers**](docs/play/bogwalker.png) wander among the outer mounds. They move slowly enough to outpace on foot. More rise in rain or fog and as robbers disturb the graves.

![A plundered barrow on the field, its way in dug open](docs/play/field.webp)

The hill and its doorway give you a clue to the size of the first level. A low cairn with a rough stone lintel usually holds one chamber. Look for red shields over a barrow with two or three chambers, or a bronze sun over a great barrow with four to six. [Compare the three entrances and their interiors](docs/play/crypts.png).

Stand by the entrance or point at it to read the burial type below the minimap. Warrior graves favour arms, priest graves favour writings and offerings, and gemstone graves favour stones and jewellery. There are also family, merchant and royal burials. On the way down, read the [tally of gifts and the trap makers’ marks](docs/play/burial-signs.png) in the log. A rich tomb may already have been robbed.

A stone coffin with a single silver coin and no bones can be a [decoy](docs/play/burial-decoy.png). Examine it again for a direction. Stand near the indicated floor or wall and press **E** to search. If you uncover the [true coffin](docs/play/burial-coffin.png), pry it open. A crowbar saves time.

Open the local map with **M** and zoom in with **+**. Look for the same cairns and standing stones you passed on foot. An empty doorway marks an open passage, a slab marks a closed one, a broken post marks a robbed mound and a cross marks a collapse.

**Heading home?** The first cairn field has no signpost. Anywhere on its surface, click [**Country map** below the minimap](docs/play/cairn-country-button.png) or press `<`. You can also right-click your character and choose **Back to the map of the country**. Lose any pursuers and lighten your pack if you can’t move. The [map opens with camp selected](docs/play/cairn-country-map.png). Press **Enter** to walk home and **Enter** again when you arrive to enter camp. On later fields, use the signpost at the trailhead.

![The explored moor with several burial hills and their entrances](docs/play/moor.webp)

Underground it is black without a light. Torches burn down, sound carries, and what you have seen is remembered on the map (M). Chalk marks (K) help you find your way back. Sarcophagi, urns and niches hold grave goods, and traps and the dead guard them. Everything you try is a roll of two dice plus a rating against a target, printed in full in the log.

Six of the dead have ways of their own. A **barrow hound** howls and wakes the rest, but drops everything for a piece of meat. A **barrow bowman** shoots along a line you can see and step out of. A **cairn walker** wears its cairn until you knock it off. A **keener** keeps away and cries. A **pyre-dead** is still burning, and water puts it out. An **oathman** stands behind a shield that only a heavy blow will split.

![An eight-sided grave by torchlight, a looter on the stair](docs/play/crypt.webp)

If something follows at the edge of your light, press **D** or click the figure. Ask its name and listen to a memory. A voice from the court of the Hesk, one of the first dead and a lost adventurer each have a different favour to ask. You might even recognise a looter who died in your camp's service. A question can wait while you fight. Open the conversation again to answer it or check a promise. Speech takes no turns.

![The first dead ask why you kept your word](docs/play/whisperer.png)

Below the barrows of the middle fields lie the maze districts: galleries of bone, drowned halls, kings' rows and the old builders' own diggings, each with its own dead, its own lords and its own tombs made by hand.

![A crossing in the Drowned Halls, water running under the paving](docs/play/maze.webp)

Bring the goods home, sell them in camp, mend and rest, and go again. Dread builds up as you see things no one should, and at three quarters of your nerve the log itself stops telling the truth. A looter who dies stays where they fell, pack and all, and the next looter of the camp can go and find them, or meet them walking.

![Haggling with the fence over an iron sword at the counter](docs/play/trade.webp)

The country has twelve fields in three rings; the old diggers sell the way to each. Rumours in the alehouse, testaments in the tombs, and a veiled buyer with errands of her own lead toward the story's end, under the farthest field. There are several ways for it to end.

![The map of the barrow country: twelve burial grounds in three rings round the camp](docs/play/region.webp)

Every hexagon of that map without a burial ground can be walked on foot too, with the woods, rivers, roads and rock the map shows. On the moor lie a few lone cairns that nobody sells the way to, in other places every new game.

Deer, rabbits, foxes and boar live in the woods and on the land beside them. They hear you before you see them, so come slowly and out of sight, or bring a bow. Meat roasted over a fire is a day's food, the outfitter buys hides, and a boar that stops and grunts at you is giving you the chance to leave.

![Deer, a rabbit and a fox under the oaks](docs/play/wild-animals.webp)

**Horses and mules.** The smith in the village down the road sells both. Either will follow you with saddlebags on, and either will carry you if the load allows. A horse halves the walk over open ground and can gallop, but it shies at the dead and wants oats where there is no grass. A mule is slower, carries more and minds nothing. They wait outside while you are in a mound, and somebody may find them there. In camp the traders buy straight out of the bags.

![A looter riding over the moor with a mule behind](docs/play/horses.webp)

![In an oak wood of the open country](docs/play/open-country.webp)

![The map of a meadow with the river through it](docs/play/open-country-map.webp)

Use **Options** to change text size, contrast, display mode, sound levels, hints, art style and action keys. Choose **Forgiving world** when making your first looter to wake in your tent at dawn if you fall. One wound will be dressed and your gear will lie where you fell. **F1** lists your keys. **F2** opens the encyclopedia.

In a fight, the red square marks your chosen foe. A gold chevron at someone's feet shows who is striking. Watch for the arrow, the flash where a blow lands and the word beside the target. A wound names the part struck. Replies play in order. You can act again at once to skip the rest of the exchange. The log keeps the rolls.

Clothes and armour go on in layers. You can wear a shirt under a coat and a cloak or surcoat over it. Add bracers, trousers and boots. Heavier armour can be louder or stiffer. The text under the pack says what each piece does.

Vials and potion flasks from the graves have no label. The same liquid is the same potion for the whole of a game, but which is which changes with every new game: drink one, smell and taste it, throw it at somebody, or pay the witch to name it. Once you know a potion, every vial of it is named, and most can then be brewed. A flask holds three draughts.

Watch what your foe is about to do. Most creatures now and then put their whole weight into one blow, and the tiles it will land on glow red a turn ahead. You always have one turn to answer: step off the marks, guard, or shove, and the words over its head say which will serve. A heavy blow that lands on nothing leaves the creature wide open, in blue brackets, for your next one. The card under the map shows your foe's head, arms, body and legs. Maim an arm and it strikes weakly, maim a leg and it falls behind you. **Aimed blows** on the right-click menu choose the place. Edges make flesh bleed, points slip past armour and blunt weapons stagger; the log adds up the damage of every blow.

Every kind of weapon has two attacks of its own, on **3** and **4**. A spear drives things back or goes through two at once. An axe hooks a creature open and then splits it. A mace rings heads and breaks bones. A sword lunges in and cuts its way out, a dagger slips round behind or is thrown, and the two-handed weapons strike everything around you. The list above your hands shows what each costs and lights up when it can be used on your foe. Point at a line to read what it does. The first opens at a rating of 1 in Melee (or the weapon's other skill), the second at 3.

There are seventeen more weapons to find and buy beside the old ones. **Crossbows** hit as hard in weak hands as in strong ones, but F has to load them before it shoots, so load yours before you open the door. The small one leaves a hand for your torch. A **sling** costs next to nothing, its stones break bone, and outdoors the ground is full of them. A **horn bow** is quick and a **long bow** reaches far. A **pike** keeps the dead three tiles away and is a poor thing to hold when one gets past the point. A **long sword** hits harder with your other hand empty, a **flail** goes round a shield, and **javelins** are thrown one after the other.

You are not the only thing worth eating down there. The dead go for rival gangs, expeditions and scavengers too, whoever is nearest. Slip past while they are busy, lead one into the other, or strike a ghoul down beside a gang and be thanked for it.

## Magic and spilled liquids

Press **Z** to see your magic and its prices. The three schools cover 12 prepared rites and 30 spells. Each school has six basic and four advanced spells. Specialists start at rating 4 in their school with three spells ready to cast.

| School | Background | First spells |
| --- | --- | --- |
| Arcane magic | Mage | Wind Blow, Spell Shield, Wizard's Light Orb |
| Blood magic | Sorcerer | Blood Lance, Blood-mend, Borrowed Strength |
| Necromancy | Necromancer | Grasp of the Grave, Raise Dead, Borrowed Eyes |

Aim with the mouse or movement keys. Click or press **Enter** to cast, or **Esc** to cancel. For a telekinetic throw, choose the object first and its destination second. Use **Z** to dismiss Mistform, the orb or a Wall of Force.

Buy a spellbook from the witch and choose **Study** under **Z**. It takes 100 turns and a Lore check. Good light helps. You keep the book. A spell scroll lets you cast once or study its spell. Studying consumes the scroll on success or a fumble. Pay a teacher in camp to improve a school. Advanced spells require rating 3.

Raise Dead gives a nearby corpse or pile of bones 500 turns in your service. For a lasting companion, harvest and prepare body parts under **Z**, then cast Assemble Undead. Green chevrons mark your servants.

Wounds splash blood around the injured. Use **Z** to fill an empty amphora with fresh or wet blood, water or oil. Pour it at your feet to keep the vessel, or throw it to smash it where it lands. Fire Hands can set a trail of oil alight. Water puts out flames but conducts Chain Lightning, even back to you.

### Preparing a rite

Press **Z** and select a rite to see its effect, recipe, price and the reason it is unavailable. Use **Tab** to open the ritual kit. Stand beside the witch in camp to buy tools, top up a recipe or buy an empty amphora. Bring your own oil, water, blood and grave goods. If the witch refuses to trade with you, the camp well takes double silver for supplies.

Try **Eternal Flame** with a lamp, oil, sulphur, silver dust, a candle and a tinderbox. Start the work and stay safe for 30 turns. You keep the tinderbox. The flame lights the way when you hold the lamp or leave it on the ground.

Starting commits the ingredients. **Esc** stops preparation. On the final turn the game rolls Witchcraft with the school's attribute and a bonus for every two school ratings. Failed rolls normally take the price. Confirm **Unseal** and **The Long Sleep** carefully. Each takes a point from the chosen attribute for good.

See the [twelve rites and recipes](docs/magic/rites.md) for all three schools.

## Controls

These are the default controls. Change action keys under **Options**.

| Input | Action |
| --- | --- |
| Numpad 1–9, arrow keys | Step, strike a creature or work on an obstacle in that direction |
| Shift + direction | Step back with your guard up, without giving a free strike |
| 5 or . | Wait a turn |
| 1, 2 | Use or draw what hangs at the belt |
| S / J / V | Sneak / run / pace (careful, usual, hasty) |
| `>` / `<` | Descend / climb stairs. On the first field’s surface or the open moor, `<` returns to the country map |
| N | Mount, get down, or whistle for a horse or mule that stands off |
| M | Open the local map and click to walk. In camp, preview the country map |
| Tab on the country map | Cycle through known burial fields |
| G on the country map | Look for herbs on the hexagon you stand on |
| Enter | On the country map, travel to the selected hexagon or enter the one you stand on |
| Tab, F, H, G | Choose a target, strike or shoot, heavy blow, guard |
| 3, 4 | The two moves of the weapon in your hand |
| Y | Yield to a gang |
| P | Push a failed roll for 3 stamina |
| T | Treat a wound, or take an antidote |
| X | Use a nearby object or talk to someone in reach. Pick by number if you have several choices. |
| , | Pick up what lies at your feet |
| L | Light or put out a torch or lamp |
| K | Chalk a mark |
| E / Q / R | Search / listen / rest |
| W | Dig with a shovel. Choose a direction, click a tile or press 5 for the ground underfoot. |
| O | Orders to hired hands |
| Z | Cast or study, manage undead, fill, pour or throw amphoras |
| B | Gather, brew and make, and read testaments |
| U / C / I | Leads and journal (Tab turns the page) / character sheet / pack |
| A | Check your condition and the meaning of each icon beside the bars. Point at an icon to read just that one. |
| Click / right click | Use or walk / menu of everything you can do there. Right-click yourself for what you carry, a pool or the well to fill a skin, or the belt and hands in the corner. |
| + / - | Zoom |
| F1 or ? | The list of keys |
| F2 | The encyclopedia |
| F4 | Review the cart lessons or the lessons from your guided trip |
| Esc or F10 | The menu (the game saves) |

### Using the pack

Before taking loot, check the projected weight in the right-click menu or the pack. The preview shows what the load will do to your steps, Agility checks and footing on a stone bridge. Check **Take all** separately. If only some of the goods will fit, its estimate covers what you can carry away.

Press **I** to see your gear, carrying limit and free space. Point at an item for its weight, size and estimated value. Click to keep it selected while you use the buttons. **Tab** and **Shift+Tab** cycle through items, including those at your feet.

![A thief's pack with a dagger selected, the belt and carried supplies](docs/play/pack.webp)

| Control | In the pack |
| --- | --- |
| Right-click or Space | Open the item's menu: eat, drink, light, bandage, read, throw, and every place it can go. A line that is barred says why. |
| Double-click or Enter | Move between the bag and open storage. With storage closed, equip gear from the bag or stow it. |
| Drag | Place an item in a slot or grid. Green shows where it fits. Drop on the ground strip or outside the panel to leave it at your feet. |
| Right-click during a drag / Esc | Rotate the item / cancel placement |
| Shift-click | Split a stack |
| W / B / D | Equip / put in the bag / drop |
| A / N | Take all from open storage or the ground / look in the next container |
| Wheel or page arrows | Browse a long pile on the ground |
| F3 | Tidy the bag without spending a turn. Items keep their orientation and split stacks stay separate. |

## Building from source

Needs [Rust](https://rustup.rs) and [Godot 4.6 or newer](https://godotengine.org/download) (the standard build, not .NET).

On Windows, double-click `build.bat`. It builds the library, imports the art and sound, and starts the game. It finds Godot from the `GODOT` environment variable, from `godot` on PATH, or from a Godot exe unzipped next to it (or dragged onto it), and says what to install if Rust or Godot is missing.

By hand, on any system:

```sh
cargo build                    # builds the extension into target/debug
godot --path godot --import    # first time only: lets Godot import the art
godot --path godot             # or open godot/project.godot in the editor and press F5
cargo test -p dungeon_core
cargo test -p dungeon_core --release --test gen_seeds --test economy --test budgets --test campaign
```

To try eleven repeatable fights, run `build.bat --combat` on Windows or `godot --path godot res://tests/combat.tscn` after building and importing. F5 restarts a fight, F6 changes opponents and F9 captures the screen and rolls. The [combat probe](docs/combat/README.md) shows what to look for.

To try magic, run `build.bat --magic` or `godot --path godot res://tests/magic.tscn`. Press Z and Enter to cast, then F6 to try the next case. The [magic probe](docs/magic/README.md) replays the original casting examples from version 0.8. For the current rules see the [ritual guide](docs/magic/rites.md). The price appears beside the caster and the result at the target. A new action interrupts the animation. Green chevrons mark magical allies and the strip below the bars counts remaining turns.

`tools/smoke_all.sh` plays every scripted scenario of `godot/tests/smoke.gd` in the real game and stops at the first that fails (set `GODOT` to the Godot binary; pass `a` or `b` for one half, or scenario names). Release builds come from `.github/workflows/release.yml` when a `v*` tag is pushed.

How the code is laid out, how to work on it and what each part does: [the handout](docs/HANDOUT.md). How the game was built, milestone by milestone: [the history](docs/HISTORY.md).

## Layout

| Path | What |
| --- | --- |
| `rust/dungeon_core` | All game rules. Plain Rust, no engine dependency, unit tested. |
| `rust/dungeon_godot` | GDExtension (godot-rust) that draws the world and handles input. |
| `godot/` | The Godot project: one scene with a `Game` node. |
| `data/` | The game's numbers and text as RON files. See `data/README.md`. |
| [Dialogue desk](tools/dialogue/README.md) | The dialogue editor. Open `tools/dialogue/index.html` in Edge or Chrome to read conversations as a map, change lines and branches, and play them, all offline. |

Rules go in `dungeon_core` and get a test; the Godot crate only shows state and forwards input.

## License

[PolyForm Noncommercial License 1.0.0](https://polyformproject.org/licenses/noncommercial/1.0.0), see [LICENSE](LICENSE). You may use, change and share the game and its source for any noncommercial purpose, as long as the notice at the end of that file goes with every copy. Selling it, or using it in a product or service that is sold, needs the copyright holder's permission.

Versions of this repository up to the commit that changed the licence were published under the MIT License, and copies taken then stay under it.
