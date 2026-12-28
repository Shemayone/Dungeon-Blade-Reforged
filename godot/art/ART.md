# Art manifest

## Launch art in `godot/front`

`python3 tools/art/startup.py` draws the crowned lich in `blade.png` (256×256)
and `blade.ico` (ten sizes from 16 to 256). The Windows export embeds the icon
in the executable. The native `boot.png` matches the first cell of `lich.png`,
a ten-by-ten sheet of 160×160 cells read across each row at 20 fps.
The blue face becomes the crowned skull, the hands rise with the sword and
the figure dissolves from the hem to the eyes. Frame 99 is black.

The blue face is a pixel-art adaptation of the [Godot icon](https://godotengine.org/press/)
by Andrea Calabró and the Godot contributors, animated under
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). The release carries
the same credit in `PLAYING.txt`.

## Game sprites

Every sprite here is original. The `spr_*` and `UI_*` files at the top level
are Petr's sprites from the GameMaker project. The subfolders are built
from the sources in `tools/art/`. Run

```sh
python3 tools/art/build.py
```

The build is deterministic, so a rebuild that changes nothing leaves git
clean. Unless noted, strips are laid out left to right, one frame after another,
like the GameMaker exports. Use nearest filtering (the project default).

## The cart to the Grubstake

`heroic/cart.png` is the dawn panorama for the first journey and its three
lessons. Six 400×120 frames run **top to bottom** at 6 fps. The carter takes
Noll, the hooded player, Radnar and Wren between the stones and the tents.
The draft horse walks, the wheels roll, the road passes under them and
the pennants and smoke move above camp. Both art styles share the strip.

`ONLY=cart python3 tools/art/build.py --extra` rebuilds it from
`tools/art/cart.py`. Run `python3 tools/art/test_cart.py` to check the
stored frames, their order, and the walk and wheel cycles.

## The Grubstake

The overhead camp uses the same 32-pixel grid as the moor. The ground
strips in `camp/` are turf and clay. Four bits in the clay frame join
paths to the north, east, south and west. The canvas strips pair a closed
roof with the exposed floor for each dye. The inn, forge, infirmary and
bunkhouses use the same pairs for each building stage. Furnishings are
placed from the floor plans in `data/camp.ron`.

The two-frame seated poses use the heads, coats and gear from the
64-pixel character strips. Each has a stool, bent legs and new boots.
Rebuild with `tools/art/build.py` after changing those strips. To rebuild
just the camp from existing characters, set the environment variable
`ONLY` to `grubstake` and run `python3 tools/art/build.py --extra`.

What goes on in the camp has three scripts of its own, run by themselves:
`camp_life.py` (carts, the ring, signs, tables), `camp_ground.py` (trodden
earth, clutter, the palisade as it is built) and `camp_folk.py` (those who
live there by their work). `horses.py` draws the beasts in harness.

## Opening screens

Run `python3 tools/art/opening.py` to rebuild the lossless WebP files in
`../front/`. The vault and moor share a palette of 26 colours. The source
combines pixel patterns for the faces, hands and props with filled shapes
for the larger silhouettes. The lettering has its own cut outlines.

| File | Native size per frame | Frames | Scale at 1280×720 |
| --- | --- | --- | --- |
| `vault.webp` | 174×174 | 4, sword glint and embers | 4× |
| `moor.webp` | 320×124 | 4, torch and barrow lights | 4× |
| `title.webp` | 166×64 | 1, silver and gold title | 3× |
| `title_scene.webp` | 320×180 | 64 in rows of 8, torch, eyes and the fires in the arches | 4×, the whole page |
| `title_words.webp` | 152×76 | 64 in rows of 8, the title with the torch playing on it | 4× |

The last two are the title page of the new art style and always play
together, frame for frame, at 24 a second. Everything that moves goes
through whole rounds in the 64, so the loop has no seam. `python3 tools/art/title_scene.py` paints both
(it needs numpy and scipy): `easel.py` holds the brushes, `title_skull.py`
the skull, `title_letters.py` the letters. `vault.webp` and `title.webp`
belong to the title page of the old style.

The interface uses [New Rocker](https://github.com/google/fonts/tree/main/ofl/newrocker)
for headings and [Jersey 10](https://github.com/google/fonts/tree/main/ofl/jersey10)
for smaller text. Both are distributed under the SIL Open Font License
([New Rocker](../front/NewRocker-OFL.txt), [Jersey](../front/Jersey10-OFL.txt)).

## Ending pictures: `endings/`

Run `python3 tools/art/endings.py` (or `ONLY=endings python3 tools/art/build.py --extra`).
The four pictures use the opening pictures' inks and are shown at 2x on
the ending screen, one for each world after the story.

| File | Size | Shows |
| --- | --- | --- |
| `quiet_moor.png` | 240×80 | Dawn on the moor, the princess and the looter on the trail home |
| `last_of_the_line.png` | 240×80 | A walled town at night, a crown laid on a barrow above it |
| `two_queens.png` | 240×80 | Two crowned sisters under a red moon, the dead bowed on the moor |
| `new_serpent.png` | 240×80 | Open barrows, the dead walking, a coil and a red eye in the cloud |

## Conventions

- **Highlighted frames.** Like the original chest and door, things the
  player can click come in pairs: plain frame, then highlighted frame. The
  frame for state `s` is `2*s` and its highlight `2*s + 1`.
- **Facing.** Creatures face right. Mirror horizontally for left.
- **Pixel scale.** World art is 1:1 on 32px tiles. Inventory art is 16
  pixels per grid cell, so it is crisp at an integer scale of 2 in the 40px
  inventory cells (scale = floor(cell / 16)). The mound pieces and
  `surface/mound_entrance.png` are 64px frames shown in 32px tiles, like
  `spr_barrows_tileset_2`.

## Items: `items/`

For every item kind, two files named by the item's display name with spaces
and dashes turned into underscores (`ItemKind::name()`, e.g. "two-handed
sword" -> `two_handed_sword`, "ring with a gem" -> `ring_with_a_gem`):

| File | Size | Frames |
| --- | --- | --- |
| `items/<slug>.png` | 64x32 | lying on the floor: 0 plain, 1 highlighted |
| `items/<slug>_inv.png` | 16 px per cell | one frame, sized to the item's grid size |

The sword, torch, chainmail coat and bag keep Petr's sprites
(`spr_i_*`), so they have no file here.

Item kinds in `entity.rs` today: dagger, knife, spear, axe,
two_handed_sword, two_handed_axe, mace, two_handed_mace, bow, shield,
handaxe, pickaxe, shovel, scroll, oil_lamp, oil_flask, crowbar, rope,
bandage, arrows, chainmail_coif,
chainmail_legs, leather_cap, leather_coat, leather_legs, leather_boots,
linen_boots, sandals, linen_tunic, coins, chalice, amphora, gem, plate,
necklace, ring, ring_with_a_gem, necklace_with_a_gem.

`tools/art/items_tools.py` draws four more items for the schools. The
`arcane_spellbook`, `blood_spellbook` and `necromancy_spellbook` each
take one by two cells. A star, a drop or a skull marks the binding.
The single-cell `spell_scroll` has a violet seal.

`tools/art/items_tools.py` draws the single-cell `wooden_mug` with foam
and `empty_mug` without it. The `beer_skin` uses the waterskin with a
yellow cord at the neck. Draining it restores the ordinary waterskin.
The `burial_cup` is the silver goblet with blood above the rim, and
becomes that goblet when it is emptied. The `skin_of_blood` has a red
cloth at the neck, the `foul_skin` is slack and crusted.

`tools/art/items_game.py` draws what a hunter brings home: `raw_meat`,
`roast_meat` and `rabbit_skin` in one cell, `fox_pelt` in one by two, and
`deer_hide` and `boar_hide` in two by two.

`tools/art/items_outdoors.py` draws what is lived on in the open country:
`firewood`, `berries`, `mushrooms`, `raw_fish`, `roast_fish`, `smoked_meat`,
`honeycomb` and `rod_and_line`. `tools/art/items_wilds.py` draws `fleece`, `elk_hide`,
`bear_pelt`, `wolf_pelt`, `feathers` the `snare`, the `withy_trap` and the `fur_blanket`.

`tools/art/blade.py` draws everything of the Dungeon Blade: the items
`piece_of_a_blade`, `dungeon_blade` (three dark seams where the pieces
met), `hungry_blade` (black, a red channel, a guard of thorns) and
`speaking_blade` (pale, with green writing), the sheets `held_blade_*`,
`held_hungry_*` and `held_speaking_*`, and `portraits/speaking_blade.png`,
Radnar's own portrait as a polished blade gives it back. Rebuild with
`ONLY=blade`. Hild on the road is the camp's `creatures/smith.png`.

`tools/art/below.py` draws the people below. `creatures/hollow_elder.png`,
`hollow_child.png` and `hollow_boy.png` (the lamplighter with the short
ladder), `ghoul_king.png` and `ghoul_guest.png` are strips of four 64×64
frames, and the first three have small people low in the cell. The furniture is
64×32: `structures/hollow_table.png`, `king_table.png`, `kept_lamp.png`,
`pallet.png` and `three_skulls.png`. The portraits are `hollow_elder`,
`hollow_boy` and `ghoul_king`, and the item is `wrapped_body`. Rebuild with
`ONLY=below`.

`tools/art/gate.py` draws who opened the gate. `creatures/chamberlain.png` and
`kings_rider.png` are strips of four 64×64 frames.
`structures/dead_rider.png` and `dead_sergeant.png` hold two 64×64 frames, plain
and lit for when they are pointed at. The portrait is `chamberlain`, and the
items are `gate_letter` and `castle_key`. Rebuild with `ONLY=gate`.

`tools/art/sought.py` draws whoever the jobs of the village lead to:
`structures/sought_digger.png`, `sought_carrier.png`, `sought_hallam.png`,
`sought_boy.png` and `sought_dead_boy.png`, two 64×64 frames each, plain and
lit. Rebuild with `ONLY=sought`.

`tools/art/wyrm_portrait.py` draws who is spoken with under the ground at the
end: `portraits/wyrm.png`, lit from its own throat, and `black_slab.png`, which
it talks through while the stair is shut. Rebuild with `ONLY=wyrm_portrait`.

Drawn ahead for items the design documents propose (name the new
`ItemKind` so its slug matches, and it picks up its art; grid size in
brackets):

- Tools and supplies: chalk, alarm_line, spikes, key (2x1), rations,
  waterskin, lockpicks, sack, pack (2x2, a bigger carried container)
- Brews: healing_draught, antidote, fire_pot
- Grave goods: urn (2x2), bowl (2x2), goblet (1x2), drinking_horn (1x2),
  torc, brooch, arm_ring, amber, grave_figurine, burial_mask (2x2),
  organ_jar (1x2), sealed_testament (clay tablet), black_jar (1x2, a hand of the lich's jar lifted whole; tools/art/items_extra.py), seal_stone (1x1, the keepers' round stone cut with a closed eye; tools/art/items_extra.py), folded_letter (1x1, her letter under red wax; tools/art/items_extra.py)
- Potions and small helps (tools/art/items_potions.py): vial, empty_vial,
  potion_flask (1x2) with potion_flask_2, potion_flask_1 and
  potion_flask_empty for what is left in it, smelling_salts, splint (1x2),
  whetstone, caltrops, watch_candle, clatter_pot, pot_of_grease, chalk_dust.
  caltrops_scattered and watch_candle_lit are what lies on the floor. A
  liquid is drawn in the three purples of the palette and nothing else in
  these pictures is: the game puts the colour of the potion's look in their
  place (`liquid` in `wardrobe.rs`), as `items/vial_inv@7.png`.
- The second lot of weapons (tools/art/items_arms.py): horn_bow (1x2),
  hand_crossbow (2x2), crossbow (2x3), heavy_crossbow (3x3), short_sword
  (1x2), long_sword (1x4), falchion (1x3), estoc (1x4), pike (1x4),
  halberd (2x4), javelin (1x3), war_hammer (1x3), flail (1x3),
  quarterstaff (1x4), bolts, sling_stones. The long bow, the great sword
  and the sling are in tools/art/items_extra.py.
- The second lot of grave goods (tools/art/items_grave.py):
  pair_of_earrings, single_earring, hairpin, circlet, belt_buckle,
  cloak_chain, seal_ring, wide_cuff, anklet_with_bells, collar_plate (2x2),
  set_of_scabbard_fittings (1x2), string_of_amber_beads,
  string_of_blue_glass_beads, bone_pendant, bone_comb, ivory_comb,
  bronze_mirror (1x2), perfume_bottle, clay_grave_lamp, candle_holder
  (1x2), incense_burner (1x2), hand_bell, bone_dice,
  handful_of_gaming_pieces, full_set_of_gaming_pieces, clay_toy_horse,
  bundle_of_family_papers, painted_grave_cloth (2x2), small_god,
  carved_ivory_box, organ_jar_with_a_silver_lid (1x2), and the stones
  moonstone, opal, emerald
- The twelve artifacts of the kept houses (tools/art/items_artifacts.py):
  tithe_scales, otter_clasp, hearth_ring, lampbearers_helm (2x2),
  reed_whistle, smith_kings_nail, reckoners_tally, quiet_hand,
  old_standfast (1x4), gravewifes_thimble, mourners_hood,
  crown_of_the_low_door (2x1). An apostrophe in a name is left out of
  the file's
- Sorcerous: bone_wand, cursed_amulet

From the design document's Items and economy tab: long_spear (1x5),
great_sword (2x4), long_bow (1x4), sling (1x2), medium_shield (3x3),
large_shield (4x3), grapnel (1x2), probing_pole (1x4), plank (1x3),
block_and_tackle (2x2), hand_mirror, flint_and_steel, caged_finch (1x2),
candle, bedroll (2x2), flask_of_spirits, smoke_pot, ghost_salt,
vellum_and_ink, burial_cloth (2x2), incense_block, carved_panel (2x4), and
the gems jet, garnet, pearl, amethyst, sapphire, ruby.
parted_rope (1x2, a rope gnawed through in two coils; tools/art/items_extra.py) goes with them.

For brewing (`data/recipes.ron`): bog_herbs, spider_gland, grave_mold,
salt, wax, small_pot, bright_oil, weak_venom, strong_venom, sleep_dust,
woundwort, vervain, monkshood, pine_resin, wound_salve, calming_draught.

For the looter's own traps (`data/snares.ron`): crossbow_mechanism (2x2).

Items without a size in brackets are 1x1.

**Makes.** Items with a make (`Item.make`: copper, bronze, silver, gold)
also have one pair of files per make, so gold coins and silver coins look
different: `items/<slug>_<make>.png` and `items/<slug>_<make>_inv.png`,
laid out like the plain files. Look these up first when the item has a
make, and fall back to the plain `<slug>` files otherwise. Kinds with
makes: coins, chalice, plate, necklace, ring, ring_with_a_gem,
necklace_with_a_gem, torc, brooch, arm_ring, goblet, drinking_horn,
grave_figurine, burial_mask, bowl, and of the second lot the jewelry in
metal, set_of_scabbard_fittings, candle_holder, incense_burner, hand_bell
and small_god. A copper bowl is fired clay.

`gem` is the stone before it is identified: a rough grey stone with a
glint, so it no longer looks like a sapphire. The antidote is a tall
sealed vial, unlike the round healing draught.

## Creatures: `creatures/`

The [barrow bestiary](../../docs/bestiary.png), camp folk, hired hands
and princess use the looters' palette and black outline. Each strip has
four right-facing 64×64 frames.
The renderer takes the frame width from the height of the strip.

The filename is `creatures/<slug>.png`. Replace spaces and hyphens in
`ActorKind::name()` with underscores, as in `bone_walker` and `rat_pack`.

| Frame | Use |
| --- | --- |
| 0 | idle |
| 1 | idle, second beat (alternate with 0 about twice a second) |
| 2 | attack, shown for a quarter second when it strikes |
| 3 | fallen or dormant, except that a sleeping stone warden stands in frame 0 |

The roster comes from [data/creatures.ron](../../data/creatures.ron).
The gang leader has a horned helm and axe, while rival looters carry a
lantern and pick. The gallery also includes the blood sorceress, grave
mold and three whisperers. The game draws the mold's first frame.

`tools/art/creatures_spirits.py` draws `creatures/poltergeist.png`.
In the first two 64-pixel frames a loose stone rises over one claw
while a bone spins in the air beneath the face. Both claws stretch
out for the throw. Only dust, stone and bone remain in the last frame.
Like the mourning shade and wraith, the poltergeist casts no shadow.

`tools/art/creatures_dead.py` draws `creatures/waiting_husband.png`, the armoured
dead man of the couple's tomb. He holds out the hand with the ring on it, palm
up, and a blow is the same arm swung.

`tools/art/creatures_dead.py` draws `creatures/bogwalker.png`. Two tall
reed heads sway over a torn red cloak as the bogwalker stoops. One foot
is bare and the other wears a boot. A wet hand reaches ahead in the
attack frame. In the last frame the knees fold and the eyes go dark.

`tools/art/creatures_barrow.py` draws the six dead of `data/barrow_dead.ron`:
`barrow_hound.png`, `barrow_bowman.png`, `cairn_walker.png`, `keener.png`,
`pyre_dead.png` and `oathman.png`. The bowman and the oathman hold their attack
frame while the move is on its way, so the drawn bow and the raised shield are
what warns of it. The fallen frame of the first three is also what they look
like before they are found out. Three have a second strip for when a looter has
got what they wore off them: `cairn_walker_bare.png`, `pyre_dead_out.png` and
`oathman_bare.png`. The same figures in the newer style are in
`tools/art/barrow_dead.py` (`python3 tools/art/heroes_build.py barrow_hound
barrow_bowman cairn_walker keener pyre_dead oathman cairn_walker_bare
pyre_dead_out oathman_bare`).

`tools/art/whisperers.py` draws the Hesk witness (`whisperer`), first dead
(`whisperer_bronze`) and adventurer (`whisperer_lost`). Each 64-pixel
creature strip holds a still figure, a turned head, a kneeling figure and
a watchful face. The three figures share the looters' proportions, cuffs and
one-pixel borders, with tapering wisps below the waist. The witness carries a tablet and staff, the first dead
a bronze bird, and the adventurer a broken sword and pack. The renderer
sets the transparency. `player/whisperer_fallen.png` carries the nine
spectral looter silhouettes in `Background::ALL` order. [Compare the portraits and poses](../../docs/play/whisperer-faces.png).
Each matching strip in `portraits/` has three 96-pixel
faces that emerge from shadow in the same blue, green or violet as the apparition. Run the creature
build and `ONLY=whisperers python3 tools/art/build.py --extra` to redraw.

The village is drawn by three scripts, all into `village/`.
`tools/art/village_art.py` reads the plans in `data/village.ron` and paints
each house twice, 32 pixels a tile: with its roof on and with the roof off and
the rooms furnished (`barn`, `longhouse`, `croft`, `forge`, `tavern`, and
`cottage` with a pair for each of three households). It also draws `props.png`
(64×72 frames like the trees: bench, lantern dark and lit, well, hayrick,
logs, trough, hive, scarecrow), `cart.png`, `fences.png` (a 32×48 frame for
each set of neighbours: north 1, east 2, south 4, west 8), `crops.png` (a row
of four tiles for each crop), `hearth.png`, `forge_fire.png` and `smoke.png`.
`tools/art/villagers.py` draws the ten people, six 64-pixel frames each (two at
rest, two at work, two sitting with something in the hand), `asleep.png` (a
head on a pillow for each, in the order of the list) and `fowl.png` (goose, hen
and dog, two steps and a rest each). `tools/art/village_portraits.py` draws the
eight portraits. These sheets serve both art styles.

`tools/art/wildlife.py` draws the animals of the woods: `deer.png` (a
stag), `deer_hind.png`, `rabbit.png`, `fox.png` and `boar.png`. Each strip
has five 64-pixel frames: at ease, a breath, running, dead on its side, and
feeding with the head down. The dead frame also lies on the ground as the
carcass, and the third is the boar's charge. The game picks stag or hind by the
animal's number. Run `python3 tools/art/wildlife.py` to redraw them.

`tools/art/wildlife_more.py` draws the ones further out with the same five
frames: `wolf.png`, `bear.png`, `elk.png`, `grouse.png`, `duck.png` and `sheep.png`. The
last frame goes by kind: a wolf with its head down, a bear on its hind legs, the
others feeding.

Edit the pixel patterns in `tools/art/creatures_*.py`. The common drawing
helpers in `tools/art/bestiary.py` use the same one-character inks as
`players.py`. Rebuild and compare the four poses with the shipped strips
from the repository root.

```sh
python3 tools/art/build.py --creatures
python3 tools/art/test_bestiary.py
```

The Wyrm (`creatures/lich_dragon.png`) is drawn three tiles large (`WYRM_TILES` in
`art.rs`), feet on its own tile, so its frames are 96×96: the usual four, and two beats of
one breath in `creatures/lich_dragon_asleep.png`. `tools/art/wyrm_sheet.py` draws both, with
round limbs from `flesh.py` (`ONLY=wyrm_sheet python3 tools/art/build.py --extra`).
`tools/art/wyrm_hall.py` draws its hoard and the choked shaft (`ONLY=wyrm_hall`).

The [camp folk](../../docs/camp-folk.png) use the looters' 64×64 figure
and palette. From left to right they are the fence, smith, outfitter,
alehouse keeper, old digger, bonesetter, hedge witch, hireling and veiled
buyer. Frame 2 shows a trade gesture. The Sealkeeper (`creatures/sealkeeper.png`, `tools/art/creatures_folk.py`) wears a grey hood and holds a round seal-stone in a grey tent.

The [alehouse market](../../docs/play/market.png) adds two strips from
`tools/art/creatures_folk.py`, `figurine_collector.png` and `goldsmith.png`.
`tools/art/grubstake.py` draws the two 128×64 displays in `camp/market.png`.
Each spans two tiles under a single trader. The passers-by use the existing
background strips in both directions.

The eleven [camp portraits](../../docs/play/camp-portraits.png) in `portraits/<person id>.png`
are 48×48 on transparent backgrounds. Run `ONLY=camp_portraits python3 tools/art/build.py --extra`
to draw them from the face patterns in `portraits.py` and the clothing and details in
`camp_portraits.py`. Retired looters and passing burglars use the background miniatures.

The New style has [eleven 48×48 faces](../../docs/play/camp-portraits-heroic.png)
in `heroic/portraits/<person id>.png`. Eyes, clothes and outlines are drawn
directly on the pixel grid. Dialogue shows them at four times their size.
Run `python3 tools/art/heroic_portraits.py` on its own with Pillow. Add
`--preview faces.png` for a proof sheet in the dialogue colours without writing
game files. Old keeps the original faces.

The nineteen pictures of what is met out in the country, `portraits/road_*.png`, are 96×96 night
and dusk pieces from `tools/art/road_portraits.py` (`ONLY=road_portraits`): footpads, a way
that is lost, a fellow digger, dogs, one of the dead and a light over the bog.

Run `ONLY=camp_guests python3 tools/art/build.py --extra` for [Radnar](../../docs/play/radnar.png)
and [Varashi](../../docs/play/varashi.png). Each has a transparent 96×96 portrait in
`portraits/` and four 64×64 frames in `creatures/` under the same name, `radnar.png`
or `varashi.png`. Both use the looter poses for idle, idle beat, attack and fallen.
The hired fighter keeps her strip in the field.

Run `ONLY=grubstake python3 tools/art/build.py --extra` for the camp. The overhead
cloth in `fly`, `hut`, `pair`, `crew`, `shop`, `buyer`, `smith`, `healer`, `inn`,
`bunk` and `lodge` uses the noise function from `moor.py` and nine shades per dye.
Each cell is 32 pixels across. The south threshold matches the plan’s door column.
The wagon, board and furniture are in `wagon`, `post` and `fittings`.
`camp/customers.png` holds six 64×64 frames per background in player order.
The pairs show a wooden mug, a skin being filled and a sleeper in a bedroll.
`tools/art/grubstake.py` draws them and `test_bestiary.py` checks the strip.

The [sisters’ portraits](../../docs/play/sisters-portraits.png) are 96×96
with transparent corners. Run `ONLY=maelis_portrait python3 tools/art/build.py --extra`
for `portraits/maelis_sleeping.png` and `portraits/maelis.png`. Use
`ONLY=ysveth_portrait` for `portraits/ysveth_veiled.png` and `portraits/ysveth.png`.
The HUD draws them at double size between the minimap and the hand bar.
`tools/art/vergevil.py` draws `portraits/vergevil.png` and his four 64×64 frames in
`creatures/vergevil.png`, in moss wool over old mail. Rebuild with `ONLY=vergevil`.
`tools/art/odrun.py` draws his teacher twice: `portraits/odrun.png` and the four
64×64 frames of `creatures/odrun.png` for her life in camp, and
`creatures/half_hand.png` for the way she is met under the hill. The left hand has
two fingers in all of them. Rebuild with `ONLY=odrun`. The figures of the other art
style are `odrun` in `folk.py` and `half_hand` in `beasts.py`
(`python3 tools/art/heroes_build.py odrun half_hand`).

`portraits/taranor.png` is their father, lit from his left as in the prologue film.
Run `ONLY=king_portrait python3 tools/art/build.py --extra` for him.

The [Red Princess](../../docs/play/red-princess.png) has three strips in
`tools/art/creatures_sorceress.py`. The tent uses `veiled_buyer.png` until
`buyer_unveils`, then `unveiled_buyer.png`. She holds one finger to her
lips and rests her other hand on her knee. Only the candles move in
frames 0 to 2. In `blood_sorceress.png` she lifts her veil behind one
shoulder and a drop of blood hovers above her cupped palm.
Two spectral arms appear in frame 2 and the spell vanishes in frame 3.

The [hired hands and Princess Maelis](../../docs/hirelings.png) have
their own action poses in frame 2. The hiring-post trader keeps the
separate `hireling.png` strip.

[Maelis](../../docs/play/maelis.png) wears a torn ivory gown and a turquoise
stone. `tools/art/creatures_living.py` draws her with both wrists chained in
`princess.png`. When the chain falls, `princess_free.png` shows her awake
or `princess_sleeping.png` shows her still asleep if her time ran out.
In the idle frames her hand hangs limp in sleep and turns palm up when
she wakes. Her shadow uses the same pose and sheet.

| Figure | Equipment and action |
| --- | --- |
| `torchbearer` | Swings a burning torch forward. Spare torches ride on the back. |
| `porter` | Carries a wicker pack and red bedroll. Swings a cudgel. |
| `digger` | Swings a pick with both hands, with a shovel slung behind. |
| `lore_reader` | Jabs with a bronze forked staff while carrying a lantern. |
| `man_at_arms` | Thrusts a nicked sword past a round shield bearing a white serpent. |
| `princess` | Raises one hand, drawing the chain between her wrists taut. |

## Structures: `structures/`

32x32 frames in (plain, highlighted) pairs per state, in this state order:

| File | States |
| --- | --- |
| urn | intact, cracked, smashed |
| organ_jars | intact, broken |
| coffin | closed, open |
| bridal | his coffin shut, open, hers shut, hers open, hers broken, the bride's own plank coffin open |
| sarcophagus_open | open (pairs with `spr_sarcophagus` closed) |
| sarcophagus_lid_trap | closed (identical to the plain sarcophagus), triggered |
| niche_wall | intact, searched (full wall-face tile) |
| graves | from `remains.py`, 16 pairs: open cist, tomb and great tomb with a skeleton; the same emptied; coffin and maze sarcophagus emptied; searched niche of a cairn, barrow and great barrow with its bones; maze niche emptied; pit grave shut, half dug, open, emptied |
| remains | plain, looted |
| dead_looter | body with pack |
| altar | bare, with offerings |
| offering_table | bare, with grave goods |
| plinth | empty, with gold idol |
| statue_necklace | wearing necklace, without |
| statue_turned | facing down, right, up, left |
| lever | up, down (overlay on a wall face) |
| fresco | plain, lit (full wall-face tile) |
| inscription | plain, read (full wall-face tile) |
| brazier | unlit, lit_a, lit_b (alternate a/b) |
| candles | unlit, lit_a, lit_b |
| web | intact, burnt |
| bones | variant 1, 2, 3 (decor) |
| hoard | variant 1, 2, 3 (decor, `tools/art/wyrm_hall.py`) |
| old_shaft | choked with earth (`tools/art/wyrm_hall.py`) |
| stash_chest | closed, open |
| throne | empty |
| flagstone | in place (found), lifted (the hollow open) |
| vault_seal | shut with an altar cut on it, shut with a closed eye, standing open, shut with three rings, shut and plain |
| mosaic | its line unfollowed, followed |
| bronze_ear | the ear of the Mother's Ear, set in a wall face, its bowl under it |
| reliquary | shut, open |
| scales | hanging uneven, level |
| keepers_seal | stone half seated, stone seated in a mound's mouth |

`structures/grave.png` (plain, highlighted) is stones heaped over a looter of the camp, the flattest set upright at the head; it replaces `dead_looter` once the body is laid out. A risen looter has no sheet of its own: it is the dead looter's own `player/` figure drawn pale.

`structures/pillar.png` is drawn over a floor tile and is never
highlighted: plain frames intact, broken.

## Obstacles and traps: `obstacles/`

32x32, (plain, highlighted) pairs per state unless noted:

| File | States |
| --- | --- |
| stuck_door | stuck, forced_open, broken (doorway tile) |
| portcullis | down, half_raised, up (doorway tile) |
| bricked_wall | intact, cracked, holed, broken_through (full wall-face tile) |
| rubble | full, half_cleared, cleared |
| shaft | open, roped |
| pit | open, covered (hidden), spiked, lidded |
| rope_anchor | tied off |
| rope_up | rope hanging from above |
| capstone | sealed, cracked, broken_open |
| buried_entrance | buried, half_dug, dug_out (on grass) |
| flooded | frame a, frame b (each pair is the same frame twice) |
| traps | pressure_plate_hidden, pressure_plate_found, blade_slot, blade_sprung, floor_spears_down, floor_spears_up, dart_hole, dart_fired, gas_vent, gas_vent_puffing, slab_raised, slab_down, warded_seal, warded_seal_broken |
| chalk_marks | plain frames, no pairs: arrow, cross, circle, skull, tally, x |

Hidden states (pressure_plate_hidden, pit covered) should not be
highlighted, since the highlight outlines them.

## Tiles: `tiles/`

One tileset per maze district, each with exactly the layout of
`spr_wall_tileset.png` (15 frames: 0-3 floor, 4-6 wall faces, 7 left
column, 8 right column, 9 bottom-left, 10 bottom-right, 11 stairs down,
12 stairs up, 13 open doorway, 14 closed doorway), so a district swaps its
tileset without other changes: ossuary, kin_vaults, keepers_quarters,
drowned_halls, shrine, warriors_rest, kings_row, old_diggings, the_deep.

`tiles/special.png`, opaque floor tiles: water_shallow_a, water_shallow_b,
water_deep_a, water_deep_b, causeway, mud, dirt, rubble_floor,
blood_stain, scorch_mark, collapsed_floor, hole.

`tiles/special_overlay.png`, transparent decals for any floor: blood,
scorch, cracks.

### The stone below ground in the new style: `heroic/masonry/`

`python3 tools/art/stonework.py` writes one sheet of 8×15 cells for each
district, `the_deep.png` for the last level, `old_stone.png` for the Wyrm's
hall and whatever lies outside a district, and `water.png`. The order of the cells is at the top of the script. The
front end (`stonework.rs`) lays the floor as one patch of 8×4 tiles and
builds a wall from its coping, its face and the shadow at its foot, by what
the looter remembers. The same script turns the grey of what stands in the
halls to the colour of the stone (`FITTINGS`) and draws the door, the king's
statue, the stone coffin and the chest in place of the first `spr_` sprites.
The strips above stay for the old art. The first level under a mound keeps
its own crypts, below, and everything outdoors keeps its ground.

### Gates and depth-one crypts

`ONLY=crypts python3 tools/art/build.py --extra` draws three 288×768 sheets.
Run `python3 tools/art/crypts.py` after rebuilding to refresh the
[comparison](../../docs/play/crypts.png) and the enlarged sheets below.

| Sheet | Mound size | Material |
| --- | --- | --- |
| [`crypt_cairn.png`](../../docs/play/kit_cairn.png) | Cairn | The Root Cairn uses dry stone, clay, beakers and exposed roots |
| [`crypt_barrow.png`](../../docs/play/kit_barrow.png) | Barrow | The Shield Hall uses slate and iron with red standards |
| [`crypt_great_barrow.png`](../../docs/play/kit_great_barrow.png) | Great barrow | The Sun Vault uses green stone and bronze sunbursts |

The `chambers` scenario on seed 2 shows the [Root Cairn](../../docs/play/crypt_cairn.webp),
[Shield Hall](../../docs/play/crypt_barrow.webp) and [Sun Vault](../../docs/play/crypt_great_barrow.webp)
in play. The site determines the palette. The placement of pots, graves and stairs follows the room stamp.

All cells are 32×32. Rows and columns start at zero.

- Rows 0–8 form the octagon. Stairs, thresholds and breaks follow the actual map.
- Rows 9–14 hold the loose tiles in reading order. Indices 0–15 are stone and earth floors, 16–31 walls, 32–35 a pillar, stairs up, stairs down and a threshold, 36–39 shadows, 40–51 sherds, roots and rubble. The last two cells are the open niche.
- Rows 15–17 have a five-column gate with the mouth at (2,17). The remaining columns hold normal and highlighted pairs for an urn, closed and open graves, closed and open doors and a full niche.
- Rows 18–23 hold six 3×3 burial emblems in order from commoner to royal.

## Surface and camp

The [before and after sheet](../../docs/play/outdoor-props.png) shows twenty outdoor props shared by both art styles. The camp uses 64×64 frames. `camp_ground.py` calls `camp_props.py` for the axe stump, stacked logs, saw and boards, boulder, wheelbarrow, digging tools, spoil heap, cold fire pit, rolled canvas, tent poles, grindstone and sawhorse. `camp_life.py` draws the rack, trough, washing and pot. The cook's fire is drawn separately. The yard props use 64×72 frames. `homes.py` draws the chopping block, stretched hide and trap stand, and `village_art.py` draws the village logs.

`tools/art/moor.py` draws the field from fixed seeds. Run
`ONLY=moor python3 tools/art/build.py --extra` to rebuild these sheets.
The renderer samples them by world position so the turf and stone rings
continue across chunk boundaries. A mound's size selects its painting, with footprint width as a fallback.
Its entrance coordinates select one of the two paintings and a tint.

`tools/art/country.py` paints the [map of the country](../../docs/play/country-map.png) from the hexagons, road and places in
`data/country.ron` (`ONLY=country python3 tools/art/build.py --extra`, needs scipy). Run it
after a change to any of them.

| Sheet in `country/` | Frames |
| --- | --- |
| `land.png` | The country, 1896×1037. The middle of hexagon (q, r) is at x = 48 + 72q, y = 42 + 83r, 41 lower in odd columns. Imported with mipmaps, for the view of the whole map. |
| `marks.png` | 6×4 frames of 96×90: the camp, the twelve fields in their order, cairns, barrows, maze and deep for the lands beyond, the town of one ending, a lone cairn, two and three, and the village |
| `tombs.png` | 6×2 frames of 96×90 in `Tomb::ALL` order. The first nine show lone tombs and the last three are transparent. |
| `landmarks.png` | Two frames like them, the stone circle and the ruined tower, in the order of `Landmark` in `landmarks.rs` |
| `houses.png` | 6×2 frames like them, a kept house each, in the order of `Delve` in `delves.rs` |

| Sheet in `surface/` | Frames |
| --- | --- |
| `moor.png` | One repeating 640×512 patch of grass, stones and heather |
| `mist.png` | One repeating 768×512 painting in ten colours. The shader drifts two copies at different speeds, with the brightest wisps reaching furthest into view. Rebuild with `ONLY=mist python3 tools/art/build.py --extra` from `tools/art/mist.py`. |
| `cairn.png` | Two 192×192 hills crowned by loose stone |
| `crown.png` | A 1536×1536 transparent sheet of wind-cut turf and broken stone courses from `moor.py`. The round hill sits under the richest mounds on a new field. |
| `ground.png` | Eleven kinds of ground down the sheet, 512×512 each, from `moor.py`: heather, bracken, sedge, scree, high turf, peat, bog, shallow and deep water, ploughland and bare rock. Each is sixteen patches of 4×4 tiles, one for every set of sides the same ground goes on to (north, east, south, west are bits 0 to 3). Open sides are ragged and transparent. `Art::ground_layers` picks them for the field and the travel map. |
| `circle.png` | 14 frames of 64×96 from `landmarks.py`: the twelve of the Counting Stones from the north round by the east, the one in the middle, the soft earth. The tile it stands on is at the middle of the foot |
| `tower.png` | 9×17 frames of 64×96 from `landmarks.py`: the Toll Tower a tile to a frame as its plan in `data/landmarks.ron` has it, then its floor the same way, then four frames of the fire. Paint it again after changing the plan |
| `growth.png` | 8×14 frames of 64×72 from `growth.py` (`ONLY=growth python3 tools/art/build.py --extra`), eight looks across, one row for each `Growth` in `tile.rs` and a last one with a single crag, for where `crag.png` is missing. The tile it stands on is at the middle of its foot, and `Art::growth` lets it lean over the tiles behind. |
| `crag.png` | Three sets of 16×16 frames of 32×56 side by side, from `growth.py`: the rock on the ground, the paler rock a storey up, and the highest with snow on it. In each, down the sheet, which sides have rock as high beside them (north 1, east 2, south 4, west 8); across, the 4×4 tiles after which the beds repeat. `art::storeys` says how high the rock on a tile goes, and each storey is drawn 20 pixels above the last |
| `undergrowth.png` | 4×18 frames of 32×32 from `undergrowth.py`, a row for each `Under` in `flora.rs` |
| `../creatures/dog.png` | Five 64×64 frames from `dog.py`: at ease, the breath, at a run, asleep, nose down |
| `../creatures/horse.png`, `horse_packed.png`, `mule.png`, `mule_packed.png` | Eighteen 96×96 frames each, twelve for the mule, from `horses.py`: four at rest, two grazing, six of a walk and, for the horse, six of a gallop. They reach over the edges of their tile (`Art::blit_large`). The packed ones have the saddlebags full |
| `../creatures/rider.png` | Six 96×96 frames from `horses.py`: the near leg of the looter in cloth, bare, in mail and in three robes, laid over the beast. The rest of the looter is their own sheet down to the hips |
| `../obstacles/spans.png` | Four 32×32 cells from `engines.py`: a way over a chasm of stone, west to east and north to south, and the same of planks. Clear beside the way |
| `../obstacles/engines.png` | Nineteen 32×32 cells from `engines.py`: the swinging blade's groove, the blade on its way and across; a plate up and down; four turns of the rolling stone; the stone face shut and open; the grave fire's holes and two licks of it; a cracked floor; turf laid back and the steps under it; an arrow; the cut face under a chasm's northern edge |
| `ground_corners.png` | From `moor.py`, for each kind in `ground.png` but the rock four rows of sixteen 48×48 frames: what rounds off the corner of a tile that has that ground on two sides (north-east, south-east, south-west, north-west), for each tile of the 4×4 patch, with 8 pixels more all round |
| `boards.png` | 16×4 frames of 48×48 from `boards.py`: the split logs over the marsh, by the sides they go on to, four looks |
| `worn.png` | 12×9 frames of 64×64 from `worn.py`, laid over two tiles each way: what weather, beasts and time leave on rock, on the highest rock, on the old road, on bare turf, on the floor of a wood, on bare peat, in the mire, on ploughland and in open water |
| `trail.png` | Four 48×48 dabs of trodden earth from `undergrowth.py`, laid on each tile of a deer path and halfway to the next |
| `raised.png` | Two frames of 64×56 from `raised.py` (`ONLY=raised python3 tools/art/build.py --extra`), what a looter puts up; the foot is the bottom of the tile it stands on. The fire is the one of `features.png` |
| `tracks.png` | 5×8 frames of 32×32 from `tracks.py`: the split hoof of a deer or a boar, an elk, a fox, a wolf, a bear across, and the eight ways they point down, from north by east |
| `withy.png` | Six 32×32 frames from `tracks.py`: a willow trap in the shallows, empty and twice with a fish in it, and the three under the pointer |
| `snare.png` | Four 32×32 frames from `tracks.py`: a snare set, one sprung, and both under the pointer |
| `spots.png` | 24×2 frames of 64×96 from `spots.py`, a small place each in the order of `Spot::ALL`, and the same under the pointer |
| `birds.png` | 4×6 frames of 48×48 from `birds.py`: four beats of the wing across; raven, kite, heron, goose, the small ones and the owl down, flying right. The shadow is the same frame in black |
| `homes.png` | 6×2 frames of 176×176 from `homes.py` (`ONLY=homes python3 tools/art/build.py --extra`), a house each in the order of `Home`, by day and with a light in the window. It stands on the foot of the frame, 8 pixels in from the left |
| `home_things.png` | 18 frames of 64×72 from `homes.py`, what stands about the yards, in the order of the letters in `data/homes.ron`. The tile is at the middle of the foot |
| `goat.png` | Four frames of 64×64 from `homes.py`: two standing, two with its head down |
| `../homes/*.png` | Four frames of 64×64 from `homes_people.py` for each who lives there: two at rest, two at work. Their faces are `portraits/home_*.png` and their marks on the map `country/homes.png` |
| `clouds.png` | 256×256, grey, from `clouds.py`: how thick the cloud is. It repeats, and every share of grey covers the same share of the sheet, so a threshold is a share of the sky |
| `herbs.png` | Five frames of 32×32 from `herbs.py` (`ONLY=herbs`), a plant each in the order of `Plant`: bog herbs, woundwort, vervain, monkshood, and a pine stump bleeding resin |
| `old_road.png` | Three sets of 16 transparent 32×32 paving fragments from `moor.py`. Edge bits run north, east, south and west. The moor and travel map use the same stone courses. Where the road is broad, eight more rows at the foot of `ground_corners.png` fill the hole between four fragments and the steps along its side. |
| `barrow.png` | Two 320×288 banks with standing stones |
| `great_barrow.png` | Two 512×448 banks with stone circles |
| `portal.png`, `approach.png` | Fallback portal and path, each 3×2 tiles aligned to the mouth |
| `thresholds.png` | Six 32×32 frames in order of open, sealed, buried, plundered, collapsed and dug |
| `landmarks.png` | Six 32×32 frames for three dead thorns, a thicket, a standing stone and a carved stone |

| File | Frames |
| --- | --- |
| `surface/mound_entrance.png` | 64x64: open, sealed, buried, plundered, collapsed, dug (fallback for the original tiles) |
| `surface/features.png` | 32x32: standing_stone, standing_stone_carved, cairn_small, cairn_opened, bog_a, bog_b, reeds, path_a, path_b, bush, dead_tree, signpost, campfire_a, campfire_b, campfire_out, tent_flap |
| `camp/buildings.png` | 64x64, each covers 2x2 tiles: fence_wagon, smithy, outfitter_stall, alehouse, rumour_table, healer_tent, witch_hut, hiring_post, player_tent, palisade_gate |
| `camp/props.png` | 32x32: palisade_h, palisade_v, palisade_corner, anvil, barrel, crates, sacks, lantern_post_a, lantern_post_b, bench, well, hitching_post |
| `heroic/timber.png` | Six 64×64 frames from `python3 tools/art/camp_timber.py` replace props 0, 1, 2, 9, 10 and 11 in the New style. See the [finished palisade](../../docs/play/camp-timber.png). |
| `camp/cart.png` | 192x96, from `camp_life.py`: a cart full, half full and empty, and a covered wagon, four turns of the wheel each, headed right with the shafts in front. `creatures/horse_harness.png` and `mule_harness.png` go between them |
| `camp/diggers.png` | 64x64, from `diggers.py`: four for each background in player order. Bent over the shovel, lifting the earth, the pick raised, the pick down |
| `surface/pits.png` | 64x64, from `diggers.py`: a trial pit at four depths with its heap, a pit of the day before, a spoil heap in three sizes |
| `camp/life.png` | 64x64: sack, crate, cask, dummy, dummy struck, butt, weapon rack, hay, trough, washing, pot |
| `camp/ring.png` | 64x64: sixteen posts and ropes by which neighbours they join (up 1, right 2, down 4, left 8), then four pieces of sand |
| `camp/tables.png`, `camp/signs.png` | The tables before the alehouse, 192x64. The trade signs, 64x96, in the order of `SIGNS` |
| `camp/ground.png`, `clutter.png`, `banks.png` | From `camp_ground.py`: what is trodden over (64x64), what stands in the way (64x64), and four swells of the ground (256x128) |
| `camp/works.png` | 64x64: timber, a low stack, trestle, the trench across and down, a stake half driven across and down, a peg |
| `camp/trodden.png`, `trodden_corners.png` | Bare earth, laid out like `surface/ground.png` and `surface/ground_corners.png` with one kind of ground |
| `camp/folk_<id>.png` | Six 64x64 frames from `camp_folk.py`: two at rest, two at work, two seated. Aldith Crane, one of her crew, a carter, the washer and the cook |

## The new figures: `heroic/`

The looters, the camp people and the creatures after sword and sorcery painting:
one warm fire from the front, near black behind, a thin cold edge. While
"Art style" in the options is New, which is the default, `Art::sheet`
takes `heroic/<path>.png` before `<path>.png`. Old shows the sheets
described in the rest of this file, so keep both when a looter changes.

`python3 tools/art/heroes_build.py` writes them all but the looters (it needs
numpy; about a minute), or one with the name after it.
`sculpt.py` models a body four times finer than the sheet and reduces it,
`heroes.py` holds what is held in a hand, `folk.py` the people and
`beasts.py` the creatures. `FALLEN` in `beasts.py` names those that do
not fall on their backs. `company.py` holds the hired hands, the man at the
hiring post, Maelis (chained, asleep and awake) and the three Whisperers,
whose frames are still, speaking, kneeling and watching. Not redrawn: the Wyrm.

- Same names, frames and sizes as the old sheets, except that there is no
  `_a`: the game mirrors `_d`.
- The forward fist is at (44, 32), where everything held is drawn.
- A sheet that is not in `heroic/` falls back to the old one.

### The looters: `heroic/looter/`

There is no picture of a whole looter. The game lays one together from a body,
a head, hair and what is worn (`figure.rs` in the front end), in the colors that
were picked. `python3 tools/art/looters_build.py` writes the sheets, all of them
in half a minute or those whose names begin with the words after it.

- A sheet has eight frames of 64 pixels: six at rest, the blow, the fallen. It
  has one row, or six for the bodies in the order lean, strong and heavy man,
  then lean, strong and heavy woman.
- `<kind>_<plane>.png` is one plane of a garment. The planes from the back:
  `back`, `trunk`, `arms`, `front`, `head`. `bodies.py` draws the bodies, heads,
  hair, beards and marks, `garments.py` the clothes. Both model a figure once for
  all planes, so that a sleeve lies over a coat and under a bracer.
- On a plane, clothes lie in this order: trousers, boots, leg armour, shirt,
  coat, bracers, cloak or surcoat.
- Skin is drawn in the ramp `skin`, hair in `hair`, cloth that comes in colors in
  `dye`, eyes in one ink. The game puts other ramps of `sculpt.py` in their place.
- The outline of hair and beards has an alpha of 254: it is left out where the
  head is behind it.
- `seat.png` is the log and the legs of who sits on it, `counter.png` a mug, a
  skin and a blanket over a figure, `digging.png` spade and pick
  (`tools/art/diggers.py`), `rider.png` the near leg in the saddle
  (`tools/art/horses.py --leg`). The legs are in `dye` and the shins in `skin`.
- The icons of these clothes are cut from the same models (`items_worn.py`), in
  the ramp `wool`, which the game puts into the color of the piece.

### Country and story portraits

[Seventeen speakers](../../docs/play/country-portraits-heroic.png) use the
camp faces' 48×48 grid, plum outlines and opaque highlights in New. The
six households come from `tools/art/heroic_homes.py`, the eight villagers
from `heroic_village.py`, and Odrun, Vergevil and the chamberlain from
`heroic_speakers.py`. Run `python3 tools/art/heroic_speakers.py` to draw
all 17 into `heroic/portraits/`. Add `--preview speakers.png` to draw
only the sheet. Old still reads the 96×96 portraits from `portraits/`.

### Portraits of the looter

[The ten starting looks](../../docs/play/player-portraits-heroic.png) use
`heroic/looter/portraits.png`, an atlas eight cells across. Each 48×48 cell
holds one of 68 layers, in the order of `tools/art/portrait_layers.txt`.
`python3 tools/art/player_portraits.py` draws the six builds, ten faces, hair,
beards and marks and calls `portrait_kit.py` for the 29 pieces of clothing and
headgear. Add `--preview atlas.png` to write the atlas elsewhere.

`figure.rs` uses the looter's appearance and worn gear to assemble the portrait.
It follows the same rules as the walking figure for hair under a hat, cloth
colours and bronze. The brows take the hair colour even on a shaven head.
The picker and pack show a 48-pixel face, the appearance page shows it at 2×
and dialogue at 4×. [The selected background](../../docs/play/player-portrait-picker.png)
follows changes to the look.

## Player (Old): `player/`

The figures of the old art style, and the portraits that stand for a background
on the creation screen in both. One set per starting background in
`data/backgrounds.ron`, slug = the
background id in lower case: thief, ranger, warrior, knight, barbarian,
mage, sorcerer, gravedigger, necromancer. The blank slate uses `wanderer`.

| File | Frames |
| --- | --- |
| `player/<slug>_d.png` | 6 idle frames, 64×64 each, facing right |
| `player/<slug>_a.png` | the same 6 frames mirrored individually, facing left |
| `player/<slug>_act.png` | 2 frames, 64×64 each, strike then fallen, facing right |
| `player/<slug>_portrait.png` | 48×48 pixel portrait for the character creation screen |

The preview plays the same idle strip as the world. The figure breathes
in on frames 2 and 3. The mage's and sorcerer's flames flicker on odd
frames, as does the skull held by the masked necromancer. Each portrait
is assembled pixel by pixel from a face, hair, headgear and clothing.
Rebuild the 30 strips and ten portraits with

```sh
ONLY=players python3 tools/art/build.py --extra
ONLY=portraits python3 tools/art/build.py --extra
```

### The looter in gear

`players.py` also writes `player/<slug>_bare_d/_a/_act`: the same figure
without its shield, kit or weapon, fists empty. `tools/art/gear.py`
draws the sheets that go over it, frame for frame (6 idle frames, the
`_act` strip a strike frame and a blank one):

| Sheets | Drawn when |
| --- | --- |
| `armour_leather_*`, `armour_mail_*` | a leather or mail coat is worn |
| `helm_cap_*`, `helm_coif_*` | a leather cap or mail coif is worn |
| `held_<kind>_*` (sword, greatsword, dagger, spear, pole, axe, greataxe, mace, maul, pick, shovel, crowbar, bow, torch, lamp, blade, hungry, speaking, shortsword, longsword, falchion, estoc, pike, halberd, javelin, warhammer, flail, staff, hornbow, longbow, handbow, crossbow, heavybow, sling; `flame` only in `heroic/`, for a mage or sorcerer with empty hands) | in the main hand |
| `off_shield_*`, `off_torch_*`, `off_lamp_*` | in the off hand |
| `held_lamp_unlit_*`, `off_lamp_unlit_*` | the oil or grave lamp in either hand when its flame is out |

`Art::player_dressed` lays them in that order; `game.dress_line()` names
the sheets in use. Rebuild with `ONLY=gear python3 tools/art/build.py --extra`.
Use `python3 tools/art/heroes_build.py` for the New style. Leave a transparent
pixel round each pose. On horseback only the rider and clothing are cropped
at the hips. Run `python3 tools/art/test_held.py` to check both sets.
The same flag picks `items/oil_lamp_unlit` or `items/clay_grave_lamp_unlit`
when the flame goes out. Each has two 32×32 ground frames and a 16×16
`_inv` icon for the pack and hand bar. The lit pictures keep their old names.

## Rite animations in `magic/`

[`tools/art/magic.py`](../../tools/art/magic.py) draws each strip with six
opaque colours and transparency. Rebuild all three from the project root
with `ONLY=magic python3 tools/art/build.py --extra`.

| Strip | In flight | At contact |
| --- | --- | --- |
| `magic/black_sun.png` | Black disc edged in violet | A slit pinches shut |
| `magic/gravefire.png` | A wisp shaped like a skull | Sage-green cinders climb and fade |
| `magic/bloodthorn.png` | A hooked crimson barb | Two crooked thorns close together |

Each 2048×64 strip holds 32 frames at the actors' pixel scale. Frames
0–7 gather at the hand, 8–19 travel, 20–30 show contact and 31 is clear.
The pivot is (32, 32) in each 64×64 frame except during travel, when it
moves to (40, 32) to leave room for the tail. The [magic probe](../../docs/magic/README.md)
shows the three effects in play and lists the rites that use each one.

## Petr's barrow chambers: `chambers/`

Cut from Petr's own barrow tilesets (`burrowset1.png`,
`burrowsetZAVERYPILIRE.png` and its floorless version), whose originals
are kept untouched in `tools/art/petr_source/`; `tools/art/petr_barrows.py`
cuts them. The black backdrop is made transparent; the black outlines stay.

These are drawn at **64 px per grid cell**: cell `(c, r)` of a chamber is
the 64x64 square at `(c*64, r*64)`. Draw them at half size so one cell
covers one 32px tile, like the mound pieces. Each chamber image comes with
a `.txt` floor plan, one character per cell, top row first:

- `.` floor: the player can stand here
- `#` wall: solid stone
- space: outside the chamber (leave the tile as it is)

Place the chamber with its top-left at the plan's top-left tile; the
open ends of the plan (the `.` on the border) are the doorways.

| File | Size in cells | What it is |
| --- | --- | --- |
| `chambers/octagon.png` | 9x9 | octagonal burial chamber with an earth floor, lintel door at the bottom, passage cut to the top |
| `chambers/octagon_open.png` | 9x9 | the same walls with no floor, to lay over a district's floor tiles |
| `chambers/octagon_passage.png` | 9x9 | octagonal chamber with floored passages leaving top and bottom |
| `chambers/hall.png` | 9x5 | long rectangular hall with carved back wall and a dark front ledge |
| `chambers/hall_open.png` | 9x5 | the same hall with no floor |
| `chambers/wall_ends.png` | 12 frames, 64x64 | single wall-end squares for capping passage walls, in the source sheet's reading order (its 4x3 block, row by row) |
| `chambers/upright_stones.png` | 3 frames, 64x192 | free-standing upright stones (3 cells tall), to stand as pillars in a chamber or field |
| `chambers/facing_stones.png` | 128x64 (2 cells) | a run of facing stones for a wall top |

The sheets hold no coffin art; coffins and sarcophagi stay those in
`structures/`.

## Interface: `ui/`

`ui/dialog.png` is a nine-patch with fixed 24-pixel corners and tiled
rails. The menus, map, inventory and dialogue windows all use the same
frame from [retro.tres](../front/retro.tres). The main menu's sword
cursor is `ui/pointer.png`. Both come from `tools/art/ui_art.py`.

`ui/kit.png` comes from `tools/art/pack_gear.py` and rebuilds with
`ONLY=pack_gear python3 tools/art/build.py --extra`. The top row has
44 distinct 32×32 pictures in the order of `kit_frame` and `KINDS` in the
generator. The first 18 go from dagger to shovel. The next 26 go from
short sword to flail and give long weapons and tools a compact silhouette.
The dagger, sword and torch columns have 32×96 drawings below for tall grid
spaces. Other tall spaces use the upright item picture in `items/`.

`ui/status.png` holds the state icons, 16×16 each, in the order of
`Status::ALL` in `rust/dungeon_core/src/status.rs`. They have no frame or
outline: the game draws a dark ground and a coloured frame behind them and
shows them at twice their size. `tools/art/status.py` writes them as text;
rebuild with `ONLY=status python3 tools/art/build.py --extra`.

`ui/slots.png` preserves the old equipment slot frames in the `EquipSlot` order with every
label, in the original frame and lettering: 0 blank, 1 main hand, 2 head,
3 body, 4 bag, 5 off hand, 6 trinket, 7 legs, 8 feet, 9 belt. The pack now draws
its own wells and labels to show selection and placement feedback.
