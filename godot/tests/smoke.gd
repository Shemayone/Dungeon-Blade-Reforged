extends Node
## Smoke test: plays a short scripted session and saves screenshots.
##
## Run from the repository root, after `cargo build`:
##   godot --path godot --rendering-driver opengl3 res://tests/smoke.tscn -- <output dir> --seed=7
## (under `xvfb-run -a` on a machine without a display).
## Use --scenario=music with an empty --save=<folder> for a headless
## check of the MIDI player through creation, camp and return to menu.
## Add `--scenario=opening` to check both prologues, build a looter with
## the mouse and check both confirmations and the route back to a save.
## Add `--scenario=death` for the second script: a mage walks into the
## largest barrow and does not come out. `--scenario=quiet` sends a thief
## to the same barrow on soft feet and without a light. `--scenario=tools`
## has a gravedigger break into a sealed mound, and `--scenario=rope` lowers
## a thief into one whose stair has fallen in. `--scenario=loot` takes a
## thief through the first barrow's grave goods: a necklace off a statue,
## an urn smashed. `--scenario=traps` walks a thief into the third barrow,
## where there is a pit in the floor.
## `--scenario=shovel` digs underfoot and through a buried mound's north
## side, visits the open entrance and takes a map of the whole field.
## `--scenario=remains` digs up a Bronze Age grave, asks the dead one a
## question, carries the bones off and lays them out, and looks into a
## coffin, a niche, a sarcophagus and an urn.
## `--scenario=discoveries` searches a generated crypt wall for a loose
## stone, a plastered niche and the door to a sealed burial chamber.
## It also walks into passive range and checks the gold brackets and disturbance.
## `--scenario=leads` promises to look for Vergevil, finds him, and
## breaks the coffin that calls him back.
## `--scenario=cup` finds a cup of fresh blood, learns from Radnar how it
## is poured, brings him elven blood in a skin and stands by while he
## looks for the rest of his mother's people.
## `--scenario=wanderers` looks at the burglars out on the field: a pit
## between the mounds, a pair at a shut door, one followed down, a night.
## `--scenario=camp_life` spends a day in the camp: a cart in the yard, the
## ring, four hours on the palisade, and over the edge onto the moor and back.
## `--scenario=stand` meets footpads and one of the dead on the map of the
## country, and fights them on the ground where they stand.
## `--scenario=roused` fills the count of a cairn and sees who gets up.
## `--scenario=pieces` treads on the plate of a rolling stone, on that of a
## flint and oil trap and on the cover of a pit of spears; `--scenario=flint`
## works the lever of the oil.
## `--scenario=below` sits down in the lit room, leaves a body at the three
## skulls, talks the king of the ghouls into a letter and sees the lamplighter
## in camp; then has the king get up from his table, and puts the lamps out.
## `--scenario=riddles` plays at riddles with the Wyrm, through the slab and
## in its hall, and talks with the princess on the moor.
## `--scenario=gate` finds the king's dead rider and the sergeant, tells
## Ysveth to her face and gives her name to the chamberlain all the same,
## and then has the last fight with her in the Wyrm's hall.
## `--scenario=blade` has Hild look at a piece of the Dungeon Blade, takes
## her to the forge, and makes both things of the sword that it can be.
## `--scenario=status` reads the icons of what helps and ails the looter:
## the card under the pointer, the list on A, and their place beside the
## pack, the sheet and work in hand.
## `--scenario=display` looks at the camp's small map, and at the figures
## in windows of four sizes and at every step of the zoom.
## `--scenario=schools` fills and throws an amphora, then ignites the
## oil by aiming a spell scroll with the keyboard.
## `--scenario=rituals` checks the kit, permanent sacrifices, stopping a
## preparation and finishing Eternal Flame through Z.
## `--scenario=save` starts a thief, walks a little and quits; run
## `--scenario=continue` after it, with the same `--save=<folder>`, to take
## the same thief up again from the main menu.
## `--scenario=camp` is the whole loop: a thief wakes in camp, buys a
## pickaxe from the smith, takes the trail to the barrows, picks up a
## sword, comes home, sells it to the fence and spends an evening at the
## alehouse. Run `--scenario=continue` after it to wake there again.
## `--scenario=field` plays on the generated field: out of camp by the
## trail, across the grass to the nearest plundered barrow, down into its
## crypt with a torch, and up again to look at a sealed one.
## `--scenario=map` goes down into the maze, chalks a mark, opens the map,
## writes a note on it and walks back to the stair on one order.
## `--scenario=roster` goes down into the maze and looks up what waits
## there: mold on goods and a flame held to it, a niche with something in
## it, the bog-dead under the water, a spider over a door, ghouls, beetles.
## `--scenario=dread` looks up the guarding dead of the third depth, lifts
## a mask from a dead face, and lets the looter's nerve break.
## `--scenario=maze` sets a barbarian down by a crypt's stair to the maze,
## goes down it and walks through the district below and into the next.
## The barrow scripts start in the field; `save` and `camp` start in camp.
## `--scenario=provisions` lets days pass in the field: the pack's ration
## and water are taken at a dawn, then the looter goes hungry and thirsty,
## eats by choice, fills the skin at a pool and drinks.
## `--scenario=potions` fills a pack with draughts nobody has named, tastes,
## drinks, pours and throws them, and tries the small helps.
## `--scenario=codex` opens the encyclopedia on F2, types a search,
## follows links through a creature, a skill, an item and a page, steps
## back and closes it again.
## `--scenario=unique` (seed 6) stands in the Mother's Ear, the Weighing
## Hall and the Drowned Choir and drains the choir; `--scenario=unique_deep`
## (seed 4, a far field) lights the Smith-King's Forge in order and pays
## the Tithe Gate.
## `--scenario=story` plays the first act: the proclamation, the veiled
## buyer's three errands (a mask, three jars, the name over a marked
## door), the dead that follows, and the palisade that opens the second.
## Exits with code 0 and prints "script finished" when every step ran.

const SHIELD := preload("res://tests/shield.gd")

var out_dir := "user://smoke"
var scenario := "expedition"
var game: Node
var seen_making := false
var failed := false

func _ready() -> void:
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--scenario="):
			scenario = arg.trim_prefix("--scenario=")
		elif not arg.begins_with("--"):
			out_dir = arg
	if scenario == "combat":
		add_child(preload("res://tests/combat.tscn").instantiate())
		add_child(SHIELD.new())
		return
	if scenario == "magic":
		add_child(preload("res://tests/magic.tscn").instantiate())
		add_child(SHIELD.new())
		return
	DirAccess.make_dir_recursive_absolute(out_dir)
	# Every script but "continue" starts from nothing saved.
	if scenario != "continue":
		for arg in OS.get_cmdline_user_args():
			if arg.begins_with("--save="):
				var dir := arg.trim_prefix("--save=")
				var files := ["world.sav", "bones.sav", "session.replay"]
				for n in 12:
					files.append("field_%02d.sav" % n)
				for file in files:
					if FileAccess.file_exists(dir.path_join(file)):
						DirAccess.remove_absolute(dir.path_join(file))
	game = load("res://main.tscn").instantiate()
	add_child(game)
	add_child(SHIELD.new())
	if scenario == "opening":
		if OS.has_feature("template") and DisplayServer.get_name() != "headless":
			var settings := ConfigFile.new()
			settings.load("user://settings.cfg")
			var full: bool = settings.get_value("show", "display", 3) == 3
			var mode := DisplayServer.window_get_mode()
			print("Launch window mode ", mode, " ", game.options_line(""))
			if (mode == DisplayServer.WINDOW_MODE_FULLSCREEN) != full:
				return _fail("export ignored the fullscreen default or saved display mode")
	# Keys and text as they ship, whatever an earlier run left set.
	game.options_line("reset")
	if scenario == "music":
		await _run_music()
		return
	if scenario == "opening":
		await _run_opening()
		return
	if scenario != "continue":
		game.skip_intro()
		# Let the title draw once before sending the first key on startup.
		await RenderingServer.frame_post_draw
	if scenario == "schools":
		await preload("res://tests/schools.gd").run(self)
		await _finish()
		return
	if scenario == "rituals":
		await preload("res://tests/rituals.gd").run(self)
		await _finish()
		return
	if scenario == "new_dead":
		await preload("res://tests/new_dead.gd").run(self)
		await _finish()
		return
	if scenario == "tutorial":
		await _run_tutorial()
		return
	if scenario == "night":
		await _run_night()
		return
	if scenario == "summons":
		await _run_summons()
		return
	if scenario == "leads":
		await preload("res://tests/leads.gd").run(self)
		return
	if scenario == "cup":
		await preload("res://tests/cup.gd").run(self)
		return
	if scenario == "wanderers":
		await preload("res://tests/wanderers.gd").run(self)
		return
	if scenario == "clothes":
		await preload("res://tests/clothes.gd").run(self)
		return
	if scenario == "camp_life":
		await preload("res://tests/camp_life.gd").run(self)
		return
	if scenario == "below":
		await preload("res://tests/below.gd").run(self)
		return
	if scenario == "riddles":
		game.use_deep_field()
		await preload("res://tests/riddles.gd").run(self)
		return
	if scenario == "gate":
		await preload("res://tests/gate.gd").run(self)
		return
	if scenario == "blade":
		await preload("res://tests/blade.gd").run(self)
		return
	if scenario == "trainer":
		await _run_trainer()
		return
	if scenario == "dialogue":
		await _run_dialogue()
		return
	if scenario == "speakers":
		await _run_speakers()
		return
	if scenario == "burglar":
		await _run_burglar()
		return
	# The scripts written before there was a region keep the one maze
	# field they know. "region", "save" and "continue" play the game as
	# it is begun: the nearest field of a region of twelve.
	if scenario not in ["region", "country", "stand", "ground", "surroundings", "wildlife", "prowlers", "spots", "homes", "dog", "horses", "sky", "airs", "bushcraft", "wayside", "landmarks", "delves", "sunk", "village", "jobs", "odrun", "save", "continue", "story", "threads", "after", "hints"]:
		game.use_lone_field()
	if scenario == "shares" or scenario == "silver" or scenario == "kept":
		await _run_shares(scenario == "silver")
		return
	if scenario == "settlement":
		game.use_practice_field()
		await _run_settlement()
		return
	if scenario == "craft":
		game.use_practice_field()
		await preload("res://tests/craft.gd").run(self)
		return
	if scenario == "oddments":
		game.use_practice_field()
		await preload("res://tests/oddments.gd").run(self)
		return
	if scenario == "artifacts":
		game.use_practice_field()
		await preload("res://tests/artifacts.gd").run(self)
		return
	if scenario == "market":
		game.use_practice_field()
		await _run_market()
		return
	if scenario == "region":
		await _run_region()
		return
	if scenario == "stand":
		await preload("res://tests/roused.gd").run(self)
		return
	if scenario == "country":
		await _run_country()
		return
	if scenario == "surroundings":
		await _run_surroundings()
		return
	if scenario == "wayside":
		await _run_wayside()
		return
	if scenario == "landmarks":
		await _run_landmarks()
		return
	if scenario == "sunk":
		await _run_sunk()
		return
	if scenario == "delves":
		await _run_delves()
		return
	if scenario == "ground":
		await _run_ground()
		return
	if scenario == "homes":
		await _run_homes()
		return
	if scenario == "dog":
		await preload("res://tests/dog.gd").run(self)
		return
	if scenario == "horses":
		await preload("res://tests/horses.gd").run(self)
		return
	if scenario == "sky":
		await _run_sky()
		return
	if scenario == "airs":
		await _run_airs()
		return
	if scenario == "spots":
		await _run_spots()
		return
	if scenario == "prowlers":
		await _run_prowlers()
		return
	if scenario == "bushcraft":
		await _run_bushcraft()
		return
	if scenario == "wildlife":
		await _run_wildlife()
		return
	if scenario == "village":
		await _run_village()
		return
	if scenario == "jobs":
		await preload("res://tests/jobs.gd").run(self)
		return
	if scenario == "odrun":
		await preload("res://tests/odrun.gd").run(self)
		return
	if scenario == "remains":
		await _run_remains()
		return
	if scenario == "shovel":
		await _run_shovel()
		return
	if scenario == "pieces" or scenario == "flint":
		var pieces := preload("res://tests/pieces.gd")
		if scenario == "pieces":
			await pieces.run(self)
		else:
			await pieces.lever(self)
		return
	if scenario == "roused":
		await preload("res://tests/roused.gd").cairn(self)
		return
	if scenario == "discoveries":
		await _run_discoveries()
		return
	if scenario not in ["save", "continue", "region", "country", "stand", "ground", "surroundings", "wildlife", "prowlers", "spots", "homes", "dog", "horses", "sky", "airs", "bushcraft", "wayside", "landmarks", "delves", "sunk", "village", "jobs", "odrun", "camp", "display", "field", "lies", "maze", "map", "roster", "dread", "haunt", "voices", "gang", "restock", "bands", "hired", "deep", "lord", "chambers", "hand", "puzzles", "rumours", "unique", "unique_deep", "story", "threads", "depths", "ways", "steal", "end", "endings", "after", "hints"]:
		game.start_in_the_field()
	if scenario == "camp":
		game.use_practice_field()
		await _run_camp()
		return
	if scenario == "field":
		await _run_field()
		return
	if scenario == "lies":
		await _run_lies()
		return
	if scenario == "maze":
		await _run_maze()
		return
	if scenario == "map":
		await _run_map()
		return
	if scenario == "roster":
		await _run_roster()
		return
	if scenario == "dread":
		await _run_dread()
		return
	if scenario == "voices":
		await _run_voices()
		return
	if scenario == "haunt":
		await _run_haunt()
		return
	if scenario == "gang":
		await _run_gang()
		return
	if scenario == "restock":
		await _run_restock()
		return
	if scenario == "bands":
		await _run_bands()
		return
	if scenario == "deep":
		await _run_deep()
		return
	if scenario == "chambers":
		await _run_chambers()
		return
	if scenario == "unique":
		await _run_unique()
		return
	if scenario == "unique_deep":
		game.use_far_field()
		await _run_unique_deep()
		return
	if scenario == "lord":
		await _run_lord()
		return
	if scenario == "puzzles":
		await _run_puzzles()
		return
	if scenario == "hand":
		game.use_far_field()
		await _run_hand()
		return
	if scenario == "depths":
		game.use_deep_field()
		await _run_depths()
		return
	if scenario == "ways":
		game.use_deep_field()
		await _run_ways()
		return
	if scenario == "steal":
		game.use_deep_field()
		await _run_steal()
		return
	if scenario == "end":
		game.use_deep_field()
		await _run_end()
		return
	if scenario == "endings":
		game.use_deep_field()
		await _run_endings()
		return
	if scenario == "after":
		await _run_after()
		return
	if scenario == "hired":
		await _run_hired()
		return
	if scenario == "save":
		await _run_save()
		await _finish()
		return
	if scenario == "continue":
		await _run_continue()
		return
	if scenario == "options":
		await _run_options()
		return
	if scenario == "hints":
		await _run_hints()
		return
	# The main menu: with nothing saved, Enter begins a new looter.
	await _key(KEY_ENTER)
	if scenario == "death":
		await _run_death()
	elif scenario == "quiet":
		await _run_quiet()
	elif scenario == "tools":
		await _run_tools()
	elif scenario == "rope":
		await _run_rope()
	elif scenario == "pack":
		await _run_pack()
	elif scenario == "context":
		await _run_context()
	elif scenario == "status":
		await preload("res://tests/status.gd").run(self)
	elif scenario == "potions":
		await preload("res://tests/potions.gd").run(self)
	elif scenario == "loot":
		await _run_loot()
	elif scenario == "traps":
		await _run_traps()
	elif scenario == "rites":
		await _run_rites()
	elif scenario == "brew":
		await _run_brew()
	elif scenario == "provisions":
		await _run_provisions()
	elif scenario == "road":
		await _run_road()
	elif scenario == "dead":
		await _run_dead()
	elif scenario == "gear":
		await _run_gear()
	elif scenario == "later":
		await _run_later()
	elif scenario == "hud":
		await _run_hud()
	elif scenario == "display":
		await preload("res://tests/display.gd").run(self)
	elif scenario == "story":
		await _run_story()
	elif scenario == "threads":
		await _run_threads()
	elif scenario == "lore":
		await _run_lore()
	elif scenario == "snares":
		await _run_snares()
	elif scenario == "heir":
		await _run_heir()
	elif scenario == "codex":
		await _run_codex()
	elif scenario == "rumours":
		await _run_rumours()
	else:
		await _run()
	await _finish()

func _finish() -> void:
	if failed:
		get_tree().quit(1)
		return
	# Release the game before shutting down the audio thread. The mixer
	# needs time to let go of both music and short item sounds.
	game.queue_free()
	await get_tree().process_frame
	await get_tree().process_frame
	await get_tree().create_timer(0.3).timeout
	# tools/smoke_all.sh looks for this: Quit on the title exits 0 too.
	print("script finished")
	get_tree().quit(0)

func _key(code: Key, shift := false) -> void:
	for pressed in [true, false]:
		var ev := InputEventKey.new()
		ev.keycode = code
		ev.physical_keycode = code
		ev.shift_pressed = shift
		ev.pressed = pressed
		SHIELD.send(ev)
	await get_tree().process_frame
	await get_tree().process_frame
	# Both the menu and the creation screen defer the start until the
	# input callback has returned. Let the deferred call run before polling.
	if code == KEY_ENTER and not game.state_line().contains("playing true"):
		await get_tree().process_frame
		await get_tree().process_frame
	# A new looter's field is made on another thread: wait on the trail
	# with them, and take a picture of the wait the first time.
	if game.is_making():
		if not seen_making:
			seen_making = true
			await _snap("000_on_the_trail")
		while game.is_making():
			await get_tree().process_frame
		await get_tree().process_frame

func _keys(code: Key, times: int) -> void:
	for i in times:
		await _key(code)

func _shot(name: String) -> void:
	# Let the camera settle before grabbing the frame.
	for i in 40:
		await get_tree().process_frame
	await RenderingServer.frame_post_draw
	var path := out_dir.path_join(name + ".png")
	get_viewport().get_texture().get_image().save_png(path)
	print("saved ", path)

func _snap(name: String) -> void:
	# A frame as it is now, for things caught in the middle.
	await RenderingServer.frame_post_draw
	var path := out_dir.path_join(name + ".png")
	get_viewport().get_texture().get_image().save_png(path)
	print("saved ", path)

func _run() -> void:
	# Character creation: the thief first, then down the list to the barbarian.
	await _shot("01_creation_thief")
	await _keys(KEY_DOWN, 4)
	await _shot("02_creation_barbarian")
	await _key(KEY_ENTER)
	await _shot("03_start")
	if not game.state_line().contains(" at 0,") or not game.is_alive():
		return _fail("the barbarian stands on the field")
	# Stand still: only the rats move.
	var before: String = game.state_line()
	await _keys(KEY_KP_5, 12)
	if game.state_line() == before:
		return _fail("twelve turns pass")
	await _shot("04_after_waiting")
	# Round the first mound and go down its stairs.
	await _keys(KEY_DOWN, 9)
	await _keys(KEY_RIGHT, 5)
	await _keys(KEY_UP, 2)
	if not game.state_line().contains(" at 1,"):
		return _fail("the barbarian goes down into the first barrow")
	if game.has_light():
		return _fail("the barbarian goes down without a light")
	await _shot("05_barrow_in_the_dark")
	# Light a torch from the pack and look around.
	await _key(KEY_L)
	if not game.has_light():
		return _fail("a torch from the pack is lit")
	await _shot("06_barrow_by_torchlight")
	# Force the stuck door of the side room. The crash carries: the
	# bone-walker behind it is heard, comes to look, and finds the looter.
	var door: PackedStringArray = game.door_line().split(" ")
	if door[0] == "none":
		return _fail("the barrow has a door")
	var at := Vector2i(int(door[0]), int(door[1]))
	await _walk_to(at, 30)
	for i in 12:
		if not game.door_line().contains("Closed"):
			break
		await _step_toward(at)
	if game.door_line().contains("Closed"):
		return _fail("the stuck door is forced: " + game.door_line())
	await _shot("07_forced_door_is_heard")
	for i in 20:
		if game.in_view("bone-walker") > 0:
			break
		await _key(KEY_KP_5)
	if game.in_view("bone-walker") == 0:
		return _fail("what was behind the door comes to look")
	await _shot("08_the_dead_at_the_door")
	# Strike at whatever is nearest until nothing is left standing.
	for i in 40:
		if game.in_view("bone-walker") == 0 or not game.is_alive():
			break
		await _key(KEY_F)
		if i == 2:
			await _shot("08b_fight_at_the_door")
	if not game.is_alive() or game.in_view("bone-walker") > 0:
		return _fail("the barbarian wins the fight at the door")
	await _shot("09_after_the_fight")
	await _key(KEY_T)
	await _key(KEY_C)
	if game.screen_line() != "sheet":
		return _fail("C opens the character sheet")
	await _shot("10_character_sheet")
	await _key(KEY_C)
	# Put the torch out: what was seen stays on the map, dimmed.
	await _key(KEY_L)
	if game.has_light():
		return _fail("the torch is put out")
	await _shot("11_torch_out_remembered")
	await _key(KEY_L)
	await _key(KEY_I)
	if game.screen_line() != "pack":
		return _fail("I opens the pack")
	await _shot("12_inventory")
	await _key(KEY_I)
	# Stand and listen, then search the room.
	before = game.state_line()
	await _key(KEY_Q)
	await _key(KEY_E)
	if game.state_line() == before:
		return _fail("listening and searching take time")
	await _shot("13_listen_and_search")

# One step toward a cell next to the looter, by the arrow keys and the
# diagonals of the number pad.
func _step_toward(cell: Vector2i) -> void:
	var here := _here()
	var d := Vector2i(signi(cell.x - here.x), signi(cell.y - here.y))
	var keys := {
		Vector2i(-1, -1): KEY_KP_7, Vector2i(0, -1): KEY_UP, Vector2i(1, -1): KEY_KP_9,
		Vector2i(-1, 0): KEY_LEFT, Vector2i(1, 0): KEY_RIGHT,
		Vector2i(-1, 1): KEY_KP_1, Vector2i(0, 1): KEY_DOWN, Vector2i(1, 1): KEY_KP_3,
	}
	if keys.has(d):
		await _key(keys[d])

# Where the looter stands on their level, from the state line.
func _here() -> Vector2i:
	var at: String = game.state_line().split(" at ")[1].split(" ")[0]
	var parts := at.split(",")
	return Vector2i(int(parts[1]), int(parts[2]))

func _run_death() -> void:
	# A mage, alone, into the barrow where three bone-walkers stand watch.
	await _keys(KEY_DOWN, 5)
	await _key(KEY_ENTER)
	await _keys(KEY_RIGHT, 30)
	await _keys(KEY_DOWN, 43)
	# East to the barrow's mouth, round whatever rats are in the way.
	await _walk_to(game.mound_near("any") + Vector2i(0, 1), 30)
	await _key(KEY_UP)
	if not game.state_line().contains(" at 1,"):
		return _fail("the mage goes down into the largest barrow")
	await _key(KEY_L)
	await _keys(KEY_UP, 3)
	await _shot("20_three_bone_walkers")
	# The dead here keep their places until they are come at: go at them,
	# and strike at whatever is nearest when there is no stepping forward.
	for i in 80:
		await _key(KEY_F)
		await _key(KEY_UP)
		if i == 5:
			await _shot("21_outnumbered")
	await _keys(KEY_KP_5, 12)
	# The dead do not wait: a turn that no longer passes is the end.
	var last: String = game.state_line()
	await _key(KEY_KP_5)
	if game.state_line() != last:
		return _fail("three bone-walkers are the end of a mage")
	await _shot("22_death")
	await _key(KEY_ENTER)
	await _shot("23_begin_again")


func _run_quiet() -> void:
	# A thief goes to the same barrow without a light and on soft feet.
	await _key(KEY_ENTER)
	await _keys(KEY_RIGHT, 30)
	await _keys(KEY_DOWN, 43)
	await _walk_to(game.mound_near("any") + Vector2i(0, 1), 30)
	await _key(KEY_S)
	await _key(KEY_UP)
	if not game.state_line().contains(" at 1,"):
		return _fail("the thief goes down into the largest barrow")
	if game.has_light() or game.in_view("") > 0:
		return _fail("the thief stands unseen in the dark")
	await _shot("30_sneaking_in_the_dark")
	for i in 3:
		await _key(KEY_Q)
	if game.in_view("") > 0 or not game.is_alive():
		return _fail("listening in the dark shows nothing and harms no one")
	await _shot("31_listening")
	# A light shows the room, and shows the looter to what walks in it.
	await _key(KEY_L)
	if not game.has_light() or game.in_view("bone-walker") == 0:
		return _fail("the torch shows the bone-walkers")
	await _shot("32_light")
	await _key(KEY_KP_5)
	if not game.is_alive():
		return _fail("the thief lives a turn longer")
	await _shot("33_seen")

func _run_tools() -> void:
	# A gravedigger, pickaxe in hand, to the sealed mound east of the start.
	await _keys(KEY_DOWN, 7)
	await _key(KEY_ENTER)
	await _keys(KEY_DOWN, 9)
	await _keys(KEY_RIGHT, 20)
	# Beside the mound its turf rises to a crown, lit from the north-west.
	await _keys(KEY_LEFT, 5)
	await _keys(KEY_UP, 6)
	await _shot("39_mound_as_hill")
	await _keys(KEY_DOWN, 6)
	await _keys(KEY_RIGHT, 5)
	await _key(KEY_UP)
	await _shot("40_sealed_mound")
	# Walking into the capstone sets to it. The work runs by itself.
	await _key(KEY_UP)
	for i in 4:
		await get_tree().process_frame
	if not game.body_line().contains("task true"):
		return _fail("walking into the capstone sets the gravedigger to work")
	await _snap("41_breaking_the_capstone")
	await _shot("42_capstone_broken")
	if game.body_line().contains("task true"):
		return _fail("the work on the capstone is done")
	await _key(KEY_UP)
	await _key(KEY_L)
	if not game.state_line().contains(" at 1,") or not game.has_light():
		return _fail("the gravedigger goes down with a torch")
	await _shot("43_inside_the_sealed_mound")
	# Worn out by it: sit and rest, taking care over what comes next.
	var tired: String = game.body_line()
	await _key(KEY_V)
	await _key(KEY_R)
	for i in 600:
		if not game.body_line().contains("task true"):
			break
		await get_tree().process_frame
	var body: PackedStringArray = game.body_line().split(" ")
	if tired == game.body_line() or body[1] != body[3]:
		return _fail("resting brings the stamina back: " + game.body_line())
	await _shot("44_rested")

func _run_rope() -> void:
	# A thief, who carries a rope, to the mound whose stair has fallen in.
	await _key(KEY_ENTER)
	await _keys(KEY_DOWN, 11)
	await _keys(KEY_RIGHT, 58)
	await _shot("50_collapsed_mound")
	await _key(KEY_UP)
	if not game.log_markup().contains("rope"):
		return _fail("the thief ties the rope at the shaft")
	await _shot("51_rope_tied")
	await _key(KEY_UP)
	await _key(KEY_L)
	if not game.state_line().contains(" at 1,") or not game.has_light():
		return _fail("the thief goes down the rope with a torch")
	await _shot("52_down_the_shaft")

# Pack navigation, mouse shortcuts, buttons and a pile wider than the panel.
func _run_pack() -> void:
	await _key(KEY_ENTER)
	_alone()
	game.hud_line("fill")
	await _key(KEY_I)
	await _click(67, 416)
	if not game.qa_pack(false).ends_with("/ dagger"):
		return _fail("click selects the main hand: " + game.qa_pack(false))
	await _key(KEY_TAB)
	if not game.qa_pack(false).ends_with("/ wool hood"):
		return _fail("Tab takes focus from a stationary pointer: " + game.qa_pack(false))
	await _key(KEY_TAB, true)
	await _shot("65_worn_and_carried")
	var hand := Vector2(67, 416)
	var free := Vector2(493, 255)
	await _pack_drag(hand, free, true)
	if not game.hud_line("").contains("main dagger") or game.screen_line() != "pack":
		return _fail("Escape cancels placement and keeps the pack open")
	await _pack_drag(hand, free)
	if not game.hud_line("").contains("main none") or not game.qa_pack(false).ends_with("/ dagger"):
		return _fail("dragging from the hand places the dagger in the selected cells")
	await _pack_drag(free, hand)
	if not game.hud_line("").contains("main dagger"):
		return _fail("dragging back readies the dagger")
	await _double_click(67, 416)
	if not game.hud_line("").contains("main none"):
		return _fail("a double click stows the dagger")
	await _key(KEY_ENTER)
	if not game.hud_line("").contains("main dagger"):
		return _fail("Enter readies it from the bag")
	var before: String = game.state_line()
	await _key(KEY_F3)
	if before != game.state_line():
		return _fail("tidying spends no turn")
	await _click(294, 579)
	if not game.hud_line("").contains("main none"):
		return _fail("Drop sets the selected dagger down")
	await _click(152, 579)
	if not game.hud_line("").contains("main dagger"):
		return _fail("Equip brings it back")
	var pile: String = game.qa_pack(true)
	await _key(KEY_TAB, true)
	if not game.qa_pack(false).ends_with("/ shovel"):
		return _fail("backwards from the dagger reaches the last ground item")
	var forecast: String = game.qa_pack_load()
	if not forecast.begins_with("In bag ") or not forecast.contains("stone bridge"):
		return _fail("a ground pickup previews load and bridge footing: " + forecast)
	await _shot("66_ground_page")
	var count := int(pile.get_slice(" ", 0))
	var last := (count - 1) % 11
	await _double_click(137 + last * 42, 531)
	if not game.qa_pack(false).begins_with(str(count - 1) + " ground / shovel"):
		return _fail("the last thing on page two goes into the bag: " + game.qa_pack(false))
	if game.qa_pack_load() != forecast.replace("In bag ", "Now "):
		return _fail("packing the shovel matches its preview: " + game.qa_pack_load())
	await _click(577, 579)
	if game.screen_line() == "pack":
		return _fail("the Close button puts the pack away")

func _run_loot() -> void:
	# A thief into the first barrow, by torchlight.
	await _key(KEY_ENTER)
	await _keys(KEY_DOWN, 9)
	await _keys(KEY_RIGHT, 5)
	await _keys(KEY_UP, 2)
	await _key(KEY_L)
	await _shot("60_grave_furniture")
	# The statue in the corner wears a necklace: look it over.
	await _key(KEY_LEFT)
	await _key(KEY_X)
	await _shot("61_statue_wears_a_necklace")
	await _key(KEY_I)
	# The urn in the other corner: the Use key lists what can be done.
	await _keys(KEY_RIGHT, 2)
	await _key(KEY_X)
	await _shot("62_urn_choices")
	# Opened, it shows what it holds beside the bag.
	await _key(KEY_2)
	if game.qa_shown() != "urn":
		return _fail("an opened urn shows what it holds")
	# With the pack put away it still stands open. It is looked into
	# again, not shut and opened a second time.
	await _key(KEY_I)
	if game.qa_shown() != "":
		return _fail("the pack is put away")
	await _key(KEY_X)
	if not game.log_markup().contains("2: Look in the urn"):
		return _fail("an urn that stands open can be looked into")
	await _key(KEY_2)
	if game.qa_shown() != "urn":
		return _fail("looking into an open urn shows what it holds")
	await _shot("63_urn_looked_into")
	# Move the silver both ways without dragging or closing the urn.
	var purse := _silver("purse")
	await _double_click(645, 213)
	if _silver("purse") <= purse:
		return _fail("a double click transfers the silver into the bag")
	await _key(KEY_ENTER)
	if _silver("purse") != purse or game.qa_shown() != "urn":
		return _fail("Enter transfers it back into the open urn")
	# The one being looked into is not offered for a second look.
	await _key(KEY_X)
	if not game.log_markup().contains("4: Smash the urn"):
		return _fail("the urn can be smashed")
	await _key(KEY_4)
	if game.qa_shown() != "":
		return _fail("a smashed urn is not looked into")
	await _shot("63_urn_smashed")
	await _key(KEY_I)
	await _shot("64_pack_and_load")

func _run_traps() -> void:
	# A thief to the third barrow, whose builders dug a pit inside the door.
	await _key(KEY_ENTER)
	await _keys(KEY_DOWN, 47)
	await _keys(KEY_RIGHT, 7)
	await _key(KEY_UP)
	await _key(KEY_L)
	await _key(KEY_UP)
	# Up to the edge of the pit, then search until the seam in the floor
	# shows.
	var body: PackedStringArray = game.body_line().split(" ")
	var pit := Vector2i(int(body[11]), int(body[12]))
	# The pit lies two steps inside the door: one more step brings it
	# within reach of a search.
	if _here() != pit + Vector2i(0, 2):
		return _fail("the thief stands two steps short of the pit")
	await _key(KEY_UP)
	for i in 3:
		await get_tree().process_frame
	if _here() != pit + Vector2i(0, 1):
		return _fail("the thief steps up to the edge of the pit")
	for i in 12:
		if not game.body_line().contains("traps_found 0"):
			break
		await _key(KEY_E)
	if game.body_line().contains("traps_found 0"):
		return _fail("searching shows the pit: " + game.body_line())
	await _shot("70_pit_found")
	# Walking onto it is refused; the Use key makes it safe.
	await _key(KEY_UP)
	for i in 3:
		await get_tree().process_frame
	if _here() != pit + Vector2i(0, 1):
		return _fail("walking onto a known pit is refused")
	for i in 4:
		await _key(KEY_X)
		if not game.log_markup().contains("You have not made it worse"):
			break
	if not game.log_markup().contains("wedge the lid of the pit"):
		return _fail("the thief wedges the lid of the pit")
	await _shot("71_pit_wedged")
	# Across it on soft feet: the wedged lid bears the weight.
	await _key(KEY_S)
	await _key(KEY_UP)
	for i in 3:
		await get_tree().process_frame
	if _here() != pit or game.body_line().contains("pit true"):
		return _fail("the thief stands on the wedged lid: " + game.body_line())
	await _shot("72_on_the_wedged_pit")
	await _key(KEY_I)
	if game.screen_line() != "pack":
		return _fail("I opens the pack")
	await _shot("73_belt_and_pack")

func _viewport_point(point: Vector2) -> Vector2:
	# All interface coordinates use the letterboxed 1280 by 720 page.
	var size := get_viewport().get_visible_rect().size
	var scale := minf(size.x / 1280, size.y / 720)
	return (size - Vector2(1280, 720) * scale) / 2 + point * scale

func _pack_drag(start: Vector2, finish: Vector2, cancel := false) -> void:
	for pressed in [true, false]:
		var at := _viewport_point(start if pressed else finish)
		if not pressed:
			var move := InputEventMouseMotion.new()
			move.position = at
			move.global_position = at
			move.button_mask = MOUSE_BUTTON_MASK_LEFT
			SHIELD.send(move)
			await get_tree().process_frame
			if cancel:
				await _shot("65a_placement")
				await _key(KEY_ESCAPE)
		var event := InputEventMouseButton.new()
		event.position = at
		event.global_position = at
		event.button_index = MOUSE_BUTTON_LEFT
		event.pressed = pressed
		SHIELD.send(event)
		await get_tree().process_frame
	await get_tree().process_frame

func _click(x: float, y: float, button := MOUSE_BUTTON_LEFT) -> void:
	var at := _viewport_point(Vector2(x, y))
	for pressed in [true, false]:
		var event := InputEventMouseButton.new()
		event.position = at
		event.global_position = at
		event.button_index = button
		event.pressed = pressed
		SHIELD.send(event)
		await get_tree().process_frame
	await get_tree().process_frame

func _double_click(x: float, y: float) -> void:
	await _click(x, y)
	var event := InputEventMouseButton.new()
	event.position = _viewport_point(Vector2(x, y))
	event.global_position = event.position
	event.button_index = MOUSE_BUTTON_LEFT
	event.double_click = true
	event.pressed = true
	SHIELD.send(event)
	await get_tree().process_frame
	event = event.duplicate()
	event.double_click = false
	event.pressed = false
	SHIELD.send(event)
	await get_tree().process_frame
	await get_tree().process_frame

# Clicks the line of the right-click window that starts with a label.
func _choose(label: String) -> void:
	var at: Vector2 = game.context_point(label)
	if at.x < 0:
		return _fail("no line " + label + " in: " + game.context_line())
	await _click(at.x, at.y)

# Goes round the pack with Tab to a thing and opens its menu.
func _menu_of(thing: String) -> void:
	for n in 60:
		if game.qa_pack(false).ends_with("/ " + thing):
			break
		await _key(KEY_TAB)
	await _key(KEY_SPACE)
	print(thing, ": ", game.context_line())

# The right-click window: eating and drinking from the pack, off the
# ground and at a pool, and what hangs at the belt.
func _run_context() -> void:
	await _key(KEY_ENTER)
	_alone()
	game.dread_line(0)
	for dawn in 3:
		game.provisions_line("dawn")
	if not game.provisions_line("").contains("hunger 1"):
		return _fail("the looter should be hungry: " + game.provisions_line(""))
	game.hand_item("rations", 1)
	game.hand_item("wooden mug", 2)
	game.dread_line(0)
	await _key(KEY_I)
	await _menu_of("rations")
	if not game.context_line().contains(": Eat a ration |"):
		return _fail("a ration offers to be eaten first: " + game.context_line())
	await _shot("480_a_ration_in_the_pack")
	await _choose("Eat a ration")
	if not game.provisions_line("").contains("hunger 0"):
		return _fail("the ration ends the hunger: " + game.provisions_line(""))
	if game.context_line() != "" or game.screen_line() != "pack":
		return _fail("the menu goes and the pack stays")
	# The keyboard's way, and what is barred says why.
	await _menu_of("wooden mug")
	if not game.context_line().contains(": Drink beer"):
		return _fail("a mug offers its beer: " + game.context_line())
	await _shot("481_a_mug_of_beer")
	await _key(KEY_ENTER)
	await _key(KEY_SPACE)
	if not game.context_line().contains("(x) Drink beer"):
		return _fail("an emptied mug has nothing in it: " + game.context_line())
	await _choose("Drink beer")
	if game.context_line() == "":
		return _fail("a barred line does nothing")
	await _shot("482_an_empty_mug")
	await _key(KEY_ESCAPE)
	if game.context_line() != "" or game.screen_line() != "pack":
		return _fail("Escape puts only the menu away")
	# With the mouse, on what is worn.
	await _click(67, 416, MOUSE_BUTTON_RIGHT)
	if not game.context_line().contains("Put it in the bag"):
		return _fail("a right click opens the dagger's menu: " + game.context_line())
	await _shot("483_a_dagger_in_hand")
	await _choose("Put it in the bag")
	if not game.hud_line("").contains("main none"):
		return _fail("the menu stows the dagger")
	# The full mug goes on the ground and is drunk where it stands.
	for n in 60:
		await _key(KEY_TAB)
		if not game.qa_pack(false).ends_with("/ wooden mug"):
			continue
		await _key(KEY_SPACE)
		if game.context_line().contains(": Drink beer"):
			break
		await _key(KEY_ESCAPE)
	await _choose("Drop it")
	await _key(KEY_I)
	for frame in 60:
		await get_tree().process_frame
	await _click(640, 360, MOUSE_BUTTON_RIGHT)
	print("own tile: ", game.context_line())
	if not game.context_line().contains("Drink beer from the wooden mug") or not game.context_line().contains("Take "):
		return _fail("the mug at the looter's feet can be drunk: " + game.context_line())
	await _shot("484_a_mug_on_the_ground")
	await _choose("Drink beer")
	await _click(640, 360, MOUSE_BUTTON_RIGHT)
	if not game.context_line().contains("(x) Drink beer"):
		return _fail("the mug on the ground is empty now: " + game.context_line())
	# A click elsewhere puts the window away and does nothing more.
	var before: String = game.state_line()
	await _click(300, 650)
	if game.context_line() != "" or game.state_line() != before:
		return _fail("a click outside only closes the menu")
	# A pool beside the looter fills the skin.
	game.provisions_line("water")
	var found := false
	for step in [Vector2(1, 0), Vector2(0, 1), Vector2(-1, 0), Vector2(0, -1), Vector2(1, 1), Vector2(-1, 1), Vector2(-1, -1), Vector2(1, -1)]:
		await _click(640 + step.x * 64, 360 + step.y * 64, MOUSE_BUTTON_RIGHT)
		if game.context_line().contains("Fill the waterskin"):
			found = true
			break
		if game.context_line() != "":
			await _key(KEY_ESCAPE)
	if not found:
		return _fail("a pool offers to fill the waterskin")
	await _shot("485_a_pool")
	await _choose("Fill the waterskin")
	if not game.provisions_line("").contains("water 4"):
		return _fail("the skin is full again: " + game.provisions_line(""))
	# The belt, in the corner of the screen.
	game.hud_line("fill")
	await _click(1244, 436, MOUSE_BUTTON_RIGHT)
	print("belt: ", game.context_line())
	if not game.context_line().contains("raught"):
		return _fail("the belt's second cell answers a right click: " + game.context_line())
	await _shot("486_the_belt")
	await _key(KEY_ESCAPE)
	# The list of conditions over the pack takes the clicks, not the pack.
	await _key(KEY_I)
	game.status_line("mood -1")
	await _shot("487_an_icon_over_the_pack")
	var icon: Vector2 = game.status_icon("low_mood")
	await _click(int(icon.x), int(icon.y))
	if not game.status_line("").contains("list true"):
		return _fail("an icon opens the list over the pack: " + game.status_line(""))
	await _click(67, 416, MOUSE_BUTTON_RIGHT)
	if game.context_line() != "" or not game.status_line("").contains("list false"):
		return _fail("a click beside the list only closes it: " + game.context_line())
	if game.screen_line() != "pack":
		return _fail("the pack stays under the list")

func _midi_playback(song: String) -> AudioStreamPlayback:
	var players := game.get_children().filter(func(node):
		return node is AudioStreamPlayer and node.bus == &"Music")
	if players.size() != 1:
		return null
	var player: AudioStreamPlayer = players[0]
	if not player.playing or player.max_polyphony != 1 or not player.stream is AudioStreamGenerator:
		return null
	if player.stream.resource_name != song:
		return null
	return player.get_stream_playback()

# The movie owns the soundtrack until Esc. Include nodes created by the
# extension, which have no scene owner.
func _skip_prologue(
		shot := "", path := "res://front/dunmere.ogv", frame := Rect2(160, 0, 960, 720)
) -> AudioStreamPlayback:
	await get_tree().create_timer(1.0 if shot != "" else 0.25).timeout
	var movies := game.find_children("*", "VideoStreamPlayer", true, false)
	if movies.size() != 1:
		_fail("expected one prologue movie, found %d" % movies.size())
		return null
	var movie: VideoStreamPlayer = movies[0]
	if not movie.is_visible_in_tree() or not movie.is_playing() or movie.stream_position <= 0.0:
		_fail("prologue video did not start")
		return null
	if movie.stream.resource_path != path or movie.get_rect() != frame:
		_fail("expected %s at %s, got %s at %s" % [path, frame, movie.stream.resource_path, movie.get_rect()])
		return null
	if _midi_playback("mus_title.mid") != null:
		_fail("title music overlaps the prologue")
		return null
	if shot != "":
		await _snap(shot)
	await _key(KEY_ESCAPE)
	if is_instance_valid(movie):
		_fail("Esc did not release the prologue player")
		return null
	var title := _midi_playback("mus_title.mid")
	if title == null:
		_fail("expected one title MIDI player after the prologue")
	return title

func _run_music() -> void:
	game.use_practice_field()
	await _key(KEY_SPACE) # Skip just the lich, leaving the movie in charge of the music.
	var title := await _skip_prologue()
	if title == null:
		return
	await _key(KEY_ENTER)
	if _midi_playback("mus_title.mid") != title:
		return _fail("character creation restarted the title theme")
	await _key(KEY_ENTER)
	if _midi_playback("mus_riders.mid") == null or title.is_playing():
		return _fail("camp did not replace the title theme")
	var camp := _midi_playback("mus_riders.mid")
	await _key(KEY_ESCAPE)
	# Check immediately, while the former two-second crossfade would still run.
	if _midi_playback("mus_title.mid") == null or camp.is_playing():
		return _fail("camp and menu music overlap")
	# Release the playback references before the audio thread shuts down.
	title = null
	camp = null
	print("MIDI check passed through creation, camp and return to menu")
	await _finish()

func _run_opening() -> void:
	game.use_practice_field()
	await _snap("godot")
	var boot := get_viewport().get_texture().get_image()
	if boot.get_pixel(640, 210).b < 0.6:
		return _fail("missing blue Godot face")
	await get_tree().create_timer(2.6).timeout
	await _snap("lich")
	var lich := get_viewport().get_texture().get_image()
	if lich.get_pixel(640, 150).r < 0.5 or lich.get_pixel(640, 540).b < 0.2:
		return _fail("missing lich crown or blade")
	if _midi_playback("mus_title.mid") != null or not game.find_children("*", "VideoStreamPlayer", true, false).is_empty():
		return _fail("the film or title music started before the lich vanished")
	await get_tree().create_timer(2.5).timeout
	var title := await _skip_prologue("intro")
	if title == null:
		return
	await _snap("title")
	await _click(260, 504) # Prologue
	var movies := game.find_children("*", "VideoStreamPlayer", true, false)
	if _midi_playback("mus_title.mid") != title or not movies.is_empty():
		return _fail("opening the prologue list interrupted the title or started a film")
	await _snap("prologues")
	await _click(230, 442) # Hollowmoor
	if title.is_playing():
		return _fail("Hollowmoor did not stop the title theme")
	title = await _skip_prologue("hollowmoor", "res://front/hollowmoor.ogv", Rect2(0, 0, 1280, 720))
	if title == null:
		return
	await _click(260, 504)
	await _key(KEY_DOWN) # The King's Audience
	await _key(KEY_ENTER)
	if title.is_playing():
		return _fail("replaying the audience did not stop the title theme")
	title = await _skip_prologue()
	if title == null:
		return
	await _click(260, 504)
	await _key(KEY_ESCAPE) # Cancel the list and choose New looter from the title.
	if _midi_playback("mus_title.mid") != title:
		return _fail("cancelling the prologue list interrupted the title theme")
	title = null
	await _click(260, 408) # New looter
	await _click(180, 277) # Barbarian
	await _snap("creation")
	await _click(286, 339) # Necromancer
	await _snap("necromancer")
	await _click(81, 429) # Blank slate
	await _click(613, 139) # Buy a point of Strength
	await _click(1195, 135) # Reroll
	await _click(1080, 663)
	if game.state_line().contains("playing true"):
		return _fail("began without warning about unspent points")
	await _snap("unspent")
	await _click(1080, 663)
	var original: String = game.state_line()
	if not original.contains("playing true"):
		return _fail("confirming the looter did not begin play")
	await _key(KEY_ESCAPE)
	await _key(KEY_DOWN)
	await _key(KEY_ENTER)
	await _key(KEY_ENTER)
	if game.state_line().contains("playing true"):
		return _fail("replaced a living looter without confirmation")
	await _snap("replacement")
	await _click(114, 664) # Back
	await _key(KEY_ENTER)
	if game.state_line() != original:
		return _fail("cancelling creation changed the original looter")
	await _finish()

func _run_save() -> void:
	await _shot("s1_menu_empty")
	await _key(KEY_ENTER)
	# The thief is first on the list.
	await _key(KEY_ENTER)
	await _decline_guide()
	var start: String = game.state_line()
	await _keys(KEY_RIGHT, 6)
	await _keys(KEY_DOWN, 3)
	if game.state_line() == start or not game.state_line().contains("playing true"):
		_fail("the thief walks before the save")
		return
	await _shot("s2_walked")
	var f := FileAccess.open(out_dir.path_join("save_state.txt"), FileAccess.WRITE)
	f.store_string(game.state_line())
	f.close()
	print("state ", game.state_line())

func _run_continue() -> void:
	await _click(640, 360) # Skip the lich with a living looter.
	if await _skip_prologue() == null:
		return
	await _shot("c1_menu_continue")
	await _key(KEY_ENTER)
	if game.screen_line() == "dialogue":
		return _fail("Continue must go straight back to the saved looter")
	await _shot("c2_continued")
	var want := FileAccess.get_file_as_string(out_dir.path_join("save_state.txt"))
	var got: String = game.state_line()
	print("state ", got)
	if want == "" or got != want:
		push_error("continued as '%s', wanted '%s'" % [got, want])
		get_tree().quit(1)
		return
	# Out to the menu and back: Escape saves, Continue loads.
	await _keys(KEY_RIGHT, 2)
	var moved: String = game.state_line()
	await _key(KEY_ESCAPE)
	await _shot("c3_menu_again")
	await _key(KEY_ENTER)
	if game.screen_line() == "dialogue":
		return _fail("the ride must not play again after the menu")
	if game.state_line() != moved:
		push_error("after the menu: '%s', wanted '%s'" % [game.state_line(), moved])
		get_tree().quit(1)
		return
	await _finish()

func _silver(what: String) -> int:
	# One number out of the game's silver line, such as "purse".
	var words: PackedStringArray = game.silver_line().split(" ")
	return int(words[words.find(what) + 1])

# A sorcerer in the first barrow: the rites screen, a scroll studied, a
# cold light raised, a question put to the dead, and the marks counted.
func _run_rites() -> void:
	await _keys(KEY_DOWN, 6)
	await _shot("220_creation_sorcerer")
	await _key(KEY_ENTER)
	var line: String = game.sorcery_line()
	print("at the start: ", line)
	if not line.begins_with("marks 1 rites blood_mend "):
		return _fail("a sorcerer begins with a mark and Blood-mend")
	# A rite is long, and what lives in the barrow does not wait for it:
	# this script has the place to itself.
	_alone()
	await _keys(KEY_DOWN, 9)
	await _keys(KEY_RIGHT, 5)
	await _keys(KEY_UP, 2)
	game.dread_line(0)
	# The list: the rite they know, and the scroll they carry.
	await _key(KEY_Z)
	await _shot("221_rites_screen")
	await _key(KEY_ESCAPE)
	if not game.state_line().contains("playing true"):
		return _fail("Escape leaves the rites screen and not the game")
	# Replay the original 0.8 casts and prices from the legacy list.
	game.qa_legacy_rites(true)
	# A hundred turns over the scroll, in the dark.
	_alone()
	if not game.do_rite("Study the scroll"):
		return _fail("a carried scroll can be studied")
	print("after study: ", game.sorcery_line())
	# The cold light. A rite may fail, and takes its price all the same.
	game.teach_rite("corpse_light")
	for i in 5:
		if not game.sorcery_line().contains("light 0 "):
			break
		game.dread_line(0)
		_alone()
		if not game.do_rite("Corpse-light"):
			return _fail("a known rite is on the list")
		await get_tree().process_frame
	line = game.sorcery_line()
	print("after the light: ", line, " | ", game.dread_line(-1))
	if line.contains("light 0 "):
		return _fail("the corpse-light is raised within five tries")
	await _shot("222_corpse_light")
	# One question to the dead beside the looter, paid for in blood.
	game.teach_rite("speak_with_the_dead")
	await _key(KEY_RIGHT)
	var asked := false
	for i in 5:
		game.dread_line(0)
		_alone()
		if not game.do_rite("Where is the way"):
			return _fail("there is a body in reach to ask")
		await get_tree().process_frame
		if game.log_markup().contains("on your map now"):
			asked = true
			break
	if not asked:
		return _fail("the dead answer within five tries")
	await _shot("223_the_dead_answer")
	# The third mark shows in the top line.
	game.teach_rite("marks 3")
	await _key(KEY_KP_5)
	line = game.sorcery_line()
	print("at the end: ", line)
	if not line.begins_with("marks 3 "):
		return _fail("marks are counted")
	await _shot("224_three_marks")
	game.qa_legacy_rites(false)


# Sealed testaments: the seal looked over, the clay broken, and what
# is read kept in the journal.
func _run_lore() -> void:
	await _key(KEY_ENTER)
	_alone()
	game.dread_line(0)
	await _key(KEY_U)
	if not game.state_line().contains("playing true"):
		return _fail("an empty journal does not open")
	print("at the start: ", game.lore_line())
	if not game.hand_testament(11):
		return _fail("a testament can be handed over")
	if not game.has_light():
		await _key(KEY_L)
	await _key(KEY_B)
	await _shot("240_testament_rows")
	await _key(KEY_ESCAPE)
	if not game.do_make("Look over the seal"):
		return _fail("a seal can be looked over")
	for n in 30:
		await get_tree().process_frame
	var line: String = game.lore_line()
	print("after the seal: ", line)
	if not line.contains("judged 1"):
		return _fail("the seal was judged")
	# Writing of the middle of the table: nearly always a piece of lore.
	var read := 0
	for i in 12:
		_alone()
		game.dread_line(0)
		if i > 0:
			game.hand_testament(11)
		if not game.do_make("Break open"):
			return _fail("a testament can be broken open")
		for n in 40:
			await get_tree().process_frame
		line = game.lore_line()
		print("after reading ", i, ": ", line)
		if not line.contains("sealed 0"):
			return _fail("the seal is broken")
		read = _numbers(line, "journal")[0]
		if read > 0:
			break
	if read == 0:
		return _fail("a dozen testaments leave something in the journal")
	await _shot("241_testament_read")
	if not game.show_journal():
		return _fail("the journal opens")
	await _shot("242_journal")
	await _key(KEY_ESCAPE)
	if not game.state_line().contains("playing true"):
		return _fail("Escape leaves the journal and not the game")
	# The ends of the table: a curse, and a lesson.
	game.hand_testament(1)
	game.do_make("Break open")
	for n in 40:
		await get_tree().process_frame
	print("after the worst: ", game.lore_line())
	game.hand_testament(20)
	game.do_make("Break open")
	for n in 40:
		await get_tree().process_frame
	print("after the best: ", game.lore_line())
	if not game.is_alive():
		return _fail("the looter lives through the reading")
	await _shot("243_after_reading")


# A trap set again for the dead, a crossbow out of its niche, and a
# room that fills with water.
func _run_snares() -> void:
	await _key(KEY_ENTER)
	_alone()
	game.dread_line(0)
	if not game.lay_snare("smith"):
		return _fail("a looter can be made a trap-smith")
	if not game.lay_snare("spears"):
		return _fail("a made-safe trap can be laid")
	print("at the start: ", game.snare_line())
	var line := ""
	for i in 8:
		if not game.do_in_reach("Set it again"):
			return _fail("a trap-smith can set a made-safe trap again")
		for n in 40:
			await get_tree().process_frame
		line = game.snare_line()
		if line.begins_with("set 1"):
			break
	print("after setting it: ", line)
	if not line.begins_with("set 1"):
		return _fail("the trap is set within eight tries")
	await _shot("250_trap_set_again")
	# Something dead comes for the looter, and walks over it.
	if not game.lay_snare("walker"):
		return _fail("a bone-walker can be stood nearby")
	for i in 12:
		await _key(KEY_KP_5)
		if game.snare_line().begins_with("set 0"):
			break
	line = game.snare_line()
	print("after the walker: ", line)
	if not line.begins_with("set 0"):
		return _fail("the trap goes off under the walker")
	await _shot("251_trap_sprung")
	_alone()
	# A crossbow in the lid of a chest, cut out and set down.
	await _keys(KEY_DOWN, 2)
	if not game.lay_snare("bow"):
		return _fail("a chest with a made-safe crossbow can be laid")
	for i in 12:
		if not game.do_in_reach("Take the crossbow out"):
			break
		for n in 40:
			await get_tree().process_frame
		if game.snare_line().contains("crossbows 1"):
			break
	line = game.snare_line()
	print("after the niche: ", line)
	if not line.contains("crossbows 1"):
		return _fail("the crossbow comes out of its niche")
	await _key(KEY_B)
	await _shot("252_snare_rows")
	await _key(KEY_ESCAPE)
	if not game.do_make("Set the crossbow"):
		return _fail("a carried crossbow can be set down")
	for n in 40:
		await get_tree().process_frame
	line = game.snare_line()
	print("after setting the bow: ", line)
	if not (line.begins_with("set 1") and line.contains("crossbows 0")):
		return _fail("the crossbow is set at the looter's feet")
	# Down the barrow, into a room with a door, and onto the stone.
	await _keys(KEY_DOWN, 7)
	await _keys(KEY_RIGHT, 5)
	await _keys(KEY_UP, 2)
	_alone()
	game.dread_line(0)
	if not game.has_light():
		await _key(KEY_L)
	print("in the barrow: ", game.state_line())
	if not game.lay_snare("water"):
		return _fail("the room can be shut by its doors")
	await _key(KEY_RIGHT)
	line = game.snare_line()
	print("on the stone: ", line)
	if not line.contains("flood rising"):
		return _fail("the water starts")
	await _shot("253_door_shut")
	for i in 70:
		await _key(KEY_KP_5)
		if game.snare_line().contains("flood full"):
			break
	line = game.snare_line()
	print("sixty turns on: ", line)
	if not line.contains("flood full"):
		return _fail("the room fills")
	await _shot("254_flooded")
	if not game.lay_snare("drain"):
		return _fail("a door can be opened")
	await _key(KEY_KP_5)
	line = game.snare_line()
	print("the door open: ", line)
	if not line.contains("flood none"):
		return _fail("the water goes out by an open door")
	if not game.is_alive():
		return _fail("the looter lives through it")
	await _shot("255_drained")


# Gathering, a batch by torchlight, and what comes of it.
func _run_brew() -> void:
	await _key(KEY_ENTER)
	_alone()
	await _keys(KEY_DOWN, 9)
	await _keys(KEY_RIGHT, 5)
	await _keys(KEY_UP, 2)
	await _key(KEY_RIGHT)
	game.dread_line(0)
	print("at the start: ", game.making_line())
	# The lid comes off the sarcophagus first: twenty turns with the bar.
	if not game.do_in_reach("Open"):
		return _fail("there is a sarcophagus in reach")
	for n in 120:
		await get_tree().process_frame
	# Linen off the dead beside the looter.
	if not game.do_make("Take linen"):
		return _fail("there are wrappings in reach")
	await get_tree().process_frame
	var line: String = game.making_line()
	print("after the linen: ", line)
	if not line.contains("1 burial cloth"):
		return _fail("the linen is in the pack")
	# Herbs in the pack, a torch lit, and the list.
	if not game.hand_item("bog herbs", 2):
		return _fail("herbs can be handed over")
	if not game.has_light():
		await _key(KEY_L)
	# The pack came up with the open sarcophagus: B there means the bag.
	await _key(KEY_ESCAPE)
	await _key(KEY_B)
	await _shot("230_making_screen")
	await _key(KEY_ESCAPE)
	if not game.state_line().contains("playing true"):
		return _fail("Escape leaves the making screen and not the game")
	# A batch of draughts: two hundred turns over the pot. It may fail,
	# and wastes the herbs when it does.
	var made := false
	for i in 24:
		_alone()
		game.dread_line(0)
		if not game.has_light():
			game.hand_item("torch", 1)
			await _key(KEY_L)
		if not game.do_make("Go on with the healing draughts"):
			if not game.do_make("Make healing draughts"):
				game.hand_item("bog herbs", 2)
				continue
		if i == 0:
			print("mid batch: ", game.making_line())
			if game.making_line().contains("batch: none"):
				return _fail("a batch is in hand")
			await RenderingServer.frame_post_draw
			get_viewport().get_texture().get_image().save_png(out_dir.path_join("231_over_the_pot.png"))
		for n in 400:
			if not game.making_line().contains("working: true"):
				break
			await get_tree().process_frame
		for n in 20:
			await get_tree().process_frame
		line = game.making_line()
		print("after batch ", i, ": ", line)
		if line.split(";")[0].contains("healing draught"):
			made = true
			break
		if not game.is_alive():
			return _fail("the looter lives through a batch")
	if not made:
		return _fail("draughts come of it within a dozen batches")
	await _shot("232_draughts_made")
	# A flask of spirits: less dread, duller wits.
	game.hand_item("flask of spirits", 1)
	if not game.do_make("Drink a flask of spirits"):
		return _fail("a carried flask can be drunk")
	await get_tree().process_frame
	line = game.making_line()
	print("after the flask: ", line)
	if not line.contains("tipsy: true"):
		return _fail("the drink is felt")
	# Bandages from the linen and another length of it.
	game.hand_item("burial cloth", 1)
	if not game.do_make("Make four bandages from burial cloth"):
		return _fail("two lengths of linen make bandages")
	for n in 200:
		if not game.making_line().contains("working: true"):
			break
		await get_tree().process_frame
	print("after the bandages: ", game.making_line())
	await _shot("233_the_pack")
	# Salt across the floor, venom on the knife, a line by the door.
	game.hand_item("ghost salt", 1)
	if not game.do_make("Lay a line of ghost salt"):
		return _fail("ghost salt can be laid")
	game.hand_item("weak venom", 1)
	if not game.do_make("Put the weak venom"):
		return _fail("venom goes on the blade in hand")
	await _key(KEY_LEFT)
	game.hand_item("alarm line", 1)
	if not game.do_make("Set an alarm line"):
		return _fail("an alarm line can be set")
	line = game.making_line()
	print("laid and set: ", line)
	if not line.contains("salt 1 lines 1 venom 3"):
		return _fail("the salt, the line and the venom are where they were put")
	# Something to throw at: a pot of fire, then one of smoke (smoke hides
	# what stands behind it, so it goes last).
	if not game.has_light():
		game.hand_item("torch", 1)
		await _key(KEY_L)
	if game.raise_haunt("rat_pack") == Vector2i(-1, -1):
		return _fail("there is room for rats")
	await _key(KEY_KP_5)
	game.hand_item("smoke pot", 1)
	game.hand_item("fire pot", 1)
	if not game.do_make("Throw the fire pot"):
		return _fail("there is something to throw the fire at")
	await _shot("234_fire")
	if not game.making_line().contains("fires 1"):
		return _fail("the fire burns")
	if game.raise_haunt("shambler") == Vector2i(-1, -1):
		return _fail("there is room for a shambler")
	await _key(KEY_KP_5)
	if not game.do_make("Throw the smoke pot"):
		return _fail("there is something to throw the smoke at")
	await _shot("235_smoke")
	line = game.making_line()
	print("at the end: ", line)
	if not line.contains("smokes 1"):
		return _fail("the smoke hangs")


# Takes what walks the first barrow, and what wanders into it, off the
# field.
# The deep under the deep field (13e): the slab over the stair down, the
# slab split, the cave at the foot of the stair, the last tomb's hall.
func _run_depths() -> void:
	await _key(KEY_ENTER)
	await _keys(KEY_DOWN, 4)
	await _key(KEY_ENTER)
	var line: String = game.depths_line("")
	print("the deep: ", line)
	if not line.begins_with("level 3 sealed true districts 3"):
		return _fail("a deep field has its deep, sealed: " + line)
	if not line.contains("wyrm true"):
		return _fail("the Wyrm lies in the last tomb: " + line)
	if game.depths_line("stair").begins_with("could not"):
		return _fail("the stair down can be stood beside")
	_alone_deep()
	game.dread_line(0)
	if not game.has_light():
		await _key(KEY_L)
	await _key(KEY_KP_5)
	await _shot("400_the_sealed_stair")
	line = game.depths_line("down")
	if not line.begins_with("could not"):
		return _fail("the sealed stair cannot be taken: " + line)
	game.depths_line("open")
	await _key(KEY_KP_5)
	await _shot("401_the_slab_splits")
	_alone_deep()
	line = game.depths_line("down")
	print("down: ", line)
	if not line.contains("sealed false") or not line.contains("visited 1"):
		return _fail("the stair is taken to the foot of the deep: " + line)
	await _key(KEY_KP_5)
	await _shot("402_the_foot_of_the_stair")
	_alone_deep()
	line = game.depths_line("hall")
	print("at the hall: ", line)
	if line.begins_with("could not"):
		return _fail("the way into the last tomb can be stood in")
	game.dread_line(0)
	await _key(KEY_KP_5)
	await _shot("403_the_way_into_the_last_tomb")
	# Just inside the door: the passage winds away and the Wyrm sleeps
	# on, heard but not seen.
	_alone_deep()
	game.wyrm_line("door")
	game.dread_line(0)
	if not game.has_light():
		await _key(KEY_L)
	await _key(KEY_KP_5)
	line = game.wyrm_line("")
	print("in the door: ", line)
	if not line.begins_with("woke false"):
		return _fail("the Wyrm sleeps on with the hall between: " + line)
	await _shot("403b_the_coil")
	# Beside the princess the Wyrm is seen asleep on its hoard, as long
	# as no time goes by. Then, in front of it with a flame lit, it wakes
	# and its wings put the flame out.
	_alone_deep()
	line = game.wyrm_line("her")
	print("in the hall: ", line)
	if not line.begins_with("woke false") or not line.contains("bound true"):
		return _fail("the Wyrm sleeps and the princess is bound: " + line)
	await _shot("403c_the_wyrm_asleep")
	game.wyrm_line("hall 10")
	if not game.has_light():
		await _key(KEY_L)
	game.dread_line(0)
	await _key(KEY_KP_5)
	line = game.wyrm_line("")
	print("it wakes: ", line)
	if not line.contains("woke true") or line.contains("wingbeats 0") or not line.contains("lights 0"):
		return _fail("the Wyrm wakes and beats out the flames: " + line)
	await _shot("404_the_wyrm_wakes")
	# Lit again, close in, and its breath comes.
	game.dread_line(0)
	game.wyrm_line("hall 4")
	if not game.has_light():
		await _key(KEY_L)
	if game.wyrm_line("").contains("breaths 0"):
		game.wyrm_line("breathe")
		await _key(KEY_KP_5)
	line = game.wyrm_line("")
	print("its breath: ", line)
	if line.contains("breaths 0"):
		return _fail("the Wyrm breathes on a looter in reach: " + line)
	await _shot("405_grave_breath")
	# Beside it, the princess in her chains.
	if not game.is_alive():
		return _fail("one breath does not kill a whole looter")
	game.wyrm_line("her")
	game.dread_line(0)
	await _key(KEY_KP_5)
	if game.portrait_line() != "portraits/maelis_sleeping":
		return _fail("sleeping portrait in chains")
	await _shot("406_the_princess_in_chains")
	await _finish()


# The ways past the Wyrm worked in its hall: the marked pillars, the
# anchors of its rite, and the roof coming down.
func _run_ways() -> void:
	await _key(KEY_ENTER)
	await _keys(KEY_DOWN, 4)
	await _key(KEY_ENTER)
	game.depths_line("open")
	game.depths_line("stair")
	_alone_deep()
	if game.depths_line("down").begins_with("could not"):
		return _fail("the stair down to the deep is taken")
	_alone_deep()
	var line: String = game.ways_line("")
	print("the hall: ", line)
	if line != "pillars 4 anchors 3 hidden 3 roof still end none":
		return _fail("the hall has four marked pillars and three hidden anchors: " + line)
	line = game.ways_line("anchors 1")
	print("anchors: ", line)
	if not line.contains("anchors 1"):
		return _fail("two anchors are broken: " + line)
	game.ways_line("anchor")
	game.dread_line(0)
	if not game.has_light():
		await _key(KEY_L)
	await _shot("411_an_anchor_of_the_rite")
	# Begun and left at once: broken, the last one would undo the Wyrm
	# before the roof falls on it.
	if not game.do_in_reach("Break the rite"):
		return _fail("an anchor of the rite can be broken")
	game.hand_item("pickaxe", 1)
	game.ways_line("pillars 1")
	game.ways_line("pillar")
	game.dread_line(0)
	# The last of the four: the looter is told what it means before
	# anything is struck, and no time goes by. The Wyrm is awake and near.
	if not game.do_in_reach("Break the pillar"):
		return _fail("a marked pillar can be broken")
	await _shot("410_a_marked_pillar")
	# The last pillar, then out of the hall before the roof comes down.
	line = game.ways_line("pillars 0")
	if not line.contains("falls at"):
		return _fail("the roof starts to come down: " + line)
	game.depths_line("hall")
	game.dread_line(0)
	await _key(KEY_KP_5)
	await _shot("411b_the_roof_groans")
	line = game.ways_line("roof")
	print("the roof: ", line)
	if not line.ends_with("end buried"):
		return _fail("the Wyrm is buried under its hall: " + line)
	if not game.is_alive():
		return _fail("the looter got out from under it")
	game.dread_line(0)
	await _key(KEY_KP_5)
	await _shot("412_the_roof_comes_down")
	await _finish()


# The princess stolen out of the deep: her chains struck off, carried
# up the stair with the Wyrm coming after, and home to the camp.
func _run_steal() -> void:
	await _key(KEY_ENTER)
	await _keys(KEY_DOWN, 4)
	await _key(KEY_ENTER)
	game.depths_line("open")
	game.depths_line("stair")
	_alone_deep()
	if game.depths_line("down").begins_with("could not"):
		return _fail("the stair down to the deep is taken")
	_alone_deep()
	var line: String = game.steal_line("")
	print("her: ", line)
	if not line.begins_with("free false awake false carried false"):
		return _fail("she lies chained and asleep: " + line)
	game.wyrm_line("her")
	# Struck while it sleeps in its hall, every blow wakes it and its
	# breath stops the work: the script waits for it to go hunting.
	game.steal_line("away")
	game.dread_line(0)
	if not game.has_light():
		await _key(KEY_L)
	if not game.do_in_reach("Strike off the chains"):
		return _fail("her chains can be struck off")
	for i in 600:
		if game.steal_line("").begins_with("free true"):
			break
		await get_tree().process_frame
	if not game.is_alive():
		return _fail("the looter lived through striking the chains")
	line = game.steal_line("")
	print("struck: ", line)
	if not line.begins_with("free true awake true"):
		return _fail("the chains are off and she is awake: " + line)
	game.dread_line(0)
	if not game.has_light():
		await _key(KEY_L)
	if game.portrait_line() != "portraits/maelis":
		return _fail("awake portrait after release")
	await _shot("413_the_chains_struck_off")
	if not game.do_in_reach("Carry"):
		game.steal_line("carry")
	line = game.steal_line("")
	if not line.contains("carried true"):
		return _fail("the looter carries her: " + line)
	await _key(KEY_KP_5)
	await _shot("414_carried_out_of_the_hall")
	game.steal_line("out")
	_alone_deep()
	await _key(KEY_LESS)
	line = game.steal_line("")
	print("out: ", line)
	if not line.contains("out true") or not line.contains("abroad true"):
		return _fail("she is out of the deep and the Wyrm rises after her: " + line)
	# It comes up behind the stair a few turns later.
	for i in 12:
		if game.steal_line("").ends_with("wyrm 2"):
			break
		await _key(KEY_KP_5)
	line = game.steal_line("")
	if not line.ends_with("wyrm 2"):
		return _fail("the Wyrm comes up after her: " + line)
	if not game.has_light():
		await _key(KEY_L)
	await _shot("415_the_wyrm_comes_up")
	# Away before it closes; home by the camp road.
	game.story_line("camp")
	await _key(KEY_KP_5)
	line = game.steal_line("")
	print("home: ", line)
	if not line.contains("home true"):
		return _fail("she is brought home to the camp: " + line)
	if not game.is_alive():
		return _fail("the looter got her home alive")
	await _shot("416_home_with_her")
	await _finish()


# Who comes to the end: two keepers hold the hall's mouth, the hands of
# the lich come down after the looter, and the sorceress comes for the
# Wyrm and has her binding taken from her.
func _run_end() -> void:
	await _key(KEY_ENTER)
	await _keys(KEY_DOWN, 4)
	await _key(KEY_ENTER)
	game.depths_line("open")
	game.depths_line("stair")
	_alone_deep()
	if game.depths_line("down").begins_with("could not"):
		return _fail("the stair down to the deep is taken")
	_alone_deep()
	game.gathering_line("region")
	game.gathering_line("trust 6")
	game.gathering_line("letters")
	game.wyrm_line("hall 12")
	var line: String = game.gathering_line("mouth")
	print("keepers: ", line)
	if not line.contains("keepers 2 of 2"):
		return _fail("two keepers hold the mouth of the hall: " + line)
	game.dread_line(0)
	if not game.has_light():
		await _key(KEY_L)
	await _key(KEY_KP_5)
	# The Wyrm asks for a game, and is left waiting.
	if game.dialogue_line() != "":
		await _key(KEY_ESCAPE)
	await _shot("417_the_keepers_hold_the_mouth")
	line = game.gathering_line("gather")
	print("gathered: ", line)
	if not line.contains("hands 3 of 3"):
		return _fail("the three hands still standing come: " + line)
	game.dread_line(0)
	await _key(KEY_KP_5)
	await _shot("418_the_hands_come")
	_alone_deep()
	line = game.gathering_line("come")
	if not line.contains("her come escort 2"):
		return _fail("she comes with two blood-bound: " + line)
	game.gathering_line("her")
	game.gathering_line("begin")
	game.dread_line(0)
	if not game.has_light():
		await _key(KEY_L)
	await _shot("419_her_binding_begins")
	if not game.do_in_reach("Take the binding"):
		return _fail("with her letters whole the binding can be taken")
	line = game.gathering_line("")
	print("taken: ", line)
	if not line.ends_with("end held"):
		return _fail("the Wyrm is held by the looter's blood: " + line)
	if not game.is_alive():
		return _fail("the looter lived to take it")
	game.dread_line(0)
	await _shot("420_the_wyrm_is_yours")
	await _finish()


# The end of the story: in the third act, with the doom clock running,
# the princess is stolen out of the deep and brought home. The king pays
# for her in camp, and then the ending's screen comes up; Enter goes on
# playing.
func _run_endings() -> void:
	await _key(KEY_ENTER)
	await _keys(KEY_DOWN, 4)
	await _key(KEY_ENTER)
	game.gathering_line("region")
	var line: String = game.ending_line("act3")
	print("act three: ", line)
	if not line.contains("left 10"):
		return _fail("ten days on the doom clock: " + line)
	game.depths_line("open")
	game.depths_line("stair")
	_alone_deep()
	if game.depths_line("down").begins_with("could not"):
		return _fail("the stair down to the deep is taken")
	_alone_deep()
	game.wyrm_line("her")
	game.steal_line("away")
	game.steal_line("chains")
	game.steal_line("carry")
	game.steal_line("out")
	_alone_deep()
	await _key(KEY_LESS)
	game.story_line("camp")
	await _key(KEY_KP_5)
	line = game.ending_line("")
	print("the king is at the camp: ", line)
	if not line.contains("ending rescued_opposed screen false"):
		return _fail("she is home before the clock ran out, and the king is heard before the end: " + line)
	# Her father pays what he promised, and she answers for herself.
	var talk: String = game.dialogue_line()
	print("the king: ", talk)
	if not talk.contains("King Taranor") or not talk.contains("Audience(Hand)"):
		return _fail("the king waits at his fire: " + talk)
	await _shot("440_the_king_at_his_fire")
	await _key(KEY_1)
	talk = game.dialogue_line()
	if talk.contains("Audience(Silver)") or not talk.contains("Audience(Hall)"):
		return _fail("ten thousand is paid once: " + talk)
	await _key(KEY_1)
	await _shot("441_a_hall_in_dunmere")
	await _key(KEY_1)
	talk = game.dialogue_line()
	print("her answer: ", talk)
	if not talk.contains("Princess Maelis") or talk.contains("Audience(Hand)"):
		return _fail("she answers for herself, once: " + talk)
	await _shot("442_she_answers_for_herself")
	await _key(KEY_ESCAPE)
	line = game.ending_line("")
	print("the end: ", line)
	if not line.contains("ending rescued_opposed screen true") or game.dialogue_line() != "":
		return _fail("the king rides home and the ending follows: " + line)
	await _shot("421_the_quiet_moor")
	if not game.after_line("").contains(" music QuietMoor"):
		return _fail("the quiet moor's own music plays at its ending: " + game.after_line(""))
	await _key(KEY_ENTER)
	line = game.ending_line("")
	if not line.ends_with("screen false"):
		return _fail("Enter goes on playing: " + line)
	if not game.is_alive():
		return _fail("the looter lives on after the end")
	await _shot("422_the_morning_after")
	await _finish()


# The world after each ending, in a region game: the quiet moor's cheaper
# camp and the keepers selling, the last of the line's town, two queens'
# patrol letting the looter pass, the new serpent's dead getting up in a
# field with no maze; and the old diggers selling the way past the far
# ring, walked to.
func _run_after() -> void:
	await _key(KEY_ENTER)
	await _key(KEY_ENTER)
	await _decline_guide()
	var before: String = game.after_line("")
	print("before the end: ", before)
	if not before.begins_with("after none ") or not before.contains(" word 1:"):
		return _fail("no world after before the end: " + before)
	game.after_line("learn")
	game.after_line("keepers")
	if not game.after_line("").contains(" word - "):
		return _fail("twelve fields and no more before the end")
	var line: String = game.after_line("quiet_moor")
	print("the quiet moor: ", line)
	if not line.contains(" keepers true ") or not line.contains(" word 12:400 "):
		return _fail("the keepers stay and the way beyond is for sale: " + line)
	if _number(line, "sword") >= _number(before, "sword") or _number(line, "wander") >= _number(before, "wander"):
		return _fail("the quiet moor is cheaper and quieter: " + before + " / " + line)
	game.deal_with("keepers", "nothing of the kind")
	var rows: String = game.qa_rows()
	print("the keepers sell: ", rows)
	if not rows.contains("ghost salt") or not rows.contains("seal-stone"):
		return _fail("the keepers sell from their tent: " + rows)
	await _shot("430_the_keepers_stay_and_sell")
	await _key(KEY_ESCAPE)
	await _key(KEY_M)
	await _shot("437_map_after_the_quiet_moor")
	await _key(KEY_ESCAPE)
	line = game.after_line("last_of_the_line")
	print("the last of the line: ", line)
	if not line.contains(" stage town ") or not line.contains(" keepers false "):
		return _fail("the camp is a town and the keepers are gone: " + line)
	game.story_line("camp")
	await _shot("431_the_camp_is_a_town")
	await _key(KEY_M)
	await _shot("438_map_the_camp_a_town")
	await _key(KEY_ESCAPE)
	line = game.after_line("two_queens")
	print("two queens: ", line)
	if not line.contains(" surcharge 0 ") or not line.contains(" patrol 3 "):
		return _fail("no surcharge, and her patrol walks the near field: " + line)
	await _key(KEY_M)
	await _shot("439_map_two_queens")
	await _key(KEY_ESCAPE)
	if game.after_line("meet").begins_with("could not"):
		return _fail("one of her patrol to meet")
	await _shot("432_her_patrol_lets_you_pass")
	await _keys(KEY_KP_5, 4)
	if not game.is_alive() or not game.after_line("").contains(" patrol 3 "):
		return _fail("her patrol leaves the looter be: " + game.after_line(""))
	await _shot("433_still_let_be")
	line = game.after_line("new_serpent")
	print("the new serpent: ", line)
	var spread: String = game.spread_line("days 10")
	print("ten days on: ", spread)
	if not spread.contains("rounds 2") or not game.log_markup().contains("stopped sleeping"):
		return _fail("the mounds of a field with no maze wake every five days: " + spread)
	await _shot("434_the_dead_do_not_rest")
	game.story_line("camp")
	game.after_line("rich")
	if not game.deal_with("diggers", "The way to another field"):
		return _fail("the old diggers sell the way past the far ring")
	line = game.after_line("")
	print("bought: ", line)
	if not line.contains(" fields 13") or not line.contains(" word 13:400 "):
		return _fail("a thirteenth field, and another after it: " + line)
	await _key(KEY_ESCAPE)
	await _key(KEY_M)
	await _shot("435_lands_beyond_on_the_map")
	await _key(KEY_ESCAPE)
	line = game.story_line("walk 12")
	print("walked: ", line, " / ", game.region_line(""))
	if line.begins_with("could not") or not game.region_line("").begins_with("here 12 "):
		return _fail("the way past the far ring is walked")
	await _shot("436_a_field_beyond_the_far_ring")
	await _finish()


# A number that follows a word in a test line.
func _number(line: String, word: String) -> int:
	var words: PackedStringArray = line.split(" ")
	return int(words[words.find(word) + 1])


# Banishes every kind of the dead and the living but the Wyrm from the
# level the looter is on.
func _alone_deep() -> void:
	_alone()
	for what in ["blood_bound", "wraith", "bone_heap", "barrow_lord", "wight", "masked_dead", "stone_warden", "mourning_shade", "bog_dead", "hand_of_the_lich", "tomb_cultist", "urn_swarm", "niche_lurker", "crypt_spider"]:
		game.deep_line(what, true)


func _alone() -> void:
	for what in ["rat_pack", "bone_walker", "shambler", "grave_beetle", "ghoul",
			"barrow_hound", "barrow_bowman", "cairn_walker", "keener", "pyre_dead", "oathman",
			"wolf", "bear"]:
		game.deep_line(what, true)


func _fail(why: String) -> void:
	failed = true
	push_error(why + ": " + game.silver_line() + " / " + game.state_line())
	get_tree().quit(1)

# One looter after another: a thief dies under the first barrow, the
# next looter wakes in the same camp, finds the body where it fell and
# heaps stones over it; then dies there too, and the one after meets
# them walking.
func _run_heir() -> void:
	await _key(KEY_ENTER)
	var first: String = game.state_line().get_slice(" turn ", 0)
	await _keys(KEY_DOWN, 9)
	await _keys(KEY_RIGHT, 5)
	await _keys(KEY_UP, 2)
	await _key(KEY_L)
	if not game.state_line().contains(" at 1,"):
		return _fail("the thief is under the first barrow")
	var fell: String = game.state_line().get_slice(" at ", 1).get_slice(" ", 0)
	game.legacy_line("die")
	await _shot("340_dead_under_the_barrow")
	var report: String = game.legacy_line("report")
	if not report.contains("level 1") or not report.contains("camp chest") or not report.contains("press Tab") or not report.contains("Make the next looter") or report.contains("{"):
		return _fail("death shows the recovery mark, inheritance and next looter: " + report)
	if game.is_alive():
		return _fail("the thief is dead")
	# Enter, and the next looter is made: the gravedigger this time.
	await _key(KEY_ENTER)
	await _shot("341_the_next_looter")
	await _keys(KEY_DOWN, 2)
	await _key(KEY_ENTER)
	await _shot("342_wakes_in_the_same_camp")
	var line: String = game.legacy_line("")
	print("the next looter: ", line, " / ", game.state_line(), " / ", game.silver_line())
	if not game.is_alive() or not game.silver_line().contains("camp true"):
		return _fail("the next looter wakes in the camp")
	if game.state_line().get_slice(" turn ", 0) == first:
		return _fail("it is another looter")
	if not line.begins_with("fallen 1 [") or not line.contains(" Lying at " + fell):
		return _fail("the first looter lies where they fell: " + line + " / " + fell)
	# Out to the menu and back: the same looter, the same dead.
	await _key(KEY_ESCAPE)
	await _key(KEY_ENTER)
	if game.legacy_line("") != line or not game.is_alive():
		return _fail("continued as the next looter: " + game.legacy_line(""))
	# To the body, by torchlight.
	game.legacy_line("body")
	await _key(KEY_L)
	await _key(KEY_KP_5)
	await _shot("343_the_body_where_it_fell")
	await _key(KEY_X)
	await _shot("344_what_can_be_done_for_them")
	await _key(KEY_ESCAPE)
	if not game.do_in_reach("Heap stones"):
		return _fail("the body can be laid out")
	await _shot("345_laid_under_stones")
	line = game.legacy_line("")
	print("laid out: ", line)
	if not line.contains(" Buried at "):
		return _fail("the first looter lies under stones: " + line)
	# This one dies here too, and is left; the third meets them walking.
	game.legacy_line("die")
	await _key(KEY_ENTER)
	await _key(KEY_ENTER)
	line = game.legacy_line("")
	if not line.begins_with("fallen 2 [") or not game.is_alive():
		return _fail("a third looter, and two dead: " + line)
	line = game.legacy_line("rise")
	await _key(KEY_L)
	await _key(KEY_KP_5)
	await _shot("346_met_wearing_it")
	print("risen: ", line)
	if not line.contains(" Risen at ") or not line.contains(" Buried at "):
		return _fail("the second looter walks and the first does not: " + line)

# The rumour table: three things told a visit, true or false, at three
# prices and pinned on the map; then the looter gives the barrows up,
# thinks better of it, gives them up again, and the next looter asks the
# old hand what they know.
func _run_rumours() -> void:
	await _key(KEY_ENTER)
	await _key(KEY_ENTER)
	game.rumour_line("rich")
	var first: String = game.state_line().get_slice(" turn ", 0)
	for row in ["Tavern talk", "A digger's word", "A sold secret"]:
		if not game.deal_with("diggers", row):
			return _fail("the old diggers sell " + row)
	await _shot("350_three_things_told")
	var line: String = game.rumour_line("")
	print("told: ", line)
	if not line.begins_with("rumours 3 (") or not line.contains("told 3;"):
		return _fail("three rumours, the three of a visit: " + line)
	await _key(KEY_ESCAPE)
	game.deal_with("diggers", "Tavern talk")
	line = game.rumour_line("")
	if not line.begins_with("rumours 3 ("):
		return _fail("no more than three a visit: " + line)
	await _key(KEY_ESCAPE)
	await _key(KEY_M)
	await _shot("351_pinned_on_the_map")
	await _key(KEY_ESCAPE)
	# Giving it up opens the making of the next looter; Escape there
	# thinks better of it.
	if not game.deal_with("keeper", "Give up the barrows"):
		return _fail("the keeper's list has giving up")
	await _shot("352_who_takes_the_tent")
	await _key(KEY_ESCAPE)
	if game.state_line().get_slice(" turn ", 0) != first or game.rumour_line("").contains("retired 1"):
		return _fail("Escape leaves the looter as they were")
	game.deal_with("keeper", "Give up the barrows")
	await _keys(KEY_DOWN, 2)
	await _key(KEY_ENTER)
	await _shot("353_the_tent_changes_hands")
	line = game.rumour_line("")
	print("retired: ", line, " / ", game.state_line())
	if game.state_line().get_slice(" turn ", 0) == first or not game.is_alive():
		return _fail("another looter has the tent")
	if not line.contains("retired 1") or not line.contains("old hands standing 1") or line.contains("dear None"):
		return _fail("the old hand sits by the rumour table, and the camp's prices have moved: " + line)
	game.rumour_line("old")
	if game.screen_line() != "dialogue" or not game.dialogue_line().contains("Business(Diggers)"):
		return _fail("the retired looter must speak in person")
	await _shot("354_asking_the_old_hand")
	await _key(KEY_1)
	var held := int(line.get_slice(" ", 1))
	if not game.deal_with("diggers", "Ask "):
		return _fail("the old hand can be asked")
	line = game.rumour_line("")
	print("asked: ", line)
	if int(line.get_slice(" ", 1)) != held + 1:
		return _fail("the old hand told something: " + line)
	await _key(KEY_ESCAPE)
	# Out to the menu and back: the old hand is still there.
	await _key(KEY_ESCAPE)
	await _key(KEY_ENTER)
	if not game.rumour_line("").contains("old hands standing 1"):
		return _fail("continued with the old hand in camp: " + game.rumour_line(""))

# The region: a new looter's first field is a cairn scatter, the old
# diggers sell the way to a second, the signpost shows the map, and
# the looter walks there and back, then on to a maze field in the
# middle ring. Each field left is kept in a file of its own.
# With the map open and a place chosen: walks there, gives the first
# answer to whatever stands in the way, and goes in.
func _walk_there() -> void:
	for i in 400:
		if not game.region_line("").contains("map open"):
			return
		elif game.screen_line() == "dialogue":
			await _key(KEY_1)
		elif game.region_line("").contains("walking true"):
			await get_tree().create_timer(0.1).timeout
		else:
			await _key(KEY_ENTER)
	_fail("the walk comes to an end: " + game.region_line(""))


# Waits for the looter to stand still on the map.
func _stand_still() -> void:
	for i in 100:
		await get_tree().create_timer(0.1).timeout
		if not game.region_line("").contains("walking true"):
			return


# Down from the map onto the ground of the open country: the moor above the
# first field, over its edge into the next hexagon, a lone cairn, a wood, the
# river and a farm, with the map of each, and home.
func _run_ground() -> void:
	await _key(KEY_ENTER)
	await _key(KEY_ENTER)
	await _decline_guide()
	game.region_line("quiet")
	game.restock_line("post")
	await _key(KEY_X)
	await _key(KEY_1)
	await _key(KEY_UP)
	await _key(KEY_ENTER)
	await get_tree().create_timer(0.15).timeout
	await _stand_still()
	await _shot("ground_on_the_map")
	var turn := _turn()
	await _key(KEY_ENTER)
	var line: String = game.wild_line("")
	print("down: ", line)
	if line.begins_with("ground -1") or game.region_line("").contains("map open"):
		return _fail("Enter goes down onto the hexagon: " + line)
	if _turn() != turn:
		return _fail("the looter was there already")
	await _shot("ground_moor")
	await _key(KEY_RIGHT)
	await _key(KEY_LEFT)
	await _key(KEY_M)
	await _shot("ground_moor_map")
	await _key(KEY_M)
	# Over the edge lies the next one.
	game.wild_line("north")
	await get_tree().create_timer(0.3).timeout
	await _shot("ground_edge")
	line = game.wild_line("")
	await _key(KEY_UP)
	await get_tree().create_timer(0.3).timeout
	print("over: ", line, " / ", game.wild_line(""))
	if game.wild_line("").get_slice(" at ", 0) == line.get_slice(" at ", 0):
		return _fail("a step over the edge is a step into the next hexagon: " + line)
	await _shot("ground_over_the_edge")
	# To the menu and back.
	line = game.wild_line("")
	await _key(KEY_ESCAPE)
	await _key(KEY_ENTER)
	if game.wild_line("") != line:
		return _fail("continued on the same ground: " + line + " / " + game.wild_line(""))
	await _up_to_the_map()
	# A cairn nobody has a name for.
	game.wild_line("cairn")
	await _shot("ground_cairn_unseen")
	await _key(KEY_ENTER)
	line = game.wild_line("mound")
	print("cairn: ", line)
	if line.begins_with("ground -1") or line.contains("cairns 0") or not line.contains("known 1"):
		return _fail("there is a cairn, and it is noted: " + line)
	await get_tree().create_timer(0.3).timeout
	await _shot("ground_cairn")
	await _key(KEY_M)
	await _shot("ground_cairn_map")
	await _key(KEY_M)
	await _up_to_the_map()
	await _shot("ground_cairn_marked")
	for place in GROUNDS:
		game.wild_line("at " + GROUNDS[place])
		await _key(KEY_ENTER)
		await get_tree().create_timer(0.3).timeout
		if game.wild_line("").begins_with("ground -1"):
			return _fail("the looter goes down onto the " + place)
		if place in ["road", "river"]:
			game.wild_line("path")
			await get_tree().create_timer(0.3).timeout
		await _shot("ground_" + place)
		if place in ["pines", "oaks", "hills", "road"]:
			for what in ["trail", "brook"]:
				game.wild_line(what)
				await get_tree().create_timer(0.3).timeout
				await _shot("ground_%s_%s" % [place, what])
		var since := Time.get_ticks_msec()
		await _key(KEY_M)
		print("the map of the %s in %d ms, %d frames a second" % [place, Time.get_ticks_msec() - since, Engine.get_frames_per_second()])
		await _shot("ground_%s_map" % place)
		await _key(KEY_M)
		await _up_to_the_map()
	await _finish()


# The village on the Spade Road at every hour, the talk in it and its map.
func _run_village() -> void:
	await _key(KEY_ENTER)
	await _key(KEY_ENTER)
	await _decline_guide()
	game.region_line("quiet")
	game.restock_line("post")
	await _key(KEY_X)
	await _key(KEY_1)
	game.wild_line("at 14,10")
	await get_tree().create_timer(0.15).timeout
	await _shot("village_on_the_map")
	await _key(KEY_ENTER)
	var line: String = game.village_line("green")
	print("green: ", line)
	if not line.begins_with("in true"):
		return _fail("Enter goes down onto the green: " + line)
	# In the morning they are out on their strips.
	for who in ["jenet", "corm", "sele", "tam", "nan"]:
		line = game.village_line("dawn " + who if who == "jenet" else who)
		await _shot("village_field_" + who)
	line = game.village_line("green")
	await _shot("village_green")
	await _key(KEY_M)
	await _shot("village_map")
	await _keys(KEY_PLUS, 1)
	await _shot("village_map_near")
	await _key(KEY_M)
	await _keys(KEY_MINUS, 4)
	game.village_line("street")
	await _shot("village_street")
	line = game.village_line("farrier")
	await _shot("village_forge")
	line = game.village_line("dusk street")
	await _shot("village_dusk")
	line = game.village_line("evening street")
	print("evening: ", line)
	await _shot("village_evening")
	await _keys(KEY_PLUS, 4)
	line = game.village_line("bar")
	await _shot("village_alehouse")
	if not game.do_in_reach("Talk to"):
		return _fail("the alewife serves over the bar: " + line)
	print("alewife: ", game.dialogue_line())
	await _shot("village_alewife")
	await _key(KEY_1)
	print("counter: ", game.silver_line())
	await _shot("village_counter")
	await _key(KEY_ESCAPE)
	for who in ["farrier", "hob", "jenet", "corm", "tam", "sele"]:
		if not game.village_talk(who):
			return _fail(who + " can be talked with of an evening: " + game.village_line(""))
		print(who, ": ", game.dialogue_line())
		await _shot("village_talk_" + who)
		await _key(KEY_ESCAPE)
	line = game.village_line("night corm")
	await _shot("village_asleep")
	await _finish()


# A hexagon of each kind, by its place on the map of the country.
const GROUNDS := {
	"pines": "1,2", "oaks": "1,8", "marsh": "21,5", "farm": "13,9",
	"rock": "10,0", "hills": "6,2", "road": "14,8", "river": "20,7",
}


# The animals of the woods: a wood with its herds, each kind near by, a herd
# that runs, a dead deer cut up and packed, one of each lying dead, and a
# boar that gives warning.
func _run_wildlife() -> void:
	await _key(KEY_ENTER)
	await _key(KEY_ENTER)
	await _decline_guide()
	game.region_line("quiet")
	game.restock_line("post")
	await _key(KEY_X)
	await _key(KEY_1)
	await get_tree().create_timer(0.15).timeout
	await _stand_still()
	game.wild_line("at " + GROUNDS["oaks"])
	await _key(KEY_ENTER)
	await get_tree().create_timer(0.3).timeout
	var line: String = game.wildlife_line("")
	print("wood: ", line)
	if not line.contains("deer") or line.begins_with("deer 0"):
		return _fail("deer live in the oak wood: " + line)
	await _shot("wildlife_wood")
	for kind in ["deer 4 4", "rabbit 3 -3", "fox 1 3"]:
		if game.wildlife_line(kind) == "no room":
			return _fail("there is room for " + kind)
	await get_tree().create_timer(0.3).timeout
	await _shot("wildlife_near")
	for step in 3:
		await _key(KEY_RIGHT)
	await get_tree().create_timer(0.1).timeout
	line = game.wildlife_line("")
	print("fright: ", line)
	if line.contains("deer 1 run 0") or not RegEx.create_from_string("deer \\d+ run [1-9]").search(line):
		return _fail("the animals run from the looter: " + line)
	await _shot("wildlife_run")
	if game.wildlife_line("fell deer") == "no room":
		return _fail("a dead deer has room to lie")
	if not game.do_in_reach("Butcher"):
		return _fail("a dead deer in reach can be cut up")
	await get_tree().create_timer(0.3).timeout
	line = game.wildlife_line("")
	print("cut up: ", line)
	if not line.ends_with("dead 0"):
		return _fail("nothing is left of it: " + line)
	await _key(KEY_I)
	await _shot("wildlife_pack")
	await _key(KEY_I)
	for kind in ["rabbit", "fox", "boar", "deer", "wolf", "bear", "elk", "grouse", "duck", "sheep"]:
		if game.wildlife_line("fell " + kind) == "no room":
			return _fail("a dead %s has room to lie" % kind)
	await get_tree().create_timer(0.3).timeout
	line = game.wildlife_line("")
	print("dead: ", line)
	if not line.ends_with("dead 10"):
		return _fail("ten animals lie dead: " + line)
	await _shot("wildlife_dead")
	if game.wildlife_line("sheep 5 4") == "no room":
		return _fail("there is room for a flock")
	await _shot("wildlife_flock")
	if game.wildlife_line("boar 1 -6") == "no room":
		return _fail("there is room for a boar")
	# On their feet and coming nearer, nobody goes unnoticed.
	await _key(KEY_DOWN)
	await _key(KEY_LEFT)
	await get_tree().create_timer(0.3).timeout
	await _shot("wildlife_boar")
	await _finish()


# What prowls: the prints of an elk, a snare set and sprung by the morning,
# a bear that stands up, and wolves that keep off a fire by night.
func _run_prowlers() -> void:
	await _key(KEY_ENTER)
	await _key(KEY_ENTER)
	await _decline_guide()
	game.region_line("quiet")
	game.restock_line("post")
	await _key(KEY_X)
	await _key(KEY_1)
	await get_tree().create_timer(0.15).timeout
	await _stand_still()
	game.wild_line("at " + GROUNDS["pines"])
	await _key(KEY_ENTER)
	await get_tree().create_timer(0.3).timeout
	if game.wildlife_line("print elk") == "no room":
		return _fail("there are elk tracks in the pinewood")
	game.bushcraft_line("snare")
	await get_tree().create_timer(0.3).timeout
	await _key(KEY_KP_5)
	await _shot("prowlers_tracks")
	if not game.do_make("Set a snare here"):
		return _fail("a snare can be set")
	await _work_done("a snare")
	await _shot("prowlers_snare")
	if game.wildlife_line("elk 2 4") == "no room" or game.wildlife_line("grouse 3 -3") == "no room":
		return _fail("there is room for elk and grouse")
	await get_tree().create_timer(0.3).timeout
	await _shot("prowlers_elk")
	if game.wildlife_line("bear 1 5") == "no room":
		return _fail("there is room for a bear")
	for n in 3:
		await _key(KEY_KP_5)
	await get_tree().create_timer(0.3).timeout
	await _shot("prowlers_bear")
	game.deep_line("bear", true)
	game.bushcraft_line("night")
	game.bushcraft_line("fire")
	if game.wildlife_line("wolf 3 6") == "no room":
		return _fail("there is room for wolves")
	for n in 12:
		await _key(KEY_KP_5)
	await get_tree().create_timer(0.3).timeout
	print("by the fire: ", game.wildlife_line(""), " / ", game.state_line())
	await _shot("prowlers_wolves")
	await _finish()


# What flies and falls over the open country by day and by night, and the
# sounds of the ground.
func _run_airs() -> void:
	await _key(KEY_ENTER)
	await _key(KEY_ENTER)
	await _decline_guide()
	game.region_line("quiet")
	game.restock_line("post")
	await _key(KEY_X)
	await _key(KEY_1)
	await get_tree().create_timer(0.15).timeout
	await _stand_still()
	var beds := {"marsh": "amb_marsh_day", "rock": "amb_heights", "farm": "amb_farm", "hills": "amb_", "oaks": "amb_wood_day"}
	var seen := ""
	for ground in beds:
		game.wild_line("at " + GROUNDS[ground])
		await _key(KEY_ENTER)
		await get_tree().create_timer(0.3).timeout
		_alone()
		game.airs_line("birds")
		await get_tree().create_timer(2.6).timeout
		var line: String = game.airs_line("")
		print(ground, ": ", line)
		seen += line + "\n"
		if line.contains("birds 0"):
			return _fail("birds cross the sky: " + line)
		if not line.contains(beds[ground]) and not line.contains("amb_water"):
			return _fail("the ground has its own sound: " + line)
		await _shot("airs_" + ground)
		if ground != "oaks":
			await _up_to_the_map()
	game.bushcraft_line("night")
	await _key(KEY_KP_5)
	await get_tree().create_timer(1.0).timeout
	var dark: String = game.airs_line("")
	print("by night: ", dark)
	if not dark.contains("birds 0") or not dark.contains("butterflies 0"):
		return _fail("they sleep at night: " + dark)
	seen += dark
	await _shot("airs_night")
	# By a fire: moths round it, something that looks at it, and an owl.
	game.bushcraft_line("fire")
	await _key(KEY_KP_5)
	for kind in ["fox", "deer", "fox"]:
		game.wildlife_line("watch " + kind)
	game.airs_line("birds")
	await get_tree().create_timer(2.6).timeout
	var late: String = game.airs_line("")
	print("by the fire: ", late, " / ", game.wildlife_line(""))
	await _shot("airs_fire")
	if not late.contains("smoke 1"):
		return _fail("a fire smokes: " + late)
	if not late.contains("moths 1") or not late.contains("owls 1") or not late.contains("birds 0") or late.contains("eyes 0"):
		return _fail("moths, eyes and an owl by night: " + late)
	# A clear morning by a new fire.
	game.bushcraft_line("morning")
	game.road_line("clear")
	game.bushcraft_line("fire")
	await _key(KEY_KP_5)
	await get_tree().create_timer(0.6).timeout
	var early: String = game.airs_line("")
	print("in the morning: ", early)
	await _shot("airs_dew")
	if early.contains("dew 0") or not dark.contains("dew 0"):
		return _fail("the grass is wet in the morning: " + early)
	if not RegEx.create_from_string("leaves [1-9]").search(seen):
		return _fail("leaves come down in the oakwood: " + seen)
	if not RegEx.create_from_string("fireflies [1-9]").search(seen):
		return _fail("fireflies light up by night: " + seen)
	await _finish()


# The sky over the open country: early morning, noon, wind, rain and dusk,
# each of which has to change the picture of the same ground.
func _run_sky() -> void:
	await _key(KEY_ENTER)
	await _key(KEY_ENTER)
	await _decline_guide()
	game.region_line("quiet")
	game.restock_line("post")
	await _key(KEY_X)
	await _key(KEY_1)
	await get_tree().create_timer(0.15).timeout
	await _stand_still()
	for home in ["fisher", "farm"]:
		game.home_line(home)
		await _key(KEY_ENTER)
		await get_tree().create_timer(0.3).timeout
		_alone()
		var seen := {}
		for sky in [["morning", "clear"], ["noon", "clear"], ["noon", "wind"], ["noon", "rain"], ["dusk", "clear"]]:
			game.road_line(sky[1])
			game.home_line(sky[0])
			game.home_line("door")
			await _key(KEY_KP_5)
			await get_tree().create_timer(0.5).timeout
			var line: String = game.sky_line()
			print(home, " ", sky, ": ", line)
			if seen.has(line) or line == "none":
				return _fail("the sky changes with the hour and the weather: " + line)
			seen[line] = true
			await _shot("sky_%s_%s_%s" % [home, sky[0], sky[1]])
		game.road_line("clear")
		if home == "fisher":
			await _up_to_the_map()
	await _finish()


# The households of the open country: each is walked to, seen by day and at
# dusk, and talked to; at one the looter trades, works, brings what is
# wanted and stays the night.
func _run_homes() -> void:
	await _key(KEY_ENTER)
	await _key(KEY_ENTER)
	await _decline_guide()
	game.region_line("quiet")
	game.restock_line("post")
	await _key(KEY_X)
	await _key(KEY_1)
	await get_tree().create_timer(0.15).timeout
	await _stand_still()
	for home in ["farm", "trapper", "fisher", "shieling", "bees", "peat"]:
		game.home_line(home)
		await get_tree().create_timer(0.2).timeout
		if home == "farm":
			await _shot("homes_map")
		await _key(KEY_ENTER)
		await get_tree().create_timer(0.3).timeout
		_alone()
		game.home_line("morning")
		game.home_line("door")
		await get_tree().create_timer(0.4).timeout
		await _shot("homes_" + home)
		if not game.do_in_reach("Talk"):
			return _fail("somebody is at home: " + home)
		await get_tree().create_timer(0.3).timeout
		if game.screen_line() != "dialogue":
			return _fail("they answer: " + game.screen_line())
		await _shot("homes_talk_" + home)
		if home == "farm":
			await _home_deals()
		if game.screen_line() == "dialogue":
			await _key(KEY_ESCAPE)
		game.home_line("dusk")
		await get_tree().create_timer(0.4).timeout
		await _shot("homes_dusk_" + home)
		if home != "peat":
			await _up_to_the_map()
	print(game.home_line(""))
	await _key(KEY_M)
	await get_tree().create_timer(0.3).timeout
	await _shot("homes_ground_map")
	await _finish()


# Trade, a day's work, what they need, and a bed for the night.
func _home_deals() -> void:
	print("farm: ", game.dialogue_line())
	game.home_line("goods")
	await _say("anything you need")
	await _say("What have you got")
	await _shot("homes_trade")
	await _say("I'll take")
	await _say("Skins and feathers")
	await _say("That's all")
	await _say("What's out there")
	await _shot("homes_news")
	await _say("I've brought you")
	await _say("wants doing")
	await _shot("homes_worked")
	if not game.do_in_reach("Talk"):
		return _fail("they can be spoken to after the work")
	await get_tree().create_timer(0.3).timeout
	await _say("sleep here tonight")
	await _shot("homes_slept")
	print(game.home_line(""))
	if not game.home_line("").contains("Farm known true been true visits 1 friend true"):
		return _fail("they are friends now: " + game.home_line(""))


# The small places of the open country, each on its own ground, one gone
# over, one drunk from and one slept in.
func _run_spots() -> void:
	await _key(KEY_ENTER)
	await _key(KEY_ENTER)
	await _decline_guide()
	game.region_line("quiet")
	game.restock_line("post")
	await _key(KEY_X)
	await _key(KEY_1)
	await get_tree().create_timer(0.15).timeout
	await _stand_still()
	var places := {
		"oaks": ["beetree", "hollowoak", "charcoal"], "pines": ["den", "hide", "oldcamp", "windfall", "pitfall"],
		"marsh": ["offerings", "cart", "weir"], "hills": ["bothy", "fold", "spring"],
		"rock": ["overhang", "eyrie"], "farm": ["haystack", "shrine", "boundary", "scarecrow", "plough"],
		"river": ["boat", "peat", "landing"],
	}
	for ground in places:
		game.wild_line("at " + GROUNDS[ground])
		await _key(KEY_ENTER)
		await get_tree().create_timer(0.3).timeout
		_alone()
		print(ground, ": ", game.spots_line(""))
		if game.spots_line("") == "":
			return _fail("something stands on this ground: " + ground)
		for place in places[ground]:
			if game.spots_line(place) == "no room":
				return _fail("there is room for " + place)
			await _key(KEY_KP_5)
			await get_tree().create_timer(0.2).timeout
			await _shot("spots_" + place)
			if place in ["bothy", "oldcamp", "beetree", "scarecrow"] and not game.do_in_reach("Go over"):
				return _fail("it can be gone over: " + place)
			if place == "spring":
				game.bushcraft_line("thirst")
			if place == "spring" and not game.do_in_reach("Drink from"):
				return _fail("a spring can be drunk from")
			await get_tree().create_timer(0.1).timeout
		if ground == "river":
			game.bushcraft_line("swim")
			await _shot("spots_river")
			if not game.do_in_reach("Swim over"):
				return _fail("a river can be swum")
			await _work_done("swim")
			await _shot("spots_swum")
		if ground == "farm":
			await _shot("spots_strips")
			game.bushcraft_line("greens")
			if not game.do_in_reach("Pull up"):
				return _fail("greens come out of the field")
			await _work_done("greens")
			await _shot("spots_greens")
		if ground == "hills":
			await _shot("spots_found")
			await _key(KEY_M)
			await get_tree().create_timer(0.3).timeout
			await _shot("spots_map")
			await _key(KEY_M)
		await _up_to_the_map()
		if ground == "hills":
			await _click(459, 300) # The hexagon they stand on, with what it holds.
			await _shot("spots_country")
	await _finish()


# Waits until the work in hand is done.
func _work_done(what: String) -> void:
	for n in 1500:
		if not game.making_line().contains("working: true"):
			return
		await get_tree().process_frame
	_fail("the work comes to an end: " + what)


# Living out in the open country: berries, dead wood, a trunk cut up, a
# fire, a fish caught and smoked over it, a lean-to, and a night under it.
func _run_bushcraft() -> void:
	await _key(KEY_ENTER)
	await _key(KEY_ENTER)
	await _decline_guide()
	game.region_line("quiet")
	game.restock_line("post")
	await _key(KEY_X)
	await _key(KEY_1)
	await get_tree().create_timer(0.15).timeout
	await _stand_still()
	game.wild_line("at " + GROUNDS["pines"])
	await _key(KEY_ENTER)
	await get_tree().create_timer(0.3).timeout
	var line: String = game.bushcraft_line("berry")
	await _shot("bushcraft_berries")
	if not game.do_in_reach("Pick "):
		return _fail("berries are picked beside the bush")
	await _work_done("berries")
	line = game.bushcraft_line("")
	print("picked: ", line)
	if line.contains("berries 0"):
		return _fail("there are berries in the pack: " + line)
	game.bushcraft_line("twigs")
	if not game.do_in_reach("Pick up dead wood"):
		return _fail("dead wood is picked up")
	await _work_done("twigs")
	if not game.bushcraft_line("").contains("wood 1 "):
		return _fail("there is wood in the pack: " + game.bushcraft_line(""))
	game.bushcraft_line("log")
	if not game.hand_item("handaxe", 1):
		return _fail("a handaxe can be handed over")
	await _shot("bushcraft_log")
	if not game.do_in_reach("Cut firewood"):
		return _fail("a trunk is cut up")
	await _work_done("a trunk")
	line = game.bushcraft_line("")
	print("wood: ", line)
	if line.contains("wood 1 "):
		return _fail("there is more wood in the pack: " + line)
	# Up a pine for a look round, as often as the branches ask for.
	game.bushcraft_line("tree")
	await _shot("bushcraft_a_tree")
	var told := ""
	for n in 6:
		if not game.do_in_reach("Climb it"):
			return _fail("a pine can be climbed")
		await _work_done("climbing")
		told = game.log_markup()
		if told.contains("You make out"):
			break
	print("from the top: ", told.right(400))
	if not told.contains("You make out"):
		return _fail("the ground is seen from the top of a pine")
	await _shot("bushcraft_from_the_top")
	await _key(KEY_M)
	await _shot("bushcraft_from_the_top_map")
	await _key(KEY_M)
	game.bushcraft_line("wood 8")
	await _key(KEY_B)
	await _shot("bushcraft_making")
	await _key(KEY_ESCAPE)
	if not game.do_make("Build a fire here"):
		return _fail("a fire can be built")
	await _work_done("a fire")
	line = game.bushcraft_line("fish 2")
	if not line.contains("fires 1 of 1"):
		return _fail("the fire burns: " + line)
	if not game.do_in_reach("Smoke what is raw"):
		return _fail("fish are smoked over it")
	await _work_done("smoking")
	line = game.bushcraft_line("")
	print("smoked: ", line)
	if not line.contains("fish 0"):
		return _fail("nothing raw is left: " + line)
	await _key(KEY_I)
	await _shot("bushcraft_pack")
	await _key(KEY_I)
	if not game.do_make("Put up a lean-to"):
		return _fail("a lean-to can be put up")
	await _work_done("a lean-to")
	line = game.bushcraft_line("fire")
	if not line.contains("lean-tos 1"):
		return _fail("the lean-to stands: " + line)
	await _shot("bushcraft_camp")
	game.bushcraft_line("night")
	game.bushcraft_line("fire")
	await _shot("bushcraft_night")
	await _key(KEY_M)
	await _shot("bushcraft_map")
	await _key(KEY_M)
	if not game.do_in_reach("Sleep till dawn under"):
		return _fail("the lean-to can be slept under")
	await get_tree().create_timer(0.3).timeout
	line = game.bushcraft_line("")
	print("morning: ", line)
	if not line.contains("night false"):
		return _fail("it is morning: " + line)
	await _shot("bushcraft_morning")
	game.bushcraft_line("cold")
	game.bushcraft_line("water")
	game.bushcraft_line("rod")
	await _shot("bushcraft_water")
	if not game.do_in_reach("Fish here"):
		return _fail("a rod and water make a fisher")
	await _snap("bushcraft_fishing")
	await _work_done("fishing")
	print("fished: ", game.bushcraft_line(""))
	await _finish()


# A burial field in its hexagon: its trailhead, its surroundings, off it over
# the edge and back onto it, and up to the map from the moor round it.
func _run_surroundings() -> void:
	await _key(KEY_ENTER)
	await _key(KEY_ENTER)
	await _decline_guide()
	game.region_line("quiet")
	game.restock_line("post")
	if not game.do_in_reach("Take the trail"):
		return _fail("the trail leads to the first field")
	await get_tree().create_timer(0.3).timeout
	var field: String = game.field_line()
	var line: String = game.wild_line("")
	print("field: ", line, " / ", field)
	if line.begins_with("ground -1") or not field.contains("level 508x388"):
		return _fail("the field lies in its hexagon: " + line + " / " + field)
	if not game.hints_line("").contains("boards 0 ") or game.do_in_reach("Take the trail"):
		return _fail("neither travel post nor boards remain on the first field")
	await _shot("surroundings_trailhead")
	await _key(KEY_M)
	await _shot("surroundings_map")
	await _key(KEY_M)
	await _key(KEY_LESS)
	if not game.region_line("").contains("map open") or not game.country_line().contains("abroad true"):
		return _fail("the shortcut returns to the country map from among the mounds")
	await _key(KEY_TAB)
	await _key(KEY_ENTER)
	if game.region_line("").contains("map open") or game.wild_line("") != line:
		return _fail("the same field can be entered again at its trailhead")
	await get_tree().create_timer(0.3).timeout
	await _click(640, 360, MOUSE_BUTTON_RIGHT)
	await _choose("Back to the map of the country")
	if not game.region_line("").contains("map open") or not game.country_line().contains("abroad true"):
		return _fail("the looter's context menu also goes to the country map")
	await _key(KEY_TAB)
	await _key(KEY_ENTER)
	if game.region_line("").contains("map open") or game.wild_line("") != line:
		return _fail("repeated visits keep the same field")
	var home := line.get_slice(" at ", 0)
	# Walk down from the upper crypt, then take the same stair back up.
	var stair: Vector2i = game.stand_by_maze_stair()
	if stair.x < 0 or not game.state_line().contains(" at 1,"):
		return _fail("the first field needs a stair down from a cairn")
	if not game.has_light():
		await _key(KEY_L)
	await _walk_to(stair, 4)
	if not game.state_line().contains(" at 2,") or _here() != stair:
		return _fail("the lower landing should be directly below the stair")
	if not game.has_light() or game.qa_cairn_disturbance() < 0 or game.district_line(0) != "no district":
		return _fail("the lit lower chamber should belong to the cairn")
	await _shot("lower_cairn")
	await _key(KEY_LESS)
	if not game.state_line().contains(" at 1,") or _here() != stair or game.qa_cairn_disturbance() < 0:
		return _fail("climbing back should return to the same stair in the upper crypt")
	if not game.stand_by_lower_bridge() or not game.has_light() or game.qa_cairn_disturbance() < 0:
		return _fail("torchlight should reveal a lower cairn bridge and the chasm beside it")
	await _shot("lower_cairn_bridge")
	game.wild_line("north")
	if not game.state_line().contains(" at 0,") or game.qa_cairn_disturbance() != -1:
		return _fail("the north edge should be back on the surface")
	await get_tree().create_timer(0.3).timeout
	await _shot("surroundings_edge")
	await _key(KEY_UP)
	await get_tree().create_timer(0.3).timeout
	line = game.wild_line("")
	print("off it: ", line)
	if line.get_slice(" at ", 0) == home or line.begins_with("ground -1"):
		return _fail("over the edge lies the next hexagon: " + line)
	await _shot("surroundings_next")
	await _key(KEY_DOWN)
	await get_tree().create_timer(0.3).timeout
	line = game.wild_line("")
	print("back: ", line)
	if line.get_slice(" at ", 0) != home or game.field_line().get_slice("mounds ", 1) != field.get_slice("mounds ", 1):
		return _fail("and back lies the field, as it was: " + line)
	await _key(KEY_LESS)
	await get_tree().create_timer(0.3).timeout
	if not game.region_line("").contains("map open"):
		return _fail("from the moor round it < goes up to the map: " + game.region_line(""))
	await _shot("surroundings_up")
	await _finish()


# The four lone tombs on the map and on their ground, a plant picked where
# it stands, and herbs looked for from the map.
func _run_wayside() -> void:
	await _key(KEY_ENTER)
	await _key(KEY_ENTER)
	await _decline_guide()
	game.region_line("quiet")
	game.restock_line("post")
	await _key(KEY_X)
	await _key(KEY_1)
	await _key(KEY_UP)
	await _key(KEY_ENTER)
	await get_tree().create_timer(0.15).timeout
	await _stand_still()
	var line := ""
	for n in 4:
		line = game.wayside_line("tomb %d" % n)
		# Another may come in sight on the way there.
		if int(line.get_slice("tombs ", 1)) < n + 1:
			return _fail("tomb %d is seen and marked: %s" % [n, line])
		await _shot("wayside_tomb_%d" % n)
		await _key(KEY_ENTER)
		game.wild_line("mound")
		await get_tree().create_timer(0.3).timeout
		line = game.wild_line("")
		print("tomb %d: %s" % [n, line])
		if line.begins_with("ground -1") or not line.contains("cairns 1"):
			return _fail("one barrow stands there: " + line)
		await _shot("wayside_ground_%d" % n)
		await _key(KEY_M)
		await _shot("wayside_ground_%d_map" % n)
		await _key(KEY_M)
		await _up_to_the_map()
	# From far off, with all four marked.
	await _key(KEY_M)
	await get_tree().create_timer(0.6).timeout
	await _shot("wayside_whole_map")
	await _key(KEY_M)
	for key in ["oaks", "pines", "marsh", "meadow", "hills"]:
		game.wayside_line("herbs " + key)
		await _key(KEY_ENTER)
		# No boar while the herbs are looked at.
		game.deep_line("boar", true)
		line = game.wayside_line("plant")
		await get_tree().create_timer(0.3).timeout
		print("%s: %s" % [key, line])
		if line.contains("plants 0"):
			return _fail("something grows in the " + key)
		await _shot("wayside_" + key)
		await _key(KEY_M)
		await _shot("wayside_%s_map" % key)
		await _key(KEY_M)
		if key == "oaks":
			var turn := _turn()
			if not game.do_in_reach("Gather"):
				return _fail("a plant can be gathered")
			if _turn() != turn + 10 or not game.wayside_line("").contains("picked 1"):
				return _fail("and is gone then: " + game.wayside_line(""))
			await _shot("wayside_picked")
		await _up_to_the_map()
	# The oaks were picked, the hills were not.
	var turn := _turn()
	await _shot("wayside_herbs_button")
	await _key(KEY_G)
	line = game.wayside_line("")
	print("looked for: ", line)
	if _turn() != turn + 720 or not line.contains("foraged 1"):
		return _fail("two hours go by over it: " + line)
	await _key(KEY_G)
	if _turn() != turn + 720:
		return _fail("and once only")
	await _shot("wayside_foraged")
	await _finish()


## The stone circle and the ruined tower: on the map, on the ground, and
## what can be done at each of them.
func _run_landmarks() -> void:
	await _key(KEY_ENTER)
	await _key(KEY_ENTER)
	await _decline_guide()
	game.region_line("quiet")
	game.restock_line("post")
	await _key(KEY_X)
	await _key(KEY_1)
	await _key(KEY_UP)
	await _key(KEY_ENTER)
	await get_tree().create_timer(0.15).timeout
	await _stand_still()
	var line: String = game.landmark_line("stones")
	print("stones: ", line)
	if line.contains("known 0"):
		return _fail("the stones are marked: " + line)
	await _shot("landmarks_stones")
	await _key(KEY_ENTER)
	line = game.landmark_line("king")
	await get_tree().create_timer(0.3).timeout
	if not line.begins_with("here Some(Stones)"):
		return _fail("the stones stand there: " + line)
	await _shot("landmarks_ring")
	await _key(KEY_M)
	await _shot("landmarks_whole_ground")
	await _key(KEY_PLUS)
	await _key(KEY_PLUS)
	await _key(KEY_PLUS)
	await _shot("landmarks_ring_close")
	await _key(KEY_M)
	var turn := _turn()
	if not game.do_in_reach("Count the stones"):
		return _fail("they can be counted")
	if _turn() != turn + 30 or not game.landmark_line("").contains("been 1"):
		return _fail("which takes a while: " + game.landmark_line(""))
	await _shot("landmarks_counted")
	if not game.do_in_reach("Lay a coin"):
		return _fail("silver can be laid down")
	line = game.landmark_line("odd")
	await get_tree().create_timer(0.3).timeout
	if not line.contains("marked true"):
		return _fail("and shows the odd one: " + line)
	await _shot("landmarks_odd")
	await _key(KEY_M)
	await _shot("landmarks_ring_map")
	await _key(KEY_M)
	await _up_to_the_map()

	line = game.landmark_line("tower")
	print("tower: ", line)
	if not line.contains("known 2"):
		return _fail("the tower is marked: " + line)
	await _shot("landmarks_tower")
	await _key(KEY_ENTER)
	line = game.landmark_line("stair")
	await get_tree().create_timer(0.3).timeout
	if not line.begins_with("here Some(Tower)"):
		return _fail("the tower stands there: " + line)
	await _shot("landmarks_stair")
	turn = _turn()
	if not game.do_in_reach("Climb") or _turn() != turn + 20:
		return _fail("it can be climbed")
	await _shot("landmarks_climbed")
	game.landmark_line("hearth")
	if not game.do_in_reach("Look over"):
		return _fail("the hearth can be looked over")
	await _shot("landmarks_hearth")
	await _key(KEY_M)
	await _key(KEY_PLUS)
	await _key(KEY_PLUS)
	await _key(KEY_PLUS)
	await _shot("landmarks_tower_map")
	await _key(KEY_M)
	turn = _turn()
	if not game.do_in_reach("Sleep till dawn"):
		return _fail("it is a place for the night")
	if _turn() < turn + 1000:
		return _fail("the night goes by, or a part of it")
	await _shot("landmarks_slept")
	game.landmark_line("night")
	line = game.landmark_line("crew")
	await get_tree().create_timer(0.4).timeout
	if not line.contains("fire true"):
		return _fail("somebody sits at the fire: " + line)
	await _shot("landmarks_guests")
	await _finish()


## The five sunk tombs: every floor from its stair and from the ledge, a
## bridge crept over under the blades, a stone let go, a fall to the bottom,
## and a grave that nothing marks.
func _run_sunk() -> void:
	await _key(KEY_ENTER)
	await _key(KEY_ENTER)
	await _decline_guide()
	game.region_line("quiet")
	game.restock_line("post")
	game.sunk_line("unmarked")
	game.sunk_line("notice")
	await get_tree().create_timer(0.3).timeout
	var line: String = game.sunk_line("")
	if line.contains(" unmarked 0") or not line.ends_with("found 1"):
		return _fail("a grave with no mound is noticed: " + line)
	await _shot("sunk_unmarked")
	await _up_to_the_map()
	var floors := [2, 3, 3, 3, 4]
	for n in 5:
		game.wayside_line("tomb %d" % (n + 4))
		await get_tree().create_timer(0.2).timeout
		await _shot("sunk_%d_map" % n)
		await _key(KEY_ENTER)
		line = game.sunk_line("")
		if not line.begins_with("sunk Some("):
			return _fail("tomb %d is there: %s" % [n, line])
		game.wild_line("mound")
		await get_tree().create_timer(0.3).timeout
		await _shot("sunk_%d_ground" % n)
		for k in floors[n]:
			line = game.sunk_line("floor %d" % k)
			if not line.contains("level %d " % (k + 2)) or not line.contains("StairsUp"):
				return _fail("tomb %d has floor %d: %s" % [n, k, line])
			line = game.sunk_line("ledge %d" % k)
			await _key(KEY_KP_5)
			await get_tree().create_timer(0.3).timeout
			await _shot("sunk_%d_floor_%d" % [n, k])
		if n == 2:
			line = game.sunk_line("plate 0")
			var way := KEY_RIGHT
			await _key(way)
			await get_tree().create_timer(0.3).timeout
			line = game.sunk_line("")
			print("the plate: " + line)
			await _shot("sunk_stone")
			for i in 6:
				if not game.sunk_line("").contains("rolling 1"):
					break
				await _key(way)
				await get_tree().create_timer(0.2).timeout
				await _shot("sunk_stone_%d" % i)
		game.sunk_line("bottom %d" % floors[n])
		await _key(KEY_KP_5)
		await get_tree().create_timer(0.3).timeout
		await _shot("sunk_%d_bottom" % n)
		game.wild_line("mound")
		game.wild_line("rest")
		await _up_to_the_map()
	await _finish()


## The twelve kept houses: each on the map and on its ground, its last
## chamber, and what comes of lifting what is kept there.
func _run_delves() -> void:
	await _key(KEY_ENTER)
	await _key(KEY_ENTER)
	await _decline_guide()
	game.region_line("quiet")
	game.restock_line("post")
	await _key(KEY_X)
	await _key(KEY_1)
	await _key(KEY_UP)
	await _key(KEY_ENTER)
	await get_tree().create_timer(0.15).timeout
	await _stand_still()
	var line := ""
	for n in 12:
		line = game.delve_line("house %d" % n)
		if line.contains("known 0"):
			return _fail("house %d is seen and marked: %s" % [n, line])
		await _shot("delves_%02d_map" % n)
		await _key(KEY_ENTER)
		line = game.delve_line("")
		if not line.begins_with("here Some("):
			return _fail("house %d is there: %s" % [n, line])
		game.wild_line("mound")
		await get_tree().create_timer(0.3).timeout
		await _shot("delves_%02d_ground" % n)
		line = game.delve_line("below")
		if not line.ends_with("level 2"):
			return _fail("house %d has a maze: %s" % [n, line])
		await get_tree().create_timer(0.3).timeout
		await _shot("delves_%02d_stair" % n)
		game.delve_line("heart")
		await get_tree().create_timer(0.3).timeout
		await _shot("delves_%02d_heart" % n)
		line = game.delve_line("lift")
		await get_tree().create_timer(0.3).timeout
		print("house %d: %s" % [n, line])
		if not line.contains("lifted true") or not line.contains("sleepers 0"):
			return _fail("house %d is robbed: %s" % [n, line])
		await _shot("delves_%02d_lifted" % n)
		game.delve_line("out")
		await _up_to_the_map()
	game.delve_line("all")
	await _key(KEY_M)
	await get_tree().create_timer(0.6).timeout
	await _shot("delves_whole_map")
	line = game.region_line("")
	if not line.contains("houses 12"):
		return _fail("all twelve are marked: " + line)
	await _finish()


func _turn() -> int:
	return int(game.state_line().get_slice(" turn ", 1).get_slice(" ", 0))


func _up_to_the_map() -> void:
	await _key(KEY_LESS)
	await get_tree().create_timer(0.3).timeout
	if not game.region_line("").contains("map open") or not game.wild_line("").begins_with("ground -1"):
		_fail("< goes back to the map of the country: " + game.wild_line(""))


# Out into the country by the map: a stretch at a time, everything that can
# be met there, a night in the open, the menu and back, and home.
func _run_country() -> void:
	await _key(KEY_ENTER)
	await _key(KEY_ENTER)
	await _decline_guide()
	game.region_line("quiet")
	game.restock_line("post")
	await _key(KEY_X)
	await _key(KEY_1)
	await _shot("country_signpost")
	if not game.region_line("").contains("map open known 1 of 12"):
		return _fail("the signpost opens the map: " + game.region_line(""))
	await _key(KEY_M)
	if game.region_line("").contains("map open"):
		return _fail("M folds the map up again in camp")
	await _key(KEY_X)
	await _key(KEY_1)
	# The hexagon above the first field is open moor.
	await _key(KEY_UP)
	await _key(KEY_ENTER)
	await get_tree().create_timer(0.15).timeout
	await _shot("country_on_foot")
	await _stand_still()
	var line: String = game.country_line()
	print("out: ", line)
	if not line.contains("abroad true") or not game.region_line("").contains("chosen hexagon 11,4"):
		return _fail("the looter stands on the hexagon they chose: " + line + " / " + game.region_line(""))
	await _shot("country_out_there")
	await _key(KEY_MINUS)
	await _key(KEY_MINUS)
	await _shot("country_whole")
	await _keys(KEY_EQUAL, 5)
	await _shot("country_close")
	await _keys(KEY_MINUS, 3)
	# Everything that can stand in the way, by day and by night.
	for n in [1, 2, 3, 4, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25]:
		game.region_line("meet %d" % n)
		await get_tree().create_timer(0.5).timeout
		if game.screen_line() != "dialogue" or not game.dialogue_line().contains("AnswerRoad(1)"):
			return _fail("what is met can be answered: " + game.dialogue_line())
		await _shot("country_met_%d" % n)
		await _key(KEY_ESCAPE)
		if game.screen_line() != "dialogue":
			return _fail("nobody walks away from it without an answer")
		await _key(KEY_1)
		if game.screen_line() == "dialogue" or not game.country_line().contains("met none"):
			return _fail("an answer settles it: " + game.country_line())
	await _shot("country_after")
	# A night in the open.
	await _key(KEY_R)
	await _shot("country_dawn")
	if not game.country_line().contains("abroad true"):
		return _fail("the looter wakes where they lay down: " + game.country_line())
	# To the menu and back, and they are still out there.
	line = game.country_line()
	await _key(KEY_ESCAPE)
	await _shot("country_menu")
	await _key(KEY_ENTER)
	await _shot("country_again")
	if game.country_line() != line or not game.region_line("").contains("map open"):
		return _fail("continued out in the country: " + game.country_line() + " / " + game.region_line(""))
	# The field in hand, and in among its mounds.
	game.region_line("quiet")
	await _key(KEY_TAB)
	await _walk_there()
	await _shot("country_the_field")
	if game.region_line("").contains("map open") or not game.silver_line().contains("camp false"):
		return _fail("the looter goes in among the mounds: " + game.country_line())
	# Leave from a mound, without walking back to the trailhead.
	var arrival := _here()
	game.hints_line("sealed")
	if _here() == arrival:
		return _fail("reach a sealed cairn away from the trail")
	await _shot("country_button")
	await _click(1158, 187)
	await _shot("country_homeward")
	if not game.region_line("").contains("map open") or not game.country_line().contains("abroad true"):
		return _fail("the field button returns to the country map: " + game.region_line(""))
	await _walk_there()
	await _shot("country_home")
	if not game.silver_line().contains("camp true"):
		return _fail("home by the gate: " + game.country_line())
	await _finish()


func _run_region() -> void:
	await _key(KEY_ENTER)
	await _key(KEY_ENTER)
	await _decline_guide()
	var line: String = game.region_line("")
	print("at the start: ", line)
	if not line.begins_with("here 0 ") or not line.contains("Cairn scatter, near ring") or not line.contains("known 1 walked 1 files 0 trail 720"):
		return _fail("a new looter has one field, a cairn scatter in the near ring: " + line)
	# Cross the awning and approach the diggers from the aisle.
	await _to_square(97, 65)
	await _key(KEY_UP)
	if not game.dialogue_line().contains("Business(Diggers)"):
		return _fail("the diggers greet the player at the table")
	await _key(KEY_1)
	await _shot("330_diggers_sell_the_way")
	print("rows: ", game.qa_rows())
	if not game.qa_pick("The way to another field"):
		return _fail("the old diggers sell the way to another field")
	await _shot("331_way_bought")
	line = game.region_line("")
	print("after the diggers: ", line)
	if not line.contains("known 2 walked 1") or _silver("purse") != 100:
		return _fail("twenty silver for the way to a second field: " + line)
	await _key(KEY_ESCAPE)
	# M in camp is the map of the country, but the ways start at the post.
	await _key(KEY_M)
	await _shot("332_map_from_the_camp")
	if not game.region_line("").contains("map open known 2 of 12"):
		return _fail("M in camp opens the map of the region: " + game.region_line(""))
	await _key(KEY_TAB)
	await _key(KEY_ENTER)
	if not game.region_line("").begins_with("here 0 ") or game.region_line("").contains("walking true"):
		return _fail("nobody sets out from the middle of the camp")
	await _key(KEY_ESCAPE)
	# Down to the gate. The signpost asks which field.
	await _to_signpost()
	await _key(KEY_X)
	await _shot("333_signpost_asks_which")
	line = game.region_line("")
	if not line.contains("map open"):
		return _fail("the signpost shows the map once two fields are known: " + line)
	var first: String = line.get_slice(" chosen ", 1)
	await _key(KEY_TAB)
	line = game.region_line("")
	if line.get_slice(" chosen ", 1) == first:
		return _fail("Tab chooses another field: " + line)
	# What the map says of ground nobody has walked is how it lies.
	print("chosen: ", line)
	if not line.contains("note Nobody you know has been there. ") or line.contains("will be new to you"):
		return _fail("the map tells how an unwalked field lies: " + line)
	await _shot("334_second_field_chosen")
	var before: String = game.field_line().get_slice("mounds ", 1)
	await _walk_there()
	await _shot("335_the_second_field")
	line = game.region_line("")
	print("walked: ", line, " / ", game.field_line())
	if not line.begins_with("here 1 ") or not line.contains("walked 2 files 1") or line.contains("map open"):
		return _fail("the looter stands in the second field, and the first is kept: " + line)
	if not game.silver_line().contains("camp false") or not game.field_line().contains("level 508x388"):
		return _fail("the looter stands on another cairn scatter: " + game.field_line())
	# A few steps into it, then home by its signpost.
	await _keys(KEY_DOWN, 3)
	await _keys(KEY_UP, 3)
	game.restock_line("post")
	if not game.do_in_reach("Take the trail"):
		return _fail("the field's signpost leads home")
	await get_tree().process_frame
	if not game.silver_line().contains("camp true"):
		return _fail("home from the second field")
	# Every way is told, and the map shows the whole country.
	for n in 10:
		game.region_line("learn")
	game.restock_line("post")
	await _key(KEY_X)
	await _key(KEY_1)
	await _shot("336_the_whole_country")
	line = game.region_line("")
	print("all known: ", line)
	if not line.contains("map open known 12 of 12"):
		return _fail("the map shows every field that is known: " + line)
	# The maze field of the middle ring is the ninth: seven on from here.
	await _keys(KEY_TAB, 7)
	await _shot("337_maze_field_chosen")
	await _walk_there()
	await _shot("338_the_maze_field")
	line = game.region_line("")
	print("walked far: ", line, " / ", game.field_line())
	if not line.begins_with("here 8 ") or not line.contains("Maze field, middle ring") or not line.contains("files 2 trail 2880"):
		return _fail("the middle ring's maze field, four times the walk: " + line)
	if not game.field_line().contains("level 508x388"):
		return _fail("a maze field lies in its hexagon: " + game.field_line())
	# Out to the menu and back in: the field in hand is the one saved.
	var stood: String = game.state_line()
	await _key(KEY_ESCAPE)
	await _key(KEY_ENTER)
	if game.state_line() != stood or not game.region_line("").begins_with("here 8 "):
		return _fail("continued in the field that was walked to: " + game.region_line(""))
	# And back to the first field, which is as it was left.
	game.restock_line("post")
	game.do_in_reach("Take the trail")
	await get_tree().process_frame
	game.restock_line("post")
	await _key(KEY_X)
	await _key(KEY_1)
	await _keys(KEY_TAB, 4)
	await _walk_there()
	await _shot("339_back_in_the_first_field")
	line = game.region_line("")
	print("back: ", line, " / ", game.field_line())
	if not line.begins_with("here 0 ") or not line.contains("files 3"):
		return _fail("back in the first field: " + line)
	if game.field_line().get_slice("mounds ", 1) != before:
		return _fail("the first field is as it was: " + game.field_line() + " / " + before)
	await _finish()

func _run_market() -> void:
	await _key(KEY_ENTER)
	await _key(KEY_ENTER)
	if not game.hand_item("grave figurine", 1) or not game.hand_item("ring", 1):
		return _fail("put both finds in the pack")
	game.camp_checkpoint(98, 67, 0, 0, false)
	var crowd: String = game.market_line()
	await _shot("01_market_road")
	await _key(KEY_KP_5)
	if crowd.is_empty() or crowd == game.market_line():
		return _fail("other burglars should walk as the turn passes")
	await _shot("02_passing_burglars")
	await _key(KEY_M)
	await _shot("03_camp_map")
	await _key(KEY_ESCAPE)
	for pair in [[88, "collector", "ring", "figurine"], [109, "goldsmith", "figurine", "ring"]]:
		var who: String = pair[1]
		game.camp_checkpoint(pair[0], 76, 0, 0, false)
		await _key(KEY_UP)
		if game.screen_line() != "dialogue":
			return _fail("the buyer should greet the looter " + who)
		await _key(KEY_1)
		if not game.trade_line("").contains("open " + who):
			return _fail("walk up to " + who)
		var purse := _silver("purse")
		if not game.trade_line("sell " + pair[2]).contains("sells 0") or game.market_line().is_empty():
			return _fail(who + " must explain the refusal")
		await _shot(who + "_refuses")
		var offer: String = game.trade_line("sell " + pair[3])
		if not offer.contains("sells 1") or offer.contains("selling 0 "):
			return _fail(who + " did not bid on the right find")
		await _shot(who + "_offer")
		await _key(KEY_ENTER)
		if _silver("purse") <= purse:
			return _fail(who + " did not pay")
		await _shot(who + "_buyback")
		if not game.trade_line("buy " + pair[3]).contains("buys 1"):
			return _fail("missing buyback at " + who)
		await _key(KEY_ENTER)
		await _key(KEY_ESCAPE)
	await _finish()

func _run_settlement() -> void:
	await _key(KEY_ENTER)
	await _key(KEY_ENTER)
	if game.camp_checkpoint(96, 84, 0, 0, false) != "00000":
		return _fail("first pitch")
	await _key(KEY_UP)
	await _shot("01_single_fly")
	await _key(KEY_KP_3)
	if not game.state_line().contains(",96,83 "):
		return _fail("the canvas blocks the diagonal")
	await _key(KEY_DOWN)
	if not game.state_line().contains(",96,84 "):
		return _fail("walk back through the same flap")
	game.camp_checkpoint(91, 92, 0, 0, false)
	await _key(KEY_UP)
	await _shot("02_paired_tent")
	game.camp_checkpoint(99, 56, 0, 0, false)
	await _key(KEY_UP)
	await _shot("03_crew_tent")
	if game.camp_checkpoint(98, 67, 0, 1, false) != "10000":
		return _fail("a floor after one dawn")
	await _keys(KEY_MINUS, 4)
	await _shot("04_boards")
	if game.camp_checkpoint(98, 67, 0, 2, false) != "20000":
		return _fail("no roof before funding")
	await _shot("05_frame")
	if game.camp_checkpoint(109, 70, 2000, 1, false) != "22000":
		return _fail("smithy after the first funded dawn")
	await _shot("06_smithy")
	if game.camp_checkpoint(98, 67, 2000, 1, false) != "32000":
		return _fail("shingles after the second funded dawn")
	await _shot("07_shingles")
	if game.camp_checkpoint(76, 68, 10000, 1, false) != "32211":
		return _fail("infirmary first")
	await _shot("08_infirmary")
	if game.camp_checkpoint(84, 71, 10000, 1, false) != "32221":
		return _fail("trading lane second")
	await _shot("09_shop")
	if game.camp_checkpoint(85, 59, 10000, 1, false) != "32222":
		return _fail("the bunkhouses are last")
	await _shot("10_bunkhouses")
	await _keys(KEY_EQUAL, 4)
	game.camp_checkpoint(98, 64, 10000, 0, true)
	await _shot("11_supper")
	game.camp_checkpoint(99, 63, 10000, 0, false)
	await _key(KEY_RIGHT)
	if not game.dialogue_line().contains("Business(Keeper)"):
		return _fail("a seat at the dice table should open a conversation")
	await _key(KEY_1)
	if not game.silver_line().contains("dealing true"):
		return _fail("the dice table reaches Bruna")
	await _key(KEY_ESCAPE)
	game.camp_checkpoint(89, 84, 10000, 0, false)
	await _shot("12_home")
	await _finish()

func _on_road(code: Key, count: int) -> void:
	for step in count:
		await _key(code)
		if game.dialogue_line().contains("Walker("):
			var stood: String = game.state_line()
			await _key(KEY_ESCAPE)
			if game.screen_line() != "none" or game.state_line() != stood:
				return _fail("leaving a passer should take no time and no step")

## Through the camp to a square of it, round whoever is in the way.
func _to_square(x: int, y: int) -> void:
	for step in 600:
		if _here() == Vector2i(x, y):
			return
		if game.screen_line() != "none":
			await _key(KEY_ESCAPE)
		elif not game.qa_busy() and not game.qa_go(x, y):
			await _key(KEY_KP_5)
		await get_tree().process_frame
	_fail("no way through the camp to %d,%d: %s" % [x, y, game.state_line()])

func _to_signpost() -> void:
	await _to_square(111, 96)

func _run_camp() -> void:
	await _key(KEY_ENTER)
	# The thief is first on the list, and wakes by their tent.
	await _key(KEY_ENTER)
	await _shot("80_camp_at_dawn")
	if _silver("purse") != 300 or not game.silver_line().contains("camp true"):
		return _fail("a thief wakes in camp with 30 silver")
	# The map of the camp names its tents and buildings.
	await _key(KEY_M)
	await _shot("80a_camp_map")
	await _key(KEY_ESCAPE)
	await _to_square(98, 73)
	await _shot("81_camp_middle")
	await _to_square(109, 68)
	# Walking into the smith is talking to him.
	await _key(KEY_UP)
	if not game.dialogue_line().contains("Business(Smith)"):
		return _fail("the smith greets the player")
	await _key(KEY_1)
	await _shot("82_smith_counter")
	if not game.trade_line("").contains("open smith"):
		return _fail("the smith's counter is open: " + game.trade_line(""))
	# The pickaxe onto the counter, and the deal struck with Enter.
	var counter: String = game.trade_line("buy pickaxe")
	print("counter: ", counter)
	if not counter.contains("buys 1") or counter.contains("buying 0"):
		return _fail("the pickaxe is on the counter: " + counter)
	await _shot("83_pickaxe_on_the_counter")
	await _key(KEY_ENTER)
	await _shot("84_pickaxe_bought")
	var after_smith := _silver("purse")
	if after_smith >= 300 or after_smith < 20:
		return _fail("the pickaxe was paid for")
	# Tab goes to his other dealings, the list.
	await _key(KEY_TAB)
	if not game.trade_line("").contains("open none list true"):
		return _fail("Tab shows the smith's list: " + game.trade_line(""))
	await _shot("84a_smith_list")
	await _key(KEY_ESCAPE)
	await _key(KEY_I)
	await _shot("85_pickaxe_in_the_pack")
	await _key(KEY_I)
	# Back down to the gate and out by the signpost.
	await _to_signpost()
	await _key(KEY_X)
	await _shot("86_the_field")
	if not game.silver_line().contains("camp false"):
		return _fail("the trail leads to the barrows")
	# A sword lies in the grass two steps off.
	await _key(KEY_KP_3)
	await _key(KEY_RIGHT)
	await _key(KEY_COMMA)
	await _shot("87_sword_taken")
	# Home again.
	await _key(KEY_LEFT)
	# The signpost and the old chest are both in reach: the post is first.
	await _key(KEY_X)
	await _key(KEY_1)
	await _shot("88_home")
	if not game.silver_line().contains("visit 2 camp true"):
		return _fail("the trail leads home, a second visit")
	# The wagon is up the road and by the yard.
	await _to_square(117, 67)
	await _key(KEY_UP)
	if not game.dialogue_line().contains("Business(Fence)"):
		return _fail("the fence greets the player")
	await _key(KEY_1)
	await _shot("89_fence_counter")
	if not game.trade_line("").contains("open fence"):
		return _fail("the fence's counter is open: " + game.trade_line(""))
	# The sword from the bag onto his side of the counter.
	counter = game.trade_line("sell iron sword")
	if not counter.contains("sells 1") or counter.contains("selling 0"):
		return _fail("the fence bids for the sword: " + counter)
	await _shot("90_sword_on_the_counter")
	# The buttons do what the keys do.
	var strike: Vector2 = game.trade_point("Strike the deal")
	await _click(strike.x, strike.y)
	await get_tree().process_frame
	await _shot("91_sword_sold")
	if _silver("purse") < after_smith + 300:
		return _fail("the fence paid for the sword")
	# Up the centre of the red awning to the bar.
	var leave: Vector2 = game.trade_point("Walk away")
	await _click(leave.x, leave.y)
	await get_tree().process_frame
	if game.trade_line("").contains("open fence"):
		return _fail("a click on Walk away shuts the counter")
	await _to_square(97, 65)
	await _shot("91a_common_room")
	await _to_square(97, 62)
	await _key(KEY_UP)
	if not game.dialogue_line().contains("Business(Keeper)"):
		return _fail("the keeper greets the player")
	await _key(KEY_1)
	await _shot("92_alehouse_list")
	if not game.silver_line().contains("dealing true"):
		return _fail("the keeper's list is open")
	# Play the cheapest round via the actual menu. Check both cost and duration.
	var before_round := int(game.state_line().get_slice(" turn ", 1).get_slice(" ", 0))
	var purse_at_bar := _silver("purse")
	var rows: PackedStringArray = game.qa_rows().split("\n")
	var dice_row := -1
	for i in rows.size():
		if rows[i].contains("Drink and dice: 10 silver"):
			dice_row = i
			break
	if dice_row < 0:
		return _fail("missing the cheapest round")
	await _keys(KEY_DOWN, dice_row)
	await _key(KEY_ENTER)
	await _shot("93_drink_and_dice")
	if _silver("purse") != purse_at_bar - 100 or not game.state_line().contains(" turn %d " % (before_round + 360)):
		return _fail("ten silver and an hour at the table " + game.state_line() + game.silver_line())
	var f := FileAccess.open(out_dir.path_join("save_state.txt"), FileAccess.WRITE)
	f.store_string(game.state_line())
	f.close()
	print("silver ", game.silver_line())
	print("state ", game.state_line())
	await _finish()

# The encyclopedia on F2: the front page, a search typed as a player
# types it, an article picked from the list with Enter, links followed by
# id and Backspace back, then Escape to close.
func _run_codex() -> void:
	await _key(KEY_ENTER)
	if game.codex_line("") != "closed":
		return _fail("the encyclopedia is shut at the start")
	await _key(KEY_F2)
	if game.codex_line("") != "open encyclopedia":
		return _fail("F2 opens the front page: " + game.codex_line(""))
	await _shot("400_codex_front")
	await _type("ghoul")
	await _key(KEY_ENTER)
	if game.codex_line("") != "open ghoul":
		return _fail("a search for ghoul shows the ghoul: " + game.codex_line(""))
	await _shot("401_codex_ghoul")
	for id in ["melee", "sword", "bestiary", "brewing", "barrow_lord", "strength"]:
		if game.codex_line("article " + id) != "open " + id:
			return _fail("article " + id + ": " + game.codex_line(""))
		await _shot("40%d_codex_%s" % [2 + ["melee", "sword", "bestiary", "brewing", "barrow_lord", "strength"].find(id), id])
	# The pages on how things work, a spell and a rite with their boxes.
	game.codex_line("search ")
	var pages := ["combat", "magic", "arcane_magic", "fire_hands", "unseal", "marks", "cairns", "burials", "traps", "wounds", "bogwalker", "states", "lich_dragon"]
	for i in pages.size():
		if game.codex_line("article " + pages[i]) != "open " + pages[i]:
			return _fail("article " + pages[i] + ": " + game.codex_line(""))
		await _shot("41%s_codex_%s" % [char(97 + i), pages[i]])
	# A search for a subject shows the page about it.
	for word in ["combat", "magic", "cairns"]:
		if game.codex_line("search " + word) != "open " + word:
			return _fail("a search for " + word + " shows its page: " + game.codex_line(""))
	game.codex_line("search ")
	# Left folds the chapter being read and Right opens it again. Down
	# reads on from the front page to the next article.
	game.codex_line("article encyclopedia")
	await _key(KEY_LEFT)
	if "Start here" in game.codex_folds().split("; "):
		return _fail("Left folds the chapter: " + game.codex_folds())
	await _shot("42_codex_folded")
	await _key(KEY_RIGHT)
	if not "Start here" in game.codex_folds().split("; "):
		return _fail("Right unfolds the chapter: " + game.codex_folds())
	await _key(KEY_DOWN)
	if game.codex_line("") != "open expedition":
		return _fail("Down opens the next article: " + game.codex_line(""))
	game.codex_line("article barrow_lord")
	game.codex_line("article strength")
	await _key(KEY_BACKSPACE)
	if game.codex_line("") != "open barrow_lord":
		return _fail("Backspace goes back a page: " + game.codex_line(""))
	await _key(KEY_ESCAPE)
	if game.codex_line("") != "closed":
		return _fail("Escape closes the encyclopedia")
	# Escape shut the book and nothing else: no menu came up behind it.
	await _key(KEY_D)
	await _shot("409_codex_closed")

func _type(text: String) -> void:
	# Letters as a keyboard sends them: a key with its character.
	for i in text.length():
		var ev := InputEventKey.new()
		ev.unicode = text.unicode_at(i)
		ev.keycode = KEY_SPACE if text[i] == " " else (text.to_upper().unicode_at(i) as Key)
		ev.pressed = true
		SHIELD.send(ev)
		await get_tree().process_frame

func _place() -> Vector2i:
	# Where the looter stands, from "... at level,x,y playing ...".
	var at: String = game.state_line().get_slice(" at ", 1).get_slice(" ", 0)
	return Vector2i(int(at.get_slice(",", 1)), int(at.get_slice(",", 2)))

# Every lie of the land on the travel map, and the ground between the
# mounds as the looter sees it.
func _run_lies() -> void:
	await _key(KEY_ENTER)
	await _keys(KEY_DOWN, 4)
	await _key(KEY_ENTER)
	for lie in ["crown", "ridge", "kin_plots", "avenue", "mere", "stream", "horseshoe", "spiral", "twins", "ranks"]:
		if game.qa_lie(lie) == "":
			return _fail("there is a lie called " + lie)
		await _key(KEY_M)
		if not game.map_line().begins_with("open"):
			return _fail("M opens the map: " + game.map_line())
		await _shot("490_map_" + lie)
		await _key(KEY_ESCAPE)
		for ground in {"stream": ["water", "heather"], "mere": ["water"], "avenue": ["road"], "ridge": ["bog"]}.get(lie, []):
			if not game.qa_stand_by_ground(ground):
				return _fail(lie + " has " + ground)
			await _shot("491_" + lie + "_" + ground)
	await _finish()

func _run_map() -> void:
	await _key(KEY_ENTER)
	await _keys(KEY_DOWN, 4)
	await _key(KEY_ENTER)
	var stair: Vector2i = game.stand_by_maze_stair()
	if stair.x < 0:
		return _fail("the field has a way down to the maze")
	await _key(KEY_L)
	await _walk_to(stair, 4)
	await _key(KEY_KP_5)
	if not game.state_line().contains(" at 2,"):
		return _fail("the stair leads down to the maze")
	# The dead on the way would interrupt travel. Any floor a dozen tiles
	# off will do to walk to: where it lies depends on the field.
	_alone_deep()
	# So would a stone that rolls over them, or a blade.
	game.sunk_line("still")
	var passage := stair
	for far in [12, 11, 13, 10, 14, 9]:
		for way in [Vector2i.DOWN, Vector2i.LEFT, Vector2i.RIGHT, Vector2i.UP]:
			if passage == stair and await _walk_to(stair + way * far, 3) == 3:
				passage = stair + way * far
	if passage == stair:
		return _fail("a passage leads away from the stair")
	var near := _place()
	var steps := await _walk_to(passage, 90)
	print("walked ", steps, " ", game.state_line())
	if _place() == near:
		return _fail("the looter walks into the district")
	# A mark on the stone, with a word.
	if not game.hand_chalk():
		return _fail("there is room in the pack for chalk")
	await _key(KEY_K)
	await _type("back")
	await _shot("120_chalking")
	await _key(KEY_ENTER)
	if not game.map_line().contains("marks 1"):
		return _fail("chalk leaves a mark: " + game.map_line())
	await _key(KEY_KP_6)
	await _shot("121_chalk_mark")
	await _key(KEY_KP_4)
	# The ground is kept drawn in chunks, and only those near the view.
	var kept := int(game.map_line().get_slice("chunks ", 1))
	print("chunks kept ", kept)
	if kept < 1 or kept > 80:
		return _fail("the ground is drawn in chunks near the view: " + str(kept))
	# The map: the whole field, then closer.
	await _key(KEY_M)
	if not game.map_line().begins_with("open"):
		return _fail("M opens the map: " + game.map_line())
	await _shot("122_map_whole")
	await _key(KEY_EQUAL)
	await _key(KEY_EQUAL)
	await _shot("123_map_close")
	game.map_point(near.x, near.y)
	var line: String = game.map_line()
	print("map ", line)
	if int(line.get_slice("route ", 1)) < 3:
		return _fail("the map shows the way back: " + line)
	await _key(KEY_N)
	await _type("stair up")
	await _key(KEY_ENTER)
	if not game.map_line().contains("marks 2"):
		return _fail("a note is written on the map: " + game.map_line())
	await _shot("124_map_note")
	# One order, and the looter walks it.
	await _key(KEY_ENTER)
	if game.map_line().begins_with("open"):
		return _fail("setting out rolls the map up")
	var frames := 0
	while frames < 600 and not game.map_line().contains("walking 0"):
		frames += 1
		await get_tree().process_frame
	print("walked back in ", frames, " frames: ", game.state_line())
	await _shot("125_walked_back")
	if _place() != near:
		return _fail("the looter walks back by the way they know")
	print("state ", game.state_line())
	await _finish()

func _walk_to(cell: Vector2i, most: int) -> int:
	# Step by step toward a cell, around what stands in the way.
	var steps := 0
	while steps < most and game.walk_toward(cell.x, cell.y):
		steps += 1
		await get_tree().process_frame
	return steps

# A scripted jump from a crypt or across the moor takes the camera with it.
func _centre_on_looter() -> void:
	var camera := get_viewport().get_camera_2d()
	camera.position = (Vector2(_here()) + Vector2(0.5, 0.5)) * 32
	camera.reset_smoothing()

func _run_field() -> void:
	await _key(KEY_ENTER)
	await _key(KEY_ENTER)
	# Out by the gate and the signpost.
	await _to_signpost()
	await _key(KEY_X)
	await _shot("100_trailhead")
	if not game.silver_line().contains("camp false"):
		return _fail("the trail leads to the barrows")
	var field: String = game.field_line()
	print("field ", field)
	if not field.contains("level 360x240"):
		return _fail("the field is 360 by 240: " + field)
	if int(field.get_slice("mounds ", 1)) < 80:
		return _fail("the field has its mounds: " + field)
	# A barrow that others have been into stands open.
	var open_mound: Vector2i = game.mound_near("plundered")
	# This is not about what lairs there: the shamblers are taken off the field.
	game.deep_line("shambler", true)
	if open_mound.x < 0:
		return _fail("there is a plundered mound")
	var steps := await _walk_to(open_mound + Vector2i(0, 2), 400)
	print("walked ", steps, " to ", open_mound, " ", game.state_line())
	await _shot("101_plundered_barrow")
	await _keys(KEY_MINUS, 4)
	await _shot("101a_barrow_field")
	await _keys(KEY_EQUAL, 4)
	# Read a visible mouth, check its pin, then walk down the actual stair.
	await _walk_to(open_mound + Vector2i.DOWN, 4)
	var burial: String = game.burial_line()
	if burial.is_empty():
		return _fail("the surface gate should name the burial")
	await _shot("101a_burial_gate")
	await _key(KEY_M)
	await _keys(KEY_EQUAL, 3)
	await _key(KEY_UP)
	if not game.burial_line().begins_with(burial + ", robbed"):
		return _fail("expected " + burial + " on the map, got " + game.burial_line())
	await _shot("101b_burial_map")
	await _key(KEY_ESCAPE)
	await _walk_to(open_mound, 6)
	if not game.state_line().contains(" at 1,"):
		return _fail("the mouth leads down")
	if not game.burial_line().begins_with(burial + ", depth 1") or not game.log_markup().contains(burial + "."):
		return _fail("the landing and log should agree with the gate " + burial + " " + game.log_markup())
	await _key(KEY_L)
	await _shot("102_crypt_by_torchlight")
	# A look round what the others left.
	await _key(KEY_E)
	for dir in [KEY_UP, KEY_LEFT, KEY_RIGHT, KEY_UP]:
		await _keys(dir, 3)
	await _shot("103_deeper_in")
	await _key(KEY_C)
	await _shot("104_sheet")
	await _key(KEY_C)
	# Up again and over to one that is still shut.
	var here: Array = game.state_line().get_slice(" at ", 1).get_slice(" ", 0).split(",")
	await _walk_to(open_mound, 60)
	if not game.state_line().contains(" at 0,"):
		print("did not find the way up from ", here, ": ", game.state_line())
	else:
		var sealed: Vector2i = game.mound_near("sealed")
		steps = await _walk_to(sealed + Vector2i(0, 2), 400)
		print("walked ", steps, " to ", sealed)
		await _shot("105_sealed_barrow")
		await _keys(KEY_MINUS, 4)
		await _shot("105a_moor")
		await _keys(KEY_EQUAL, 4)
		await _key(KEY_M)
		await _keys(KEY_EQUAL, 2)
		await _shot("105b_field_map")
		await _key(KEY_ESCAPE)
		var cairn: Vector2i = game.mound_near("buried")
		await _walk_to(cairn + Vector2i(0, 2), 400)
		await _shot("106_buried_barrow")
	# Pry a real false grave, then search where its clue points.
	var grave: Vector2i = game.stand_by_decoy(false)
	if grave.x < 0:
		return _fail("the field needs a closed decoy and a concealed coffin")
	_alone_deep()
	game.dread_line(0)
	if not game.has_light():
		await _key(KEY_L)
	await RenderingServer.frame_post_draw
	var point: Vector2 = game.get_global_transform_with_canvas() * (Vector2(grave) * 32 + Vector2(16, 16))
	await _click(point.x, point.y)
	for i in 100:
		if not game.body_line().contains("task true"):
			break
		await get_tree().process_frame
	if game.screen_line() == "pack":
		await _key(KEY_ESCAPE)
	var clue: String = game.log_markup()
	var floor_clue := clue.contains("Search the floor there.")
	if not clue.contains("No bones.") or not (floor_clue or clue.contains("Search the wall there.")):
		return _fail("opening the false grave should point to the true one " + clue)
	await _shot("107_false_grave")
	var coffin: Vector2i = game.stand_by_decoy(true)
	if coffin.x < 0:
		return _fail("the true coffin must still be hidden after opening the decoy")
	var reveal := "The true coffin lies beneath the floor." if floor_clue else "The true coffin lies behind the wall."
	# Search can fail its Detection check.
	for attempt in 20:
		await _key(KEY_E)
		if game.log_markup().contains(reveal):
			break
	if not game.log_markup().contains(reveal):
		return _fail("Search should reveal the coffin at " + str(coffin) + " " + game.log_markup())
	await _shot("108_true_coffin")
	var leader: Vector2i = game.qa_march(true)
	if leader.x < 0 or not game.log_markup().contains("You can follow their lantern"):
		return _fail("a named crew should leave for its announced tomb " + str(leader) + " " + game.log_markup())
	await _keys(KEY_KP_5, 6)
	var ahead: Vector2i = game.qa_march(false)
	if ahead.x < 0 or ahead == leader:
		return _fail("the crew should be walking away from the signpost")
	_centre_on_looter()
	await _key(KEY_EQUAL)
	await _shot("109_expedition")
	var dry: int = game.qa_bogwalkers(false)
	game.road_line("fog")
	await _key(KEY_KP_5)
	var wet: int = game.qa_bogwalkers(true)
	if dry < 1 or wet <= dry or game.in_view("bogwalker") == 0:
		return _fail("fog should bring out more bogwalkers, got %d then %d" % [dry, wet])
	_centre_on_looter()
	await _shot("110_bogwalker")
	print("state ", game.state_line())
	await _finish()

func _run_maze() -> void:
	await _key(KEY_ENTER)
	await _keys(KEY_DOWN, 4)
	await _key(KEY_ENTER)
	var stair: Vector2i = game.stand_by_maze_stair()
	if stair.x < 0:
		return _fail("the field has a way down to the maze")
	await _key(KEY_L)
	await _shot("110_by_the_stair")
	await _walk_to(stair, 4)
	if not game.state_line().contains(" at 2,"):
		return _fail("the stair leads down to the maze")
	await _key(KEY_KP_5)
	var own: String = game.district_line(0)
	print("district ", own)
	if own == "no district":
		return _fail("the landing lies in a district")
	await _shot("111_landing")
	# Toward the middle of the district, by its corridors.
	var middle := Vector2i(int(own.get_slice(" ", 0)), int(own.get_slice(" ", 1)))
	var steps := await _walk_to(middle, 60)
	print("walked ", steps, " ", game.state_line())
	await _shot("112_corridors")
	steps += await _walk_to(middle, 80)
	await _shot("113_middle")
	# And on into the district next door.
	var next: String = game.district_line(1)
	print("next ", next)
	if next != "no district" and game.state_line().contains("playing true"):
		var there := Vector2i(int(next.get_slice(" ", 0)), int(next.get_slice(" ", 1)))
		steps = await _walk_to(there, 220)
		print("walked ", steps, " ", game.state_line(), " | ", game.district_line(0))
		await _shot("114_next_district")
	# What stands between the districts, and the hole in the moor.
	var seen := 0
	for kind in ["door", "bricked_wall", "rubble", "portcullis", "flooded_stretch", "archway"]:
		var gate: Vector2i = game.stand_by_gate(kind)
		if gate.x < 0:
			continue
		seen += 1
		await _key(KEY_KP_5)
		await _shot("115_gate_" + kind)
	if seen < 2:
		return _fail("districts are joined by gates of more than one kind")
	var pit: Vector2i = game.stand_by_gate("pit")
	if pit.x < 0:
		return _fail("the moor has fallen in somewhere over the maze")
	await _key(KEY_KP_5)
	await _shot("116_pit")
	print("state ", game.state_line())
	await _finish()


func _run_roster() -> void:
	await _key(KEY_ENTER)
	await _keys(KEY_DOWN, 4)
	await _key(KEY_ENTER)
	var stair: Vector2i = game.stand_by_maze_stair()
	if stair.x < 0:
		return _fail("the field has a way down to the maze")
	await _key(KEY_L)
	await _walk_to(stair, 4)
	if not game.state_line().contains(" at 2,"):
		return _fail("the stair leads down to the maze")
	# Mold on grave goods, and a flame held to it.
	var mold: Vector2i = game.stand_by_haunt("mold")
	if mold.x < 0:
		return _fail("the maze has grave mold on some of its goods")
	await _key(KEY_KP_5)
	await _shot("120_mold")
	var before: String = game.state_line()
	if not game.has_light():
		# A mourning shade near enough puts the torch out.
		print("the torch is out: the mold is left alone")
	elif not game.do_in_reach("Burn the mold"):
		return _fail("a lit torch can be held to the mold")
	else:
		await _key(KEY_KP_5)
		await _shot("121_mold_burnt")
		if game.do_in_reach("Burn the mold"):
			return _fail("the mold is gone once it is burnt")
		print("burnt ", before, " | ", game.state_line())
	# Each kind in its place.
	var seen := 0
	for what in ["grave_beetle", "ghoul", "crypt_spider", "bog_dead", "niche_lurker"]:
		if not game.state_line().contains("playing true"):
			break
		var at: Vector2i = game.stand_by_haunt(what)
		if at.x < 0:
			print("no ", what)
			continue
		seen += 1
		if what == "niche_lurker":
			print("looked over the niche: ", game.do_in_reach("Look over"))
		await _keys(KEY_KP_5, 3)
		await _shot("122_" + what)
		print(what, " at ", at, " | ", game.state_line(), " | ", game.ailments_line())
	if seen < 4:
		return _fail("the maze holds most of the tier 1 and 2 roster")
	await _finish()


func _restock_number(line: String, word: String) -> int:
	return int(line.get_slice(word + " ", 1).get_slice(" ", 0))

func _run_discoveries() -> void:
	await _key(KEY_ENTER)
	await _key(KEY_ENTER)
	_alone()
	if game.qa_cairn_disturbance() != -1:
		return _fail("disturbance should be absent outside the crypts")
	for kind in ["stone", "niche", "chamber"]:
		var wall: Vector2i = game.stand_by_discovery(kind)
		if wall.x < 0:
			return _fail("no generated " + kind + " in the crypts")
		if kind == "stone" and game.qa_cairn_disturbance() != 0:
			return _fail("the untouched crypt should start at zero disturbance")
		if not game.has_light():
			await _key(KEY_L)
		var step := wall - _here()
		var grave := wall + step * 2
		if game.discovery_line(wall) != "hidden":
			return _fail("before searching, the wall should conceal the " + kind)
		if kind == "chamber" and game.discovery_line(grave) != "unseen":
			return _fail("the sealed room is visible from outside")
		await _shot(kind + "_hidden")
		for attempt in 12:
			game.dread_line(0)
			await _key(KEY_E)
			if game.discovery_line(wall) == "revealed":
				break
		if game.discovery_line(wall) != "revealed":
			return _fail("search should reveal the " + kind + " " + game.discovery_line(wall))
		await _shot(kind + "_found")
		if kind == "niche":
			var point: Vector2 = game.get_global_transform_with_canvas() * (Vector2(wall) * 32 + Vector2(16, 16))
			await _click(point.x, point.y)
		else:
			await _key(KEY_X)
			# A crowded wall can ask which object and then which action.
			for prompt in 2:
				var choice: String = game.discovery_line(wall)
				if not choice.is_valid_int():
					break
				await _key((KEY_0 + int(choice)) as Key)
		if kind == "chamber":
			if game.discovery_line(wall) != "open":
				return _fail("X should open the door into the side chamber")
			await _step_toward(wall)
			await _step_toward(wall + step)
			if _here() != wall + step or game.discovery_line(grave) != "burial":
				return _fail("the looter should enter and reach the sealed sarcophagus")
			await _shot("chamber_inside")
			var lid: Vector2 = game.get_global_transform_with_canvas() * (Vector2(grave) * 32 + Vector2(16, 16))
			await _click(lid.x, lid.y)
			for frame in 40:
				if game.body_line().contains("task false"):
					break
				await get_tree().process_frame
			if game.discovery_line(grave) != "loot":
				return _fail("prying off the lid should reveal the burial goods")
			await _shot("chamber_loot")
		else:
			var title := "niche" if kind == "niche" else "hollow in the wall"
			if game.discovery_line(wall) != "loot" or game.qa_shown() != title:
				return _fail("the " + kind + " should show accessible contents beside the pack")
			await _shot(kind + "_loot")
			await _key(KEY_A)
			if game.discovery_line(wall) != "empty":
				return _fail("A should transfer the contents of the " + kind + " to the bag")
			await _key(KEY_I)
	await _key(KEY_I)
	# Each passing glance gets one chance. A miss needs a different wall.
	for attempt in 12:
		var stone: Vector2i = game.stand_by_discovery("glance")
		if stone.x < 0:
			break
		# A lord in the same chamber would end the look round early.
		_alone_deep()
		game.dread_line(0)
		if game.discovery_line(stone) != "hidden":
			return _fail("the new wall should still be hidden three tiles away")
		await _step_toward(stone)
		if game.discovery_line(stone) == "hidden":
			continue
		if game.discovery_line(stone) != "noticed" or not game.log_markup().contains("One stone sits loose"):
			return _fail("walking past should mark the loose stone and give a clue")
		await _shot("passing_glance")
		if not _gold_corners(stone):
			return _fail("the noticed stone needs a gold mark at each corner")
		await _step_toward(stone)
		var before: int = game.qa_cairn_disturbance()
		var where: Vector2 = game.get_global_transform_with_canvas() * (Vector2(stone) * 32 + Vector2(16, 16))
		await _click(where.x, where.y)
		var opened: int = game.qa_cairn_disturbance()
		if game.discovery_line(stone) != "loot" or opened <= before:
			return _fail("removing the noticed stone without Search should disturb the cairn")
		await _key(KEY_A)
		await _key(KEY_I)
		if game.qa_cairn_disturbance() <= opened:
			return _fail("taking the find should raise disturbance further")
		await _shot("disturbed_cairn")
		if _gold_corners(stone):
			return _fail("the opened hollow should lose its highlight")
		# Whoever lies under this mound has no part in the throw.
		_alone_deep()
		game.dread_line(0)
		if not game.qa_poltergeist():
			return _fail("could not stage a poltergeist in the lit chamber")
		await _key(KEY_KP_5)
		if not game.qa_combat_frame().contains("hurl flight"):
			return _fail("missing airborne ring in " + game.qa_combat_frame())
		await get_tree().create_timer(0.10).timeout
		await _snap("poltergeist_throw")
		if not game.log_markup().contains("poltergeist flings") or game.dread_line(-1).begins_with("dread 0 "):
			return _fail("the poltergeist should throw loose treasure and raise dread")
		await _finish()
		return
	return _fail("the looter never noticed a stone in passing")

func _gold_corners(tile: Vector2i) -> bool:
	var view := get_viewport().get_texture().get_image()
	for x in [2, 30]:
		for y in [2, 30]:
			var at := Vector2(tile) * 32 + Vector2(x, y)
			var point := Vector2i(game.get_global_transform_with_canvas() * at)
			var color := view.get_pixelv(point)
			if color.r < 0.9 or color.g < 0.65 or color.b > 0.55:
				return false
	return true

func _run_remains() -> void:
	await _key(KEY_ENTER)
	await _keys(KEY_DOWN, 7)
	await _key(KEY_ENTER)
	game.restock_line("post")
	if not game.do_in_reach("Take the trail"):
		return _fail("the gravedigger should leave camp along the trail")
	# A Bronze Age grave, shut, half dug and open.
	var line: String = game.remains_line("pit")
	print("pit: ", line)
	if not line.contains("pit grave open false") or not line.contains("first true"):
		return _fail("a field has its pit graves: " + line)
	game.dread_line(0)
	await get_tree().create_timer(0.3).timeout
	await _shot("remains_pit_shut")
	if not game.do_in_reach("Dig up"):
		return _fail("it can be dug up with a shovel")
	for frame in 400:
		line = game.remains_line("")
		if line.contains("open true"):
			break
		if frame == 6:
			await _snap("remains_pit_half_dug")
		if game.shovel_line("").contains("task None") and not game.do_in_reach("Dig up"):
			break
		await get_tree().process_frame
	if not line.contains("open true bones true"):
		return _fail("with somebody in it: " + line)
	await _key(KEY_ESCAPE)
	await _shot("remains_pit_open")
	if not game.do_in_reach("Examine"):
		return _fail("which can be looked at")

	# One question, whoever hears it. A hard rite: somebody who has only
	# read of it fails six times in a row once in seven runs, and bleeds
	# for each.
	game.teach_rite("speak_with_the_dead")
	if not game.teach_rite("witchcraft 5"):
		return _fail("a looter can be a practised witch")
	game.qa_legacy_rites(true)
	for i in 6:
		game.dread_line(0)
		if not game.do_rite("What killed you"):
			return _fail("the dead one can be asked")
		await get_tree().process_frame
		if game.log_markup().contains("not yours"):
			break
	if not game.log_markup().contains("not yours"):
		return _fail("and answers within six tries")
	await _shot("remains_the_dead_answer")
	game.qa_legacy_rites(false)

	if not game.do_in_reach("Gather the bones"):
		return _fail("the bones can be taken")
	line = game.remains_line("")
	if not line.contains("bones false") or line.contains("carried nobody"):
		return _fail("and are in the pack: " + line)
	await _shot("remains_pit_empty")
	await _key(KEY_I)
	await _shot("remains_in_the_pack")
	await _key(KEY_I)
	for what in ["coffin", "niche", "tomb", "chief", "urn"]:
		line = game.remains_line(what)
		if line == "none" and what in ["coffin", "niche"]:
			continue
		line = game.remains_line("open")
		print(what, ": ", line)
		if not line.contains("open true") or line.ends_with("who nobody"):
			return _fail("somebody lies in every one: " + line)
		if what == "urn" and not line.contains("bones false"):
			return _fail("an urn has ash in it: " + line)
		game.do_in_reach("Examine")
		await get_tree().create_timer(0.3).timeout
		await _shot("remains_" + what)
	await _finish()


func _run_shovel() -> void:
	await _key(KEY_ENTER)
	await _keys(KEY_DOWN, 7)
	await _key(KEY_ENTER)
	# The practice map has neither numbered mounds nor a central hill.
	game.restock_line("post")
	if not game.do_in_reach("Take the trail") or not game.silver_line().contains("camp false"):
		return _fail("the gravedigger should leave camp along the trail")
	var field: String = game.field_line()
	if not field.contains("level 360x240") or _number(field, "mounds") < 80:
		return _fail("the shovel test needs a generated field " + field)
	_alone()
	# So much digging in the open is long enough for one to pass by.
	game.deep_line("bogwalker", true)
	var before: String = game.shovel_line("side")
	if not before.begins_with("ground true side true"):
		return _fail("need grass against the north face of a buried barrow " + before)
	var spot := _place()
	await _shot("01_before_digging")
	await _key(KEY_W)
	if not game.shovel_line("").contains("choosing true"):
		return _fail("W should wait for a direction")
	await _snap("02_aim_shovel")
	await _key(KEY_5)
	for frame in 20:
		if game.shovel_line("").contains("task None"):
			break
		await get_tree().process_frame
	var after: String = game.shovel_line("")
	if _place() != spot or after != "ground false side true choosing false task None":
		return _fail("5 should dig only the ground underfoot " + after)
	await _shot("03_turned_earth")
	var cell := Vector2(spot + Vector2i.DOWN)
	var point: Vector2 = game.get_global_transform_with_canvas() * (cell * 32 + Vector2(16, 16))
	await _click(point.x, point.y, MOUSE_BUTTON_RIGHT)
	if not game.context_line().contains("Dig"):
		return _fail("right-clicking the side should offer the shovel: " + game.context_line())
	await _snap("04_shovel_menu")
	await _choose("Dig")
	if not game.shovel_line("").contains("Some(DigOut)"):
		return _fail("the menu must start work on the buried entrance")
	await _snap("05_clearing_the_mound")
	for frame in 100:
		if game.shovel_line("").contains("task None"):
			break
		await get_tree().process_frame
	if _place() != spot or not game.shovel_line("").contains("side false"):
		return _fail("the buried entrance should open without moving the looter")
	if game.shovel_line("mouth") == "unavailable":
		return _fail("the real entrance should be remembered and open")
	await _shot("06_entrance_open")
	if game.shovel_line("hill") == "unavailable":
		return _fail("the field should have a central hill")
	await _keys(KEY_MINUS, 4)
	await _shot("07_hill_edge")
	for feature in ["road", "circle"]:
		if game.shovel_line(feature) == "unavailable":
			return _fail("expected a reachable " + feature + " between the cairns")
		await _shot("07_" + feature)
	game.shovel_line("survey")
	await _key(KEY_M)
	if not game.map_line().begins_with("open step 0"):
		return _fail("M should show the entire field")
	await _shot("08_barrow_rings")
	await _finish()

func _run_restock() -> void:
	await _key(KEY_ENTER)
	await _key(KEY_ENTER)
	var line: String = game.restock_line("")
	print("in camp: ", line)
	if not line.begins_with("restocks 0 gangs 0 of 0"):
		return _fail("nothing has restocked before the first expedition")
	# Out to the barrows, and down into one that stands open.
	game.restock_line("post")
	if not game.do_in_reach("Take the trail") or not game.silver_line().contains("camp false"):
		return _fail("the trail leads to the barrows")
	var open_mound: Vector2i = game.mound_near("plundered")
	# This is not about what lairs there: the shamblers are taken off the field.
	game.deep_line("shambler", true)
	await _walk_to(open_mound + Vector2i(0, 2), 400)
	await _walk_to(open_mound, 6)
	if not game.state_line().contains(" at 1,"):
		return _fail("the mouth leads down")
	await _key(KEY_L)
	await _keys(KEY_KP_5, 2)
	var before := _restock_number(game.restock_line(""), "plundered")
	# Home: the field has its own days while the looter has theirs.
	game.restock_line("post")
	# Whatever had hold of the looter below has to lose them first.
	for i in 12:
		if game.do_in_reach("Take the trail") and game.silver_line().contains("visit 2 camp true"):
			break
		await _key(KEY_KP_5)
	if not game.silver_line().contains("visit 2 camp true"):
		return _fail("the trail leads home")
	line = game.restock_line("")
	print("home: ", line)
	print("log: ", game.log_markup())
	await _shot("160_word_at_the_fire")
	if not line.begins_with("restocks 1 "):
		return _fail("coming into camp restocks the field")
	var gangs := _restock_number(line, "gangs")
	if gangs < 2 or gangs > 4:
		return _fail("two to four gangs work the field")
	var opened := _restock_number(line, "opened")
	# A gang digs on about one trip in three: go out and come home
	# until one of them has.
	for trip in 12:
		if opened >= 1:
			break
		game.restock_line("post")
		if not game.do_in_reach("Take the trail"):
			return _fail("the trail leads out again")
		game.restock_line("post")
		for i in 12:
			if game.do_in_reach("Take the trail") and game.silver_line().contains("camp true"):
				break
			await _key(KEY_KP_5)
		line = game.restock_line("")
		print("home again: ", line)
		opened = _restock_number(line, "opened")
	if opened < 1 or _restock_number(line, "plundered") != before + opened:
		return _fail("each gang opens mounds while the looter is away")
	if _restock_number(line, "haul") <= 0 or _restock_number(line, "marks") < opened:
		return _fail("a gang takes what it finds and leaves its mark")
	# Out again, to a mound one of them opened.
	game.restock_line("post")
	if not game.do_in_reach("Take the trail"):
		return _fail("the trail leads out again")
	# Nor is it about a gang met on the way, and the toll it asks.
	for what in ["rival_looter", "gang_leader"]:
		game.deep_line(what, true)
	var robbed: Vector2i = game.robbed_mound()
	if robbed.x < 0:
		return _fail("a mound has a gang's mark on it")
	var steps := await _walk_to(robbed + Vector2i(0, 2), 900)
	print("walked ", steps, " to ", robbed, " ", game.state_line())
	await _shot("161_opened_by_others")
	await _walk_to(robbed, 8)
	print("at the mouth: ", game.state_line(), " | ", game.log_markup().get_slice("\n", 0))
	await _shot("162_their_mark")
	if not game.state_line().contains(" at 1,"):
		return _fail("a mound a gang opened stands open")
	await _key(KEY_L)
	await _key(KEY_E)
	await _shot("163_stripped_crypt")
	# Every room walked and left: the table at its full width.
	var standing := _restock_number(game.restock_line(""), "standing")
	line = game.restock_line("fill")
	print("filled: ", line)
	var tally := line.get_slice(" | ", 1)
	if _restock_number(tally, "rolled") < 100:
		return _fail("every cleared room rolls")
	for word in ["stayed", "occupied", "carried", "rivals", "changed"]:
		if _restock_number(tally, word) < 1:
			return _fail("the restock table has a row for " + word)
	for word in ["occupied", "carried", "rivals", "changed"]:
		if _restock_number(tally, word) >= _restock_number(tally, "stayed"):
			return _fail("more rooms stay as they were left than go any one other way")
	if _restock_number(line, "standing") <= standing:
		return _fail("new occupants move in")
	await _shot("164_restocked")
	await _finish()

func _band_number(line: String, word: String) -> int:
	return int(line.get_slice(" " + word + " ", 1).get_slice(" ", 0))

func _run_bands() -> void:
	await _key(KEY_ENTER)
	await _keys(KEY_DOWN, 4)
	await _key(KEY_ENTER)
	var stair: Vector2i = game.stand_by_maze_stair()
	if stair.x < 0:
		return _fail("the field has a way down to the maze")
	await _key(KEY_L)
	await _walk_to(stair, 4)
	if not game.state_line().contains(" at 2,"):
		return _fail("the stair leads down to the maze")
	# A cell of the cult that takes the looter for a friend: it trades.
	var line: String = game.band_line("cult friendly")
	print("set down: ", line)
	if not line.begins_with("band Cult") or _band_number(line, "alive") != 4:
		return _fail("a cell of the cult can be set down")
	await _key(KEY_KP_5)
	line = game.band_line("")
	print("hailed: ", line)
	if not line.contains("standing Friends") or not line.ends_with("talk true"):
		return _fail("a cell that knows the looter for a friend opens with trade")
	await _shot("170_the_cell")
	var purse: String = game.silver_line()
	var coin := _band_number(line, "coin")
	# A healing draught is beyond a new looter's purse. A torch is not.
	if not game.say_to_gang("Buy a torch"):
		return _fail("a cell sells a torch")
	line = game.band_line("")
	print("bought: ", line, " | ", purse, " | ", game.silver_line())
	if game.silver_line() == purse or _band_number(line, "coin") <= coin:
		return _fail("the torch is paid for")
	await _shot("171_bought")
	game.say_to_gang("Go your way")
	# A second cell wants an offering, and the cult remembers it given.
	line = game.band_line("cult greedy")
	await _key(KEY_KP_5)
	line = game.band_line("")
	print("asked: ", line)
	await _shot("172_the_bowl")
	if game.say_to_gang("Make the offering"):
		line = game.band_line("")
		print("given: ", line)
		if _band_number(line, "cult") != 1:
			return _fail("an offering made is remembered by the cult")
		game.say_to_gang("Go your way")
	else:
		# The first cell is the nearer and has the looter's ear.
		print("no offering to make: ", line)
	# The cell has moved on, and does not stand in the way.
	game.deep_line("tomb_cultist", true)
	# A scavenger, spoken to before it can creep up, gives up at once.
	line = game.band_line("scavenger")
	print("set down: ", line)
	if not line.begins_with("band Scavenger"):
		return _fail("a scavenger can be set down")
	var at := Vector2i(int(line.get_slice(" at ", 1).get_slice(",", 0)), int(line.get_slice(",", 1).get_slice(" ", 0)))
	for i in 12:
		line = game.band_line("scavenger?")
		if not line.contains("standing Unmet"):
			break
		at = Vector2i(int(line.get_slice(" at ", 1).get_slice(",", 0)), int(line.get_slice(",", 1).get_slice(" ", 0)))
		game.walk_toward(at.x, at.y)
		await get_tree().process_frame
	line = game.band_line("scavenger?")
	print("met: ", line)
	await _shot("173_scavenger")
	if line.contains("standing Truce"):
		purse = game.silver_line()
		if line.contains("holds true") and not game.say_to_gang("Take back"):
			return _fail("what a scavenger took can be had back")
		if not game.say_to_gang("Ask what they have seen"):
			return _fail("a scavenger sells what it has seen")
		print("told: ", purse, " | ", game.silver_line())
		if game.silver_line() == purse:
			return _fail("the rumour is paid for")
		await _shot("174_rumour")
		if not game.say_to_gang("Let them go"):
			return _fail("a scavenger can be let go")
		line = game.band_line("scavenger?")
		print("let go: ", line)
		if not line.contains("standing Routed") and not line.begins_with("band none"):
			return _fail("a scavenger let go is gone")
	elif line.contains("standing Routed") or line.begins_with("band none"):
		print("it got to the pack first and ran")
	else:
		return _fail("a scavenger steals and runs, or is caught and gives up: " + line)
	await _finish()

func _run_gang() -> void:
	await _key(KEY_ENTER)
	await _keys(KEY_DOWN, 4)
	await _key(KEY_ENTER)
	var stair: Vector2i = game.stand_by_maze_stair()
	if stair.x < 0:
		return _fail("the field has a way down to the maze")
	await _key(KEY_L)
	await _walk_to(stair, 4)
	if not game.state_line().contains(" at 2,"):
		return _fail("the stair leads down to the maze")
	print("field: ", game.gang_line(""))
	# A gang that wants a toll: haggled down, then paid.
	print("set down: ", game.gang_line("greedy"))
	await _key(KEY_KP_5)
	var line: String = game.gang_line("")
	print("hailed: ", line)
	if not line.contains("standing Parley") or not line.ends_with("talk true"):
		return _fail("a gang that sees the looter hails them and waits")
	if game.screen_line() != "dialogue" or not game.dialogue_line().contains("Haggle"):
		return _fail("a crew should hail the looter through numbered dialogue")
	await _shot("150_toll")
	var purse: String = game.silver_line()
	if not game.say_to_gang("Haggle"):
		return _fail("a toll can be haggled over")
	await _shot("151_haggled")
	if not game.say_to_gang("Pay the toll"):
		return _fail("a toll can be paid")
	line = game.gang_line("")
	print("paid: ", line, " | ", purse, " | ", game.silver_line())
	if not line.contains("standing Truce") or not line.contains("repute 1"):
		return _fail("a toll paid buys a truce and a name for keeping bargains")
	if game.silver_line() == purse:
		return _fail("the toll comes out of the purse")
	if not game.say_to_gang("Ask what"):
		return _fail("a gang at truce says where it is bound")
	if game.screen_line() != "dialogue" or not game.dialogue_line().contains("News"):
		return _fail("a crew's news should remain on the screen")
	await _shot("152_truce")
	await _key(KEY_2)
	if not game.dialogue_line().contains("Buy(Torch"):
		return _fail("a crew at truce should open trade")
	await _shot("152a_trade")
	await _keys(KEY_UP, 2)
	await _key(KEY_ENTER)
	await _key(KEY_4)
	if not game.dialogue_line().contains("Haggle") or not game.dialogue_line().contains("Join("):
		return _fail("the crew should offer expedition terms")
	await _shot("152b_terms")
	await _key(KEY_3)
	if not game.dialogue_line().contains("JoinForShare(20)") or not game.dialogue_line().contains("HaggleShare"):
		return _fail("a crew at truce should negotiate a share")
	await _shot("152c_share")
	await _keys(KEY_UP, 2)
	await _key(KEY_ENTER)
	game.say_to_gang("Go your way")
	# Followed: left alone, they go about their tomb.
	var before := _gang_number("tomb")
	if before > 0:
		game.gang_line("aside")
		var near := _gang_number("away")
		for i in 12:
			await _key(KEY_KP_5)
		var after := _gang_number("tomb")
		var far := _gang_number("away")
		print("followed: tomb ", before, " to ", after, ", away ", near, " to ", far, " | ", game.gang_line(""))
		if after >= before and far < near + 3:
			return _fail("a gang left alone makes for its tomb")
		await _shot("153_followed")
	else:
		print("this gang has no tomb in reach")
	# Fought: walking into one at truce is talk; a refusal is steel.
	print("set down: ", game.gang_line("greedy"))
	await _key(KEY_KP_5)
	if not game.say_to_gang("Refuse"):
		# The first gang is still the nearer: speak to whoever asks.
		print("no refusal to make: ", game.gang_line(""))
	await _key(KEY_KP_5)
	await _shot("154_steel")
	print("fought: ", game.gang_line(""), " | ", game.state_line())
	var foes := false
	for word in ["standing Foes", "standing Routed"]:
		foes = foes or game.gang_line("").contains(word)
	if not foes and game.state_line().contains("playing true"):
		return _fail("a toll refused is settled with steel")
	# Quarter asked and given: the purse and the finds for a whole skin.
	if game.gang_line("").contains("standing Foes"):
		await _key(KEY_Y)
		print("yielded: ", game.gang_line(""), " | ", game.silver_line())
		if not game.gang_line("").contains("standing Truce"):
			return _fail("looters take a surrender")
		if not game.silver_line().begins_with("purse 0 "):
			return _fail("a looter who yields keeps no coin")
		var wounds: String = game.state_line()
		await _keys(KEY_KP_5, 4)
		if game.gang_line("").contains("standing Foes"):
			return _fail("a surrender taken is kept")
		await _shot("155_yielded")
	await _finish()

func _gang_number(word: String) -> int:
	var line: String = game.gang_line("")
	var words := line.split(" ")
	return int(words[words.find(word) + 1])

func _run_voices() -> void:
	game.options_line("reset")
	await _key(KEY_ENTER)
	await _keys(KEY_DOWN, 4)
	await _key(KEY_ENTER)
	var stair: Vector2i = game.stand_by_maze_stair()
	if stair.x < 0:
		return _fail("a stair for the three ghosts")
	await _key(KEY_L)
	await _walk_to(stair, 4)
	for origin in ["hesk", "bronze", "lost"]:
		var line: String = game.whisperer_line(origin)
		if not line.contains("seen true") or line.contains(" away 0 "):
			return _fail("missing apparition " + origin + line)
		await _shot(origin + "_shadow")
		var xy := line.split(" at ")[1].split(" ")[0].split(",")
		var cell := Vector2(int(xy[0]), int(xy[1]))
		var point: Vector2 = game.get_global_transform_with_canvas() * (cell * 32 + Vector2(16, 16))
		var before: String = game.state_line()
		await _click(point.x, point.y)
		if not game.dialogue_line().contains("Past") or game.state_line() != before:
			return _fail("clicking the ghost should start a free conversation " + line)
		await _key(KEY_ESCAPE)
		await _key(KEY_D)
		if not game.dialogue_line().contains("Past"):
			return _fail("cannot speak to " + origin)
		await _key(KEY_1)
		await _key(KEY_1)
		if not game.dialogue_line().contains("Listen"):
			return _fail("asking a name should unlock the first memory")
		await _shot(origin + "_name")
		await _key(KEY_1)
		if not game.dialogue_line().contains("Task"):
			return _fail("no unfinished business")
		await _shot(origin + "_memory")
		await _key(KEY_1)
		await _key(KEY_1)
		if not game.dialogue_line().contains("Task"):
			return _fail("no reply to the promise")
		await _key(KEY_ESCAPE)

	# Follow one promise through the world and answer the dead in turn.
	if game.stand_at_crypt("cairn", false) != "cairn":
		return _fail("no open ground for the old river")
	game.whisperer_line("bronze")
	await _key(KEY_D)
	await _keys(KEY_1, 6)
	if not game.dialogue_line().contains("Remember"):
		return _fail("cannot remember the river on the moor " + game.dialogue_line())
	await _key(KEY_1)
	await _key(KEY_ESCAPE)
	if game.stand_at_crypt("cairn", true) != "cairn":
		return _fail("no crypt beneath the cairn")
	if game.has_light():
		await _key(KEY_L)
	await _key(KEY_D)
	await _key(KEY_4)
	if not game.dialogue_line().contains("Speak"):
		return _fail("cannot speak in the dark " + game.dialogue_line())
	await _key(KEY_1)
	await _shot("bronze_hearth")
	await _key(KEY_ESCAPE)
	await _key(KEY_D)
	await _key(KEY_1)
	var question: String = game.dialogue_line()
	for answer in ["Kind", "Frank", "Cruel"]:
		if not question.contains(answer):
			return _fail("missing reply to the ghost " + question)
	await _shot("bronze_question")
	await _key(KEY_1)
	await _key(KEY_ESCAPE)
	await _key(KEY_D)
	await _key(KEY_4)
	if not game.dialogue_line().contains("Release"):
		return _fail("no farewell after the promise")
	await _key(KEY_2)
	if not game.whisperer_line("").begins_with("none") or game.screen_line() == "dialogue":
		return _fail("releasing a companion should end the conversation")
	await _finish()

func _run_haunt() -> void:
	await _key(KEY_ENTER)
	await _keys(KEY_DOWN, 4)
	await _key(KEY_ENTER)
	var stair: Vector2i = game.stand_by_maze_stair()
	if stair.x < 0:
		return _fail("the field has a way down to the maze")
	await _key(KEY_L)
	await _walk_to(stair, 4)
	if not game.state_line().contains(" at 2,"):
		return _fail("the stair leads down to the maze")
	if game.whisperer_line("") != "none zone %s " % _zone():
		return _fail("nothing follows a looter who has taken nothing")
	# A piece that is wanted back: carried off, it brings its owner.
	game.whisperer_line("piece")
	await _key(KEY_COMMA)
	var line: String = game.whisperer_line("")
	print("followed: ", line)
	if line.begins_with("none"):
		return _fail("a wanted piece carried off brings a whisperer")
	if not line.contains("seen true"):
		return _fail("the whisperer can be seen")
	if game.has_light() and line.contains(" away 1 "):
		return _fail("with a light burning it keeps to the edge of it")
	await _shot("140_whisperer")
	# It follows out of the district, and tells of the next one.
	var first := _zone()
	for what in ["mold", "bone_walker", "rat_pack", "shambler", "ghoul", "grave_beetle"]:
		game.dread_line(0)
		if game.stand_by_haunt(what).x < 0:
			continue
		if _zone() != first and _zone() != "0":
			break
	print("district ", first, " to ", _zone(), " | ", game.state_line())
	if _zone() == first:
		return _fail("the maze has more than one district to walk into")
	await _key(KEY_KP_5)
	line = game.whisperer_line("")
	if line.begins_with("none"):
		return _fail("it follows the piece out of the district")
	var told := false
	for i in 80:
		game.dread_line(0)
		if game.whisperer_line("speak").ends_with(" true"):
			told = true
			break
	if not told:
		return _fail("sooner or later it says something true of the place")
	if not game.log_markup().contains("[color=#8fd6c4]"):
		return _fail("what it says is in the whisper colour")
	print("log: ", game.log_markup())
	await _shot("141_whisper_in_the_log")
	# Past three quarters of nerve the older lines tremble and grey; the
	# newest stands still.
	var nerve := int(game.dread_line(-1).split(" ")[3])
	print("haunted: ", game.dread_line(nerve))
	var shaken: String = game.log_markup()
	if not shaken.contains("[shake") or shaken.get_slice("\n", shaken.count("\n")).contains("[shake"):
		return _fail("dread unsettles the older lines of the log and not the newest")
	await _shot("141a_dread_in_the_log")
	game.dread_line(0)
	if game.log_markup().contains("[shake"):
		return _fail("a steady looter reads the log steady")
	# Laid back where it was given, the piece takes its owner with it.
	if game.state_line().contains("playing true"):
		line = game.whisperer_line("back")
		print("laid back: ", line)
		if not line.begins_with("none"):
			return _fail("it goes when the piece is laid back in its tomb")
		await _shot("142_laid_back")
	await _finish()

func _zone() -> String:
	# The district the looter stands in, from the whisperer's line.
	var line: String = game.whisperer_line("")
	var words := line.split(" ")
	return words[words.find("zone") + 1]

func _run_dread() -> void:
	await _key(KEY_ENTER)
	await _keys(KEY_DOWN, 4)
	await _key(KEY_ENTER)
	var stair: Vector2i = game.stand_by_maze_stair()
	if stair.x < 0:
		return _fail("the field has a way down to the maze")
	await _key(KEY_L)
	await _walk_to(stair, 4)
	if not game.state_line().contains(" at 2,"):
		return _fail("the stair leads down to the maze")
	# Nerve gone: the looter runs without being told to.
	if game.state_line().contains("playing true"):
		var before: String = game.state_line()
		print(game.dread_line(99))
		await _key(KEY_KP_5)
		var line: String = game.dread_line(-1)
		print("broke: ", line)
		if line.ends_with("panic 0") and not line.contains("haunted"):
			return _fail("dread at Nerve breaks the looter")
		await _shot("132_panic")
		for i in 40:
			await get_tree().process_frame
		await _shot("133_after_the_panic")
		print("ran ", before, " | ", game.state_line(), " | ", game.dread_line(-1))
	var seen := 0
	for what in ["stone_warden", "wight", "mourning_shade", "masked_dead"]:
		if not game.state_line().contains("playing true"):
			break
		game.dread_line(0)
		var at: Vector2i = game.stand_by_haunt(what)
		if at.x < 0:
			# This field's districts have none: set one down to look at.
			print("no ", what, " in this field")
			at = game.raise_haunt(what)
			if at.x >= 0:
				at = game.stand_by_haunt(what)
		if at.x < 0:
			continue
		seen += 1
		await _key(KEY_KP_5)
		await _shot("130_" + what)
		if what == "masked_dead":
			var took: bool = game.do_in_reach("Take the mask")
			print("took the mask: ", took)
			if not took:
				return _fail("the mask can be lifted from the masked dead")
			await _key(KEY_KP_5)
			await _shot("131_mask_taken")
		else:
			await _keys(KEY_KP_5, 2)
		print(what, " at ", at, " | ", game.state_line(), " | ", game.dread_line(-1))
	if seen < 3:
		return _fail("the maze holds the guarding dead of the third depth")
	await _finish()

func _hand(line: String, n: int) -> String:
	# The nth hired hand's part of the game's hired line.
	return line.get_slice(" | ", n)

func _run_hired() -> void:
	await _key(KEY_ENTER)
	await _key(KEY_ENTER)
	var line: String = game.hired_line()
	print("in camp: ", line)
	if not line.begins_with("hands 0 out 0"):
		return _fail("nobody is hired before the looter asks")
	# A thief's thirty silver buys a torchbearer for the day.
	var purse := _silver("purse")
	if not game.deal_at_post("Hire a torchbearer"):
		return _fail("the hiring post has a torchbearer to hire")
	line = game.hired_line()
	print("hired: ", line, " | ", game.silver_line())
	if not line.begins_with("hands 1 out 1") or _silver("purse") != purse - 50:
		return _fail("a torchbearer hires on for five silver, paid in advance")
	await _shot("180_hired_at_the_post")
	await _key(KEY_ESCAPE)
	# No man-at-arms comes to a camp without a palisade.
	if game.deal_at_post("Hire a man-at-arms") and game.hired_line().begins_with("hands 2"):
		return _fail("men-at-arms wait for the palisade")
	await _key(KEY_ESCAPE)
	# Out to the barrows together.
	game.restock_line("post")
	if not game.do_in_reach("Take the trail") or not game.silver_line().contains("camp false"):
		return _fail("the trail leads to the barrows")
	line = game.hired_line()
	print("on the field: ", line)
	var far := _band_number(_hand(line, 1), "far")
	if far < 0 or far > 5:
		return _fail("the torchbearer walks the trail with the looter")
	# Down into a mound that stands open, with no light of the looter's own.
	var open_mound: Vector2i = game.mound_near("plundered")
	# This is not about what lairs there: the shamblers are taken off the field.
	game.deep_line("shambler", true)
	await _walk_to(open_mound + Vector2i(0, 2), 400)
	await _walk_to(open_mound, 6)
	if not game.state_line().contains(" at 1,"):
		return _fail("the mouth leads down")
	await _keys(KEY_KP_5, 6)
	line = game.hired_line()
	print("below: ", line, " | light of their own: ", game.has_light())
	far = _band_number(_hand(line, 1), "far")
	if far < 0 or far > 4:
		return _fail("the torchbearer comes down after the looter")
	if game.has_light():
		return _fail("the looter carries no light of their own")
	await _shot("181_by_the_torchbearers_light")
	# The orders list, and an order given from it.
	await _key(KEY_O)
	await _shot("182_orders")
	if not game.hired_line().contains("list true"):
		return _fail("O opens the orders")
	await _key(KEY_ESCAPE)
	var turn := int(game.state_line().get_slice(" turn ", 1).get_slice(" ", 0))
	if not game.order_hand("wait here"):
		return _fail("a hand can be told to wait")
	line = game.hired_line()
	print("told to wait: ", line, " | ", game.state_line())
	if not _hand(line, 1).contains(" Wait "):
		return _fail("the torchbearer waits where told")
	if int(game.state_line().get_slice(" turn ", 1).get_slice(" ", 0)) != turn + 2:
		return _fail("an order is two turns")
	await _key(KEY_ESCAPE)
	# Something for them to carry.
	if not game.order_hand("carry this"):
		print("not beside them to hand anything over: ", game.hired_line())
	await _shot("183_the_pack")
	await _key(KEY_I)
	if not game.state_line().contains("playing true"):
		return _fail("the pack closes and the game goes on")
	if not game.order_hand("follow me"):
		return _fail("a hand can be told to follow again")
	await _key(KEY_ESCAPE)
	# Home, and paid off.
	game.restock_line("post")
	# Whatever had hold of the looter below has to lose them first.
	for i in 12:
		if game.do_in_reach("Take the trail") and game.silver_line().contains("visit 2 camp true"):
			break
		await _key(KEY_KP_5)
	if not game.silver_line().contains("visit 2 camp true"):
		return _fail("the trail leads home")
	line = game.hired_line()
	print("home: ", line)
	print("log: ", game.log_markup())
	if not line.begins_with("hands 1 out 0") or not _hand(line, 1).contains("Roll") or _band_number(_hand(line, 1), "trips") != 1:
		return _fail("the torchbearer comes home, is paid off and has one expedition behind them")
	await _shot("184_home_with_the_hand")
	await _finish()


func _run_deep() -> void:
	await _key(KEY_ENTER)
	await _keys(KEY_DOWN, 4)
	await _key(KEY_ENTER)
	var stair: Vector2i = game.stand_by_maze_stair()
	if stair.x < 0:
		return _fail("the field has a way down to the maze")
	await _key(KEY_L)
	await _walk_to(stair, 4)
	if not game.state_line().contains(" at 2,"):
		return _fail("the stair leads down to the maze")
	game.dread_line(0)
	# A ceiling prop: knocked out, the roof comes down on the far side.
	var prop: Vector2i = game.stand_prop()
	if prop.x < 0:
		return _fail("there is room for a ceiling prop by the looter")
	await _key(KEY_KP_5)
	await _shot("190_ceiling_prop")
	if not game.do_in_reach("Knock out"):
		return _fail("a ceiling prop can be knocked out with a pickaxe")
	# The work runs by itself.
	for i in 4:
		await get_tree().process_frame
	await _snap("191_prop_half_out")
	await _shot("192_roof_down")
	if game.do_in_reach("Knock out"):
		return _fail("the prop is gone once the roof is down")
	# The wraith and the bone heap, to look at.
	for what in ["wraith", "bone_heap"]:
		if not game.is_alive():
			return _fail("the looter lives to look at the " + what)
		game.dread_line(0)
		if game.raise_haunt(what).x < 0:
			return _fail("there is room for a " + what)
		await _keys(KEY_KP_5, 2)
		await _shot("196_" + what)
		print(what, ": ", game.deep_line(what, false), " | ", game.state_line())
		if not game.deep_line(what, true).ends_with("none"):
			return _fail("the " + what + " can be taken off the field")
	# The blood-bound: an aimed edge cuts the thread, and the thrall talks.
	game.dread_line(0)
	if game.raise_haunt("blood_bound").x < 0:
		return _fail("there is room for a thrall by the looter")
	await _key(KEY_KP_5)
	await _shot("193_blood_bound")
	var line: String = game.deep_line("blood_bound", false)
	for i in 40:
		if line.contains("freed") or not game.is_standing():
			break
		if not game.do_in_reach("Aim"):
			await _key(KEY_KP_5)
		await get_tree().process_frame
		line = game.deep_line("blood_bound", false)
	print("thrall: ", line, " | ", game.state_line())
	# The thrall strikes hard, and a looter who dies of it has still had
	# a fair fight: the core tests hold the rule itself.
	if not game.is_standing():
		print("the looter fell before the thread was cut")
	else:
		if not line.contains("freed"):
			return _fail("an aimed edge cuts the thread of the blood-bound")
		await _shot("194_thread_cut")
		if not game.do_in_reach("Question"):
			return _fail("a thrall cut loose can be questioned")
		await _shot("195_questioned")
		if not game.deep_line("blood_bound", false).ends_with("none"):
			return _fail("the questioned thrall goes for the daylight")
	await _finish()


func _run_lord() -> void:
	await _key(KEY_ENTER)
	await _keys(KEY_DOWN, 4)
	await _key(KEY_ENTER)
	var line: String = game.lord_line()
	print("at the start: ", line)
	if line == "no lord":
		return _fail("the field has a barrow lord")
	# The stone near its hall tells its name and its bane.
	if not game.go_to_lord("stone"):
		return _fail("the lord has a testament stone that can be stood by")
	await _key(KEY_L)
	await _key(KEY_KP_5)
	line = game.lord_line()
	print("at the stone: ", line)
	if not line.contains("name true known true"):
		return _fail("reading the stone gives the lord's name and bane")
	await _shot("200_testament")
	# Inside the hall the slab drops behind the looter.
	if not game.go_to_lord("hall"):
		return _fail("the lord's hall has a doorway")
	game.dread_line(0)
	await _key(KEY_KP_5)
	await _shot("201_in_the_hall")
	for i in 30:
		line = game.lord_line()
		if line.contains("sealed true") or not game.state_line().contains("playing true"):
			break
		await _key(KEY_KP_5)
	print("in the hall: ", line, " | ", game.state_line())
	if not line.contains("sealed true"):
		return _fail("the lord wakes and the slab drops")
	if not line.ends_with("slabs 1"):
		return _fail("a slab stands in the doorway")
	await _shot("202_shut_in")
	await _finish()


# The puzzle vaults of a field: gifts on an altar in the painted order,
# two levers, and the door that opens to the dark.
func _run_puzzles() -> void:
	await _key(KEY_ENTER)
	await _keys(KEY_DOWN, 4)
	await _key(KEY_ENTER)
	var line: String = game.puzzle_line()
	print("at the start: ", line)
	# A field has about five vaults and there are six kinds: the ones
	# this field went without are laid now.
	if not game.puzzle_of_each():
		return _fail("a vault of every kind finds a room in the maze")
	line = game.puzzle_line()
	print("with every kind: ", line)
	for kind in ["offering", "dark", "levers", "gaze", "plinth", "name"]:
		if line.contains(kind + " 0"):
			return _fail("the field has a vault of every kind: " + kind)
	# The painting, and the gifts laid wrong and then right.
	if not game.go_to_puzzle("offering", "painting"):
		return _fail("the offering puzzle has a painting that can be stood by")
	_alone_deep()
	game.dread_line(0)
	if not game.has_light():
		await _key(KEY_L)
	await _key(KEY_KP_5)
	if not game.do_in_reach("Study the painting"):
		return _fail("the painting can be studied")
	await _shot("240_painting")
	if not game.go_to_puzzle("offering", "altar"):
		return _fail("the altar can be stood by")
	if not game.lay_gifts(false):
		return _fail("the gifts lie about the district")
	if not game.do_in_reach("Make the offering"):
		return _fail("an offering can be made")
	line = game.puzzle_line()
	print("a wrong row: ", line)
	if not line.contains("open false") or not line.contains("wrong 1"):
		return _fail("a wrong row opens nothing and is counted")
	game.dread_line(0)
	game.lay_gifts(true)
	game.do_in_reach("Make the offering")
	line = game.puzzle_line()
	print("the right row: ", line)
	if not line.contains("nearest offering; open true; solved true"):
		return _fail("the painted order opens the vault")
	await _shot("241_offering")
	game.go_to_puzzle("offering", "door")
	await _key(KEY_KP_5)
	await _shot("242_vault_open")
	# Two levers: one alone grinds; the other in time lifts the grate.
	if not game.go_to_puzzle("levers", "lever0"):
		return _fail("the lever puzzle has a first lever")
	_alone_deep()
	game.dread_line(0)
	await _key(KEY_KP_5)
	if not game.do_in_reach("Pull the lever"):
		return _fail("a lever can be pulled")
	line = game.puzzle_line()
	print("one lever: ", line)
	if not line.contains("nearest levers; open false") or not line.contains("pulled true"):
		return _fail("one lever alone starts the grinding and opens nothing")
	await _shot("243_lever")
	game.go_to_puzzle("levers", "lever1")
	game.do_in_reach("Pull the lever")
	line = game.puzzle_line()
	print("both levers: ", line)
	if not line.contains("open true; solved true"):
		return _fail("the second lever in time lifts the grate")
	game.go_to_puzzle("levers", "door")
	await _key(KEY_KP_5)
	await _shot("244_grate_up")
	# The closed eye: shut under a light, open after ten turns of dark.
	if not game.go_to_puzzle("dark", "door"):
		return _fail("the dark puzzle has a door")
	_alone_deep()
	game.dread_line(0)
	if not game.has_light():
		await _key(KEY_L)
	if not game.has_light():
		return _fail("there is a light to stand before the door with")
	for i in 12:
		await _key(KEY_KP_5)
	line = game.puzzle_line()
	print("with a light: ", line)
	if not line.contains("nearest dark; open false"):
		return _fail("the door stays shut while a light burns")
	game.do_in_reach("Read the lintel")
	await _shot("245_closed_eye")
	# A draught may have taken the torch already; L would light it again.
	if game.has_light():
		await _key(KEY_L)
	if game.has_light():
		return _fail("the light can be put out")
	for i in 11:
		game.dread_line(0)
		await _key(KEY_KP_5)
	line = game.puzzle_line()
	print("in the dark: ", line)
	if not line.contains("open true; solved true"):
		return _fail("ten turns of dark open the door")
	game.dread_line(0)
	await _key(KEY_L)
	await _key(KEY_KP_5)
	line = game.puzzle_line()
	print("with the light back: ", line)
	if not line.contains("open false"):
		return _fail("light shuts the door again")
	await _shot("246_shut_again")
	if not await _run_gaze():
		return
	if not await _run_plinth():
		return
	if not await _run_name():
		return
	await _finish()

# The numbers after a word in a puzzle line: "facing 3 0 5; want ..."
func _numbers(line: String, word: String) -> Array:
	var out := []
	var from := line.find(word + " ")
	if from < 0:
		return out
	var rest := line.substr(from + word.length() + 1)
	for part in rest.split(";")[0].split(" ", false):
		out.append(int(part))
	return out

# Statues on drums: the line in the floor, then each turned to it.
func _run_gaze() -> bool:
	if not game.go_to_puzzle("gaze", "mosaic"):
		_fail("the gaze puzzle has a mosaic under the dust")
		return false
	_alone_deep()
	game.dread_line(0)
	if not game.has_light():
		await _key(KEY_L)
	var line: String = game.puzzle_line()
	print("the statues: ", line)
	if not line.contains("mosaic found false; door found false"):
		_fail("the mosaic and the door are hidden at first")
		return false
	for i in 12:
		game.dread_line(0)
		await _key(KEY_E)
		if game.puzzle_line().contains("mosaic found true"):
			break
	if not game.puzzle_line().contains("mosaic found true"):
		_fail("a search by the mosaic turns it up")
		return false
	if not game.work_puzzle("gaze", "mosaic", "Follow the line"):
		_fail("the line in the mosaic can be followed")
		return false
	await _shot("247_mosaic")
	game.go_to_puzzle("gaze", "door")
	await _key(KEY_KP_5)
	await _shot("248_wall_that_is_a_door")
	var facing := _numbers(game.puzzle_line(), "facing")
	var want := _numbers(game.puzzle_line(), "want")
	for i in facing.size():
		for tries in 40:
			facing = _numbers(game.puzzle_line(), "facing")
			if facing[i] == want[i]:
				break
			game.dread_line(0)
			var right: int = (want[i] - facing[i] + 8) % 8
			var label := "Turn the statue to the right" if right <= 4 else "Turn the statue to the left"
			if not game.work_puzzle("gaze", "statue%d" % i, label):
				_fail("a statue can be turned")
				return false
		if i == 0:
			await _shot("249_statue_turned")
	line = game.puzzle_line()
	print("all turned: ", line)
	if not line.contains("nearest gaze; open true; solved true") or not line.contains("door found true"):
		_fail("the statues turned to the one place open the wall there")
		return false
	game.go_to_puzzle("gaze", "door")
	await _key(KEY_KP_5)
	await _shot("250_wall_open")
	return true

# A treasure on a plinth: lifted with a like weight in its place.
func _run_plinth() -> bool:
	if not game.go_to_puzzle("plinth", "plinth"):
		_fail("the plinth puzzle has a plinth")
		return false
	_alone()
	game.deep_line("mourning_shade", true)
	game.dread_line(0)
	if not game.has_light():
		await _key(KEY_L)
	await _key(KEY_KP_5)
	var line: String = game.puzzle_line()
	print("the plinth: ", line)
	if not line.contains("nearest plinth") or not line.contains("done false"):
		_fail("the treasure lies on its plinth")
		return false
	await _shot("251_plinth")
	if not game.lift_treasure(true):
		_fail("the treasure can be lifted")
		return false
	await _key(KEY_KP_5)
	line = game.puzzle_line()
	print("lifted: ", line, " | ", game.state_line())
	if not line.contains("solved true") or not line.contains("wrong 0; weight") or not line.contains("done true"):
		_fail("a like weight in its place keeps the plinth quiet")
		return false
	await _shot("252_plinth_holds")
	return true

# A seal with rings: the name off the walls, set and pressed.
func _run_name() -> bool:
	if not game.go_to_puzzle("name", "door"):
		_fail("the name puzzle has a seal")
		return false
	_alone()
	game.deep_line("mourning_shade", true)
	game.dread_line(0)
	if not game.has_light():
		await _key(KEY_L)
	await _key(KEY_KP_5)
	var line: String = game.puzzle_line()
	print("the seal: ", line)
	await _shot("253_seal_with_rings")
	var carvings: int = _numbers(line, "carvings")[0]
	for i in carvings:
		game.dread_line(0)
		if not game.work_puzzle("name", "carving%d" % i, "Study the carving"):
			_fail("a carving can be studied")
			return false
		if i == 0:
			await _shot("254_carving")
	line = game.puzzle_line()
	if _numbers(line, "read")[0] != carvings:
		_fail("every carving is read once")
		return false
	# One wrong setting is forgiven.
	game.dread_line(0)
	if not game.work_puzzle("name", "door", "Press the seal"):
		_fail("the seal can be pressed")
		return false
	line = game.puzzle_line()
	print("pressed wrong: ", line)
	if not line.contains("open false") or not line.contains("wrong 1"):
		_fail("a wrong name opens nothing and is counted")
		return false
	var names := ["first", "second", "third"]
	var right := _numbers(line, "right")
	for i in right.size():
		for tries in 8:
			if _numbers(game.puzzle_line(), "set")[i] == right[i]:
				break
			game.work_puzzle("name", "door", "Turn the %s ring" % names[i])
	game.dread_line(0)
	game.work_puzzle("name", "door", "Press the seal")
	line = game.puzzle_line()
	print("pressed right: ", line)
	if not line.contains("nearest name; open true; solved true"):
		_fail("the seal set to the name swings in")
		return false
	game.go_to_puzzle("name", "door")
	await _key(KEY_KP_5)
	await _shot("255_seal_open")
	return true


# A hand of the lich in a far field: the jar its name is kept in, and
# the hand itself among its dead.
func _run_hand() -> void:
	await _key(KEY_ENTER)
	await _keys(KEY_DOWN, 4)
	await _key(KEY_ENTER)
	var line: String = game.hand_line()
	print("at the start: ", line)
	if line == "no hand":
		return _fail("a far field has a hand of the lich")
	if not line.contains("stands true") or not line.contains("vessel true"):
		return _fail("the hand stands and its vessel is hidden somewhere")
	# In sight of it, among its dead: it takes notice.
	if not game.go_to_hand("hall"):
		return _fail("the hand can be stood before")
	game.dread_line(0)
	if not game.has_light():
		await _key(KEY_L)
	await _key(KEY_KP_5)
	await _shot("210_before_the_hand")
	for i in 12:
		line = game.hand_line()
		if line.contains("roused true") or not game.state_line().contains("playing true"):
			break
		await _key(KEY_KP_5)
	print("before the hand: ", line, " | ", game.state_line())
	if not line.contains("roused true"):
		return _fail("the hand takes notice of a looter in its sight")
	await _shot("211_roused")
	# The jar is under a flagstone until a search finds it; then it breaks.
	if not game.go_to_hand("vessel"):
		return _fail("the vessel can be stood by")
	# What the hand has sent after the looter is not this test's.
	_alone()
	for what in ["mourning_shade", "urn_swarm", "wight", "stone_warden", "blood_bound", "wraith", "bone_heap"]:
		game.deep_line(what, true)
	game.dread_line(0)
	if game.unique_line().contains("tithe_gate"):
		# The jar stands in the vault of the Tithe Gate, behind a gate
		# that lifts for a tithe.
		if not game.stand_in_unique("tithe_gate bowl"):
			return _fail("there is room by the bowl")
		if not game.lay_tithe() or not game.do_in_reach("Ask the gate"):
			return _fail("the tithe is paid")
		if not game.go_to_hand("vessel"):
			return _fail("the vessel can be stood by in the vault")
		if not game.has_light():
			await _key(KEY_L)
		await _shot("212_the_jar")
		if not game.smash_vessel():
			return _fail("the vessel is there to smash")
	else:
		game.smash_vessel()
		if not game.hand_line().contains("broken false"):
			return _fail("a jar nobody has found cannot be smashed")
		# Searching wants a light, and a wounded looter may need many goes.
		if not game.has_light():
			await _key(KEY_L)
		for i in 64:
			await _key(KEY_E)
			if i % 8 == 7:
				if not game.smash_vessel():
					return _fail("the vessel is there to smash")
				if game.hand_line().contains("broken true"):
					break
		await _shot("212_the_jar")
	await _key(KEY_KP_5)
	line = game.hand_line()
	print("after the jar: ", line, " | ", game.state_line())
	if not line.contains("broken true") or not line.contains("vessel false"):
		return _fail("the vessel breaks")
	await _shot("213_broken")
	await _finish()


# The tombs a near field holds: the Mother's Ear asks its riddle, the
# Weighing Hall's scales are loosed empty, and the Drowned Choir is
# drained.
func _run_unique() -> void:
	await _key(KEY_ENTER)
	await _keys(KEY_DOWN, 4)
	await _key(KEY_ENTER)
	print("tombs: ", game.unique_line())
	var n := 0
	for id in ["mothers_ear", "weighing_hall"]:
		if not game.stand_in_unique(id):
			return _fail("the field has the tomb " + id)
		game.dread_line(0)
		if not game.has_light():
			await _key(KEY_L)
		await _key(KEY_KP_5)
		if not game.unique_line().contains(id + " entered true"):
			return _fail("standing in it is entering " + id + ": " + game.unique_line())
		await _shot("36%d_%s" % [n, id])
		n += 1
	# The ear asks its riddle.
	if not game.stand_in_unique("mothers_ear ear"):
		return _fail("there is room beside the ear")
	if not game.do_in_reach("Listen at the ear"):
		return _fail("the ear can be listened at")
	await _shot("362_the_ear_asks")
	# The scales are loosed empty: every pan kicks up.
	if not game.stand_in_unique("weighing_hall scale"):
		return _fail("there is room beside a scale")
	game.dread_line(0)
	if not game.do_in_reach("Knock the pins"):
		return _fail("a scale can be loosed")
	if not game.unique_line().contains("weighing_hall entered true solved false wrong 1"):
		return _fail("an empty pan is a wrong weighing: " + game.unique_line())
	await _shot("363_the_pans_kick_up")
	# The drowned chapel: the lever under the sign the hymn names lets
	# the water out.
	if not game.stand_in_unique("drowned_choir"):
		return _fail("the field has the drowned choir")
	game.dread_line(0)
	if not game.has_light():
		await _key(KEY_L)
	await _key(KEY_KP_5)
	await _shot("364_drowned_choir")
	if not game.stand_in_unique("drowned_choir lever"):
		return _fail("there is room beside the lever")
	game.dread_line(0)
	if not game.do_in_reach("Pull the lever"):
		return _fail("the lever can be pulled")
	if not game.unique_line().contains("drowned_choir entered true solved true wrong 0"):
		return _fail("the right lever drains the chapel: " + game.unique_line())
	await _key(KEY_KP_5)
	await _shot("366_the_choir_drained")
	await _finish()

# The tombs of a far maze field: the forge's six braziers lit in the
# order cut on its wall, and the tithe gate paid a tenth of all the
# looter carries, with the hand's jar in the vault behind it.
func _run_unique_deep() -> void:
	await _key(KEY_ENTER)
	await _keys(KEY_DOWN, 4)
	await _key(KEY_ENTER)
	print("tombs: ", game.unique_line())
	_alone()
	var n := 5
	for id in ["smith_kings_forge", "tithe_gate"]:
		if not game.stand_in_unique(id):
			return _fail("the field has the tomb " + id)
		game.dread_line(0)
		if not game.has_light():
			await _key(KEY_L)
		await _key(KEY_KP_5)
		if not game.unique_line().contains(id + " entered true"):
			return _fail("standing in it is entering " + id + ": " + game.unique_line())
		await _shot("36%d_%s" % [n, id])
		n += 1
	# The braziers lit one by one in the order of the verse.
	for k in 6:
		if not game.stand_in_unique("smith_kings_forge brazier"):
			return _fail("there is room beside a brazier")
		game.dread_line(0)
		if not game.do_in_reach("Light"):
			return _fail("a brazier can be lit")
	if not game.unique_line().contains("smith_kings_forge entered true solved true wrong 0"):
		return _fail("six braziers in order lift the grate: " + game.unique_line())
	if not game.stand_in_unique("smith_kings_forge gate"):
		return _fail("there is room by the grate")
	await _key(KEY_KP_5)
	await _shot("367_the_forge_burns")
	# The tithe: a tenth of all the looter bears, laid in the bowl.
	if not game.stand_in_unique("tithe_gate bowl"):
		return _fail("there is room by the bowl")
	game.dread_line(0)
	if not game.lay_tithe():
		return _fail("the looter carries enough for a tithe")
	if not game.do_in_reach("Ask the gate"):
		return _fail("the gate can be asked")
	if not game.unique_line().contains("tithe_gate entered true solved true wrong 0"):
		return _fail("a tithe lifts the gate: " + game.unique_line())
	if not game.stand_in_unique("tithe_gate vessel"):
		return _fail("the hand's jar stands in the vault")
	await _key(KEY_KP_5)
	await _shot("368_the_tithe_paid")
	await _finish()

# The chambers drawn whole from Petr's own pictures, the floorless ones
# laid over the ground of the field and of the maze district.
func _run_chambers() -> void:
	await _key(KEY_ENTER)
	await _keys(KEY_DOWN, 4)
	await _key(KEY_ENTER)
	var n := 0
	for picture in ["octagon", "octagon_passage", "hall", "octagon_open", "hall_open"]:
		if not game.stand_in_chamber(picture):
			return _fail("the field has a chamber drawn from " + picture)
		game.dread_line(0)
		if not game.has_light():
			await _key(KEY_L)
		await _key(KEY_KP_5)
		if not game.state_line().contains("playing true"):
			return _fail("the looter stands unharmed in the " + picture)
		await _shot("21%d_%s" % [n, picture])
		n += 1
	# All three sizes must resolve to the same building on either side of the stair.
	for size in ["cairn", "barrow", "great barrow"]:
		var slug: String = size.replace(" ", "_")
		if game.stand_at_crypt(size, false) != size:
			return _fail("missing surface gate for " + size)
		await _shot("215_" + slug + "_gate")
		if game.material != null:
			return _fail("daylight should leave the gate in its original colours")
		if game.get_node("Shadows").visible:
			return _fail("daylight should clear the local light shadows")
		if game.stand_at_crypt(size, true) != size:
			return _fail("missing landing for " + size)
		if not game.has_light():
			await _key(KEY_L)
		await _shot("216_" + slug + "_crypt")
		if not game.stand_in_crypt_octagon(size):
			return _fail("missing eight-sided grave for " + size)
		await _shot("217_" + slug + "_octagon")
	if not await _shadow_follows_torch():
		return _fail("the shadow should fall opposite the torch hand")
	if not await _torch_warms_stone():
		return _fail("torchlight should warm the stone around the looter")
	# Fog closes up behind the gate. The torch and the crypt keep their light.
	game.road_line("fog")
	if game.stand_at_crypt("cairn", false) != "cairn":
		return _fail("no cairn gate for the morning mist")
	await _shot("218_mist_at_the_cairn")
	var mist := game.get_node_or_null("Mist") as ColorRect
	if mist == null or not mist.visible:
		return _fail("the mist should reach the cairn")
	await _keys(KEY_DOWN, 2)
	game.road_line("night")
	if not game.qa_mist_crew():
		return _fail("the cairn needs a torchlit crew for the mist comparison")
	await _shot("219_night_mist")
	if not mist.visible or game.material == null:
		return _fail("night mist should leave the torch burning")
	if not await _mist_covers_figures(mist):
		return _fail("distant figures should fade into the night mist")
	if game.stand_at_crypt("cairn", true) != "cairn":
		return _fail("no crypt under the mist")
	await RenderingServer.frame_post_draw
	if mist.visible:
		return _fail("mist followed the looter below ground")
	await _finish()


# The figures by the cairn wear bright gold. Compare their highlights
# with the same view in clear air, allowing for a change of idle frame.
func _mist_covers_figures(mist: ColorRect) -> bool:
	var fog := get_viewport().get_texture().get_image()
	mist.hide()
	await RenderingServer.frame_post_draw
	var plain := get_viewport().get_texture().get_image()
	mist.show()
	var dump: String = game.qa_dump(6)
	var checked := 0
	for line in dump.split("\n"):
		if not line.begins_with("A ") or not line.ends_with(" seen"):
			continue
		var xy := line.get_slice(" ", 2).split(",")
		var tile := Vector2(int(xy[0]), int(xy[1])) * 32 + Vector2(16, 16)
		var centre := Vector2i(game.get_global_transform_with_canvas() * tile)
		var area := Rect2i(centre - Vector2i(24, 24), Vector2i(48, 48))
		if not Rect2i(Vector2i.ZERO, plain.get_size()).encloses(area):
			continue
		var bright := 0
		var still_bright := 0
		for y in range(area.position.y, area.end.y):
			for x in range(area.position.x, area.end.x):
				var c := plain.get_pixel(x, y)
				if c.r > 0.55 and c.r - c.b > 0.2:
					bright += 1
				c = fog.get_pixel(x, y)
				if c.r > 0.55 and c.r - c.b > 0.2:
					still_bright += 1
		if bright > 100:
			print("Bright gold pixels before and under mist ", bright, " ", still_bright)
			if still_bright > bright * 0.4:
				return false
			checked += 1
	return checked > 0


# Move only the apparent flame. The two patches below the boots should
# take turns being in shadow, well beyond the contact at the feet.
func _shadow_follows_torch() -> bool:
	var layer := game.get_node("Shadows") as Node2D
	var shadow := layer.material as ShaderMaterial
	if not layer.visible or shadow == null:
		return false
	var hand: float = shadow.get_shader_parameter("hand")
	shadow.set_shader_parameter("hand", -0.5)
	await RenderingServer.frame_post_draw
	var from_left := get_viewport().get_texture().get_image()
	shadow.set_shader_parameter("hand", 0.5)
	await RenderingServer.frame_post_draw
	var from_right := get_viewport().get_texture().get_image()
	shadow.set_shader_parameter("hand", hand)
	await RenderingServer.frame_post_draw
	var centre := from_left.get_size() / 2
	var left := 0
	var right := 0
	for y in range(40, 76):
		for x in range(6, 48):
			var p := centre + Vector2i(-x, y)
			if from_left.get_pixelv(p).g - from_right.get_pixelv(p).g > 0.04:
				left += 1
			p.x = centre.x + x
			if from_right.get_pixelv(p).g - from_left.get_pixelv(p).g > 0.04:
				right += 1
	print("Pixels in the looter's shadow on each side ", left, " ", right)
	return left > 40 and right > 40


# Compare the same floor with the torch and with daylight. Skip the moving
# looter in the middle. Checking actual pixels also catches shader errors.
func _torch_warms_stone() -> bool:
	var light := game.material as ShaderMaterial
	if light == null:
		return false
	var warm := get_viewport().get_texture().get_image()
	var sky: float = light.get_shader_parameter("sky")
	light.set_shader_parameter("sky", 1.0)
	await RenderingServer.frame_post_draw
	var plain := get_viewport().get_texture().get_image()
	light.set_shader_parameter("sky", sky)
	var centre := warm.get_size() / 2
	var changed := 0
	for y in range(-48, 48, 2):
		for x in range(48, 128, 2):
			var p := centre + Vector2i(x, y)
			var diff := warm.get_pixelv(p) - plain.get_pixelv(p)
			if diff.r - diff.b > 0.05:
				changed += 1
	return changed > 200


# Food and water: a dawn takes the day's ration and water from the pack;
# with none the looter goes hungry, then thirsty; a ration eaten, a skin
# filled at a pool and drunk from put it right.
func _run_provisions() -> void:
	await _key(KEY_ENTER)
	_alone()
	game.dread_line(0)
	var line: String = game.provisions_line("")
	print("at the start: ", line)
	if not line.contains("rations 1") or not line.contains("water 4"):
		return _fail("a looter sets out with a ration and a full skin: " + line)
	game.provisions_line("dawn")
	line = game.provisions_line("dawn")
	print("two dawns on: ", line)
	if not line.contains("hunger 0 thirst 0") or not line.contains("water 3 rations 0"):
		return _fail("the second dawn takes the pack's ration and a day's water: " + line)
	line = game.provisions_line("dawn")
	print("a dawn with no food: ", line)
	if not line.contains("hunger 1 thirst 0"):
		return _fail("a dawn with nothing to eat is a hungry one: " + line)
	await _key(KEY_KP_5)
	await _shot("370_hungry")
	game.provisions_line("empty")
	line = game.provisions_line("dawn")
	print("a dry dawn: ", line)
	if not line.contains("hunger 2 thirst 1"):
		return _fail("a dawn with nothing to drink is a thirsty one: " + line)
	game.dread_line(0)
	await _key(KEY_KP_5)
	await _shot("371_hungry_and_thirsty")
	if not game.hand_item("rations", 1):
		return _fail("a ration can be handed over")
	if not game.do_make("Eat a ration"):
		return _fail("a ration can be eaten")
	game.provisions_line("water")
	if not game.do_make("Fill the waterskin"):
		return _fail("the skin can be filled at the pool")
	if not game.do_make("Drink from the waterskin"):
		return _fail("the skin can be drunk from")
	line = game.provisions_line("")
	print("fed and watered: ", line)
	if not line.contains("hunger 0 thirst 0 ate true drank true water 3"):
		return _fail("eating and drinking end hunger and thirst: " + line)
	await _key(KEY_KP_5)
	await _shot("372_fed_and_watered")

# The dead (14b): a wight hunting a cup the looter carries is spoken
# with, and given its cup back; it goes home and leaves the looter be.
func _run_dead() -> void:
	await _key(KEY_ENTER)
	_alone()
	game.dread_line(0)
	var line: String = game.dead_line("wight")
	print("a wight after its cup: ", line)
	if not line.contains("wight Hunting speak true") or not line.contains("carried 1"):
		return _fail("a wight hunts the looter for its cup and can be spoken to: " + line)
	await _shot("464_a_wight_claims_its_cup")
	line = game.dead_line("talk")
	print("speaking with it: ", line)
	if not line.contains("talking true"):
		return _fail("the talk opens: " + line)
	await _shot("465_speaking_with_the_wight")
	line = game.dead_line("give")
	print("given back: ", line)
	if not line.contains("carried 0") or line.contains("Hunting"):
		return _fail("given its cup, it stops hunting: " + line)
	for n in 4:
		await _key(KEY_KP_5)
	line = game.dead_line("")
	print("four turns on: ", line)
	if line.contains("Hunting"):
		return _fail("paid back, it leaves the looter be: " + line)
	await _shot("466_the_wight_goes_home")

# Tools (14b): the climbing and looking gear in the pack; the finch
# falls quiet two tiles short of a gas trap; a parted rope is spliced.
func _run_gear() -> void:
	await _key(KEY_ENTER)
	_alone()
	game.dread_line(0)
	var line: String = game.gear_line("kit")
	print("the gear: ", line)
	if not line.contains("grapnel true tackle true mirror true finch true") or not line.contains("parted 1"):
		return _fail("the kit is in the pack: " + line)
	await _key(KEY_I)
	if game.screen_line() != "pack":
		return _fail("I opens the pack")
	await _shot("467_climbing_and_looking_gear")
	await _key(KEY_I)
	game.gear_line("gas")
	await _key(KEY_KP_5)
	line = game.gear_line("")
	print("gas in the floor: ", line)
	if not line.contains("hushed 1"):
		return _fail("the finch falls quiet by hidden gas: " + line)
	await _shot("468_the_finch_falls_quiet")
	var ropes := int(line.get_slice("rope ", 1))
	line = game.gear_line("splice")
	print("spliced: ", line)
	if not line.contains("parted 0") or int(line.get_slice("rope ", 1)) != ropes + 1:
		return _fail("the parted rope is spliced whole: " + line)

# The later rites and a teacher at camp (14b): the witch teaches a rite of
# the book for silver, once a visit; the seven later rites on the rites
# screen; grave-sight shows what lies behind a wall; called bones stand
# beside the looter; the long sleep lays the risen of a room down.
func _run_later() -> void:
	await _key(KEY_ENTER)
	_alone()
	game.dread_line(0)
	var line: String = game.later_line("witchcraft")
	line = game.later_line("camp")
	if not game.deal_with("witch", "Learn Eternal Flame"):
		return _fail("the witch lists a lesson in Eternal Flame")
	line = game.later_line("")
	print("a lesson: ", line)
	if not line.contains("lesson true"):
		return _fail("the witch teaches the rite: " + line)
	await _shot("469_the_witch_teaches_a_rite")
	if game.deal_with("witch", "Learn Ward the Threshold"):
		if game.later_line("").contains("known 3"):
			return _fail("only one lesson a visit")
	await _key(KEY_ESCAPE)
	line = game.later_line("learn")
	line = game.later_line("crypt")
	_alone()
	await _key(KEY_KP_5)
	await _key(KEY_Z)
	if game.screen_line() != "rites":
		return _fail("Z opens the rites: " + game.screen_line())
	await _shot("470_the_later_rites")
	await _key(KEY_ESCAPE)
	line = game.later_line("")
	var before := int(line.get_slice("seen ", 1))
	line = game.later_line("grave")
	print("grave-sight: ", line)
	if not line.contains("grave true") or int(line.get_slice("seen ", 1)) <= before:
		return _fail("grave-sight shows more than the eye: " + line)
	await _shot("471_grave_sight_through_the_wall")
	line = game.later_line("bones")
	print("the bones called: ", line)
	if not line.contains("called true"):
		return _fail("the bones stand beside the looter: " + line)
	await _key(KEY_KP_5)
	await _shot("472_the_bones_called_up")
	line = game.later_line("raise")
	if int(line.get_slice("awake ", 1)) < 2:
		return _fail("two risen stand near for the long sleep: " + line)
	line = game.later_line("sleep")
	print("the long sleep: ", line)
	if int(line.get_slice("awake ", 1)) != 0:
		return _fail("the long sleep lays them all down: " + line)

# The interface over the map (14c): the strip of bars, the hand bar and
# the minimap; key 1 draws the knife at the belt into a hand, key 2 uses
# the draught; the minimap gives way to the pack; dread at the edges.
func _run_hud() -> void:
	await _key(KEY_ENTER)
	_alone()
	game.dread_line(0)
	var line: String = game.hud_line("fill")
	print("the hands: ", line)
	if not line.contains("belt 2") or not line.contains("mini true"):
		return _fail("a knife and a draught at the belt, the minimap shown: " + line)
	await _key(KEY_KP_5)
	await _shot("473_bars_hands_and_minimap")
	var dress: String = game.dress_line()
	print("dressed: ", dress)
	if not dress.begins_with("~man_") or not dress.contains("held_dagger"):
		return _fail("the thief is laid together with the dagger in hand: " + dress)
	await _key(KEY_1)
	await _key(KEY_KP_5)
	line = game.hud_line("")
	print("key 1: ", line)
	if not line.contains("belt 1") or not line.contains("knife"):
		return _fail("key 1 draws the knife into a hand: " + line)
	await _key(KEY_I)
	await _key(KEY_KP_5)
	line = game.hud_line("")
	if not line.contains("mini false"):
		return _fail("the minimap gives way to the pack: " + line)
	await _key(KEY_I)
	game.dread_line(9)
	await _key(KEY_KP_5)
	await _shot("474_dread_at_the_edges")
	game.dread_line(0)
	line = game.hud_line("work")
	print("work: ", line)
	if line.contains("work none"):
		return _fail("breaking a bricked wall shows the work bar: " + line)
	await _snap("475_the_work_bar")

# The road and the weather (14b): the first day is clear; fog shuts the
# barrows in to six tiles; rain is told at dawn; footpads on the trail;
# the barrows by night send something, or a sign of it.
func _run_road() -> void:
	await _key(KEY_ENTER)
	_alone()
	game.dread_line(0)
	game.road_line("out")
	await _key(KEY_KP_5)
	var line: String = game.road_line("")
	print("the first day: ", line)
	if not line.contains("weather clear here clear sight 24 day 0"):
		return _fail("the first day is clear and the looter stands under it: " + line)
	# The colour of the hour and the shadows of the clouds lie on a layer of
	# their own, which a day of fog does not have. This is about the fog.
	var sky := game.get_node_or_null("Sky") as ColorRect
	if sky == null or not sky.visible:
		return _fail("a clear day has its sky")
	sky.hide()
	await RenderingServer.frame_post_draw
	var clear := get_viewport().get_texture().get_image()
	line = game.road_line("fog")
	print("a day of fog: ", line)
	if not line.contains("here fog sight 6"):
		return _fail("fog shuts the sight in to six: " + line)
	await _key(KEY_KP_5)
	await _shot("460_fog_on_the_barrows")
	var mist := game.get_node_or_null("Mist") as ColorRect
	if mist == null or not mist.visible or mist.mouse_filter != Control.MOUSE_FILTER_IGNORE:
		return _fail("mist should cover the moor and let clicks through")
	# The trailhead is five tiles from the western boundary. Look through
	# the mist beyond it, away from HUD elements and moving sprites.
	var first := get_viewport().get_texture().get_image()
	var grass := Rect2i(first.get_size() / 2 + Vector2i(38, -6), Vector2i(16, 12))
	if first.get_region(grass).get_data() != clear.get_region(grass).get_data():
		return _fail("the grass at the looter's feet should keep its colours")
	await get_tree().create_timer(0.55).timeout
	await RenderingServer.frame_post_draw
	var later := get_viewport().get_texture().get_image()
	var changed := 0
	for y in range(160, 560, 8):
		for x in range(32, 224, 8):
			if first.get_pixel(x, y) != later.get_pixel(x, y):
				changed += 1
	if changed < 80:
		return _fail("the banks should drift while the looter stands still")
	line = game.road_line("rain")
	print("a day of rain: ", line)
	if not line.contains("here rain sight 24"):
		return _fail("rain does not shut the sight in: " + line)
	await _key(KEY_KP_5)
	await _shot("461_rain_on_the_barrows")
	if mist.visible:
		return _fail("the mist should lift when the rain comes")
	game.road_line("trail 1")
	await _key(KEY_KP_5)
	await _shot("462_footpads_on_the_trail")
	line = game.road_line("night")
	print("the barrows by night: ", line)
	if not line.contains("night true"):
		return _fail("the night check runs on the surface after dark: " + line)
	await _shot("463_the_barrows_by_night")

# The first act of the story on a new looter of the region: every beat
# of it fires, once, by its own condition.
# The four threads of lore (13c): three pieces of each pay out, six pay
# again; her letter read from the pack; her sister spoken of; the Wyrm's
# whole name said to its face.
func _run_threads() -> void:
	await _key(KEY_ENTER)
	await _decline_guide()
	await _key(KEY_ENTER)
	_alone()
	await _key(KEY_KP_5)
	var line: String = ""
	for n in 3:
		for t in ["Builders", "Goddess", "Wyrm"]:
			line = game.threads_line(t)
			if line.begins_with("could not"):
				return _fail("a piece of " + t + " to read: " + line)
	print("three of each: ", line)
	for t in ["Builders 3 paid 1", "Goddess 3 paid 1", "Wyrm 3 paid 1"]:
		if not line.contains(t):
			return _fail("three pieces pay once: " + line)
	await _shot("390_three_pieces_of_each")
	# Her letter, from a looter's coat.
	line = game.threads_line("letter")
	print("a letter: ", line)
	if not line.contains("Letters 1 paid 0"):
		return _fail("the letter goes in the journal: " + line)
	await _shot("391_her_letter")
	for n in 2:
		game.threads_line("Letters")
	game.story_line("camp")
	if not game.deal_with("patron", "Speak of her sister"):
		return _fail("three of her letters give something to say to her")
	await _shot("392_speaking_of_her_sister")
	await _key(KEY_ESCAPE)
	for n in 3:
		for t in ["Builders", "Goddess", "Wyrm", "Letters"]:
			game.threads_line(t)
	line = game.threads_line("")
	print("six of each: ", line)
	for t in ["Builders 6 paid 2", "Goddess 6 paid 2", "Wyrm 6 paid 2", "Letters 6 paid 2", "name Vas karul Oth Meneth"]:
		if not line.contains(t):
			return _fail("six pieces pay again, and the name is whole: " + line)
	game.show_journal()
	await _shot("393_the_journal_with_the_whole_name")
	await _key(KEY_ESCAPE)
	# The creature journal: a page filled by each of its four routes.
	for route in ["heard", "told", "seen", "fallen"]:
		line = game.pages_line("bone_walker", route)
	game.pages_line("ghoul", "told")
	print("creature pages: ", line)
	if not line.contains("bone_walker 4 whole") or not game.pages_line("", "").contains("ghoul 1"):
		return _fail("a page fills by its four routes: " + line)
	game.show_journal()
	await _key(KEY_UP)
	await _key(KEY_UP)
	await _shot("394_a_whole_page_on_the_bone_walker")
	await _key(KEY_ESCAPE)
	line = game.threads_line("wyrm")
	if line.begins_with("could not"):
		return _fail("the Wyrm stands where its name can reach it")
	# Lore at Severe: whether it holds is the dice's business; the unit
	# tests force both ways.
	print("the name said: ", line)
	await _shot("395_the_name_said_to_its_face")


func _run_speakers() -> void:
	await get_tree().process_frame
	await get_tree().process_frame
	await _key(KEY_ENTER)
	await _key(KEY_ENTER)
	await _decline_guide()
	_alone()
	for who in ["Smith", "Fence", "Outfitter", "Keeper", "Diggers", "Bonesetter", "Witch", "Hiring", "Collector", "Goldsmith"]:
		if not game.stand_by_trader(who.to_lower()) or not game.do_in_reach("Talk to"):
			return _fail("could not reach " + who)
		var line: String = game.dialogue_line()
		if not line.contains("Business(" + who + ")") or not line.contains("Confide(" + who + ")"):
			return _fail("wrong speaker for " + who + " " + line)
		if not line.contains("Follow("):
			return _fail("no first meeting with " + who)
		await _key(KEY_DOWN)
		await _key(KEY_DOWN)
		await _shot(who.to_lower())
		await _key(KEY_2)
		if game.dialogue_line() == line or game.dialogue_line().contains("2d6"):
			return _fail("a personal question costs nothing")
		await _key(KEY_2)
		await _key(KEY_3)
		if not game.dialogue_line().contains("2d6"):
			return _fail("missing personal roll at " + who)
		await _key(KEY_2)
		if game.dialogue_line().contains("Confide"):
			return _fail("a personal check can only happen once")
		await _key(KEY_1)
		if not game.silver_line().contains("dealing true"):
			return _fail("service unreachable at " + who)
		await _key(KEY_ESCAPE)
	game.camp_checkpoint(107, 90, 0, 0, false)
	if not game.do_in_reach("Talk to") or game.screen_line() != "dialogue" or not game.dialogue_line().contains("Walker"):
		return _fail("a passing burglar should answer")
	await _shot("on_the_road")
	await _key(KEY_1)
	await _shot("road_reply")
	await _key(KEY_ESCAPE)
	for turn in 48:
		var xy: String = game.market_line().get_slice(" ", 1)
		game.camp_checkpoint(int(xy.get_slice(",", 0)), int(xy.get_slice(",", 1)), 0, 0, false)
		await _key(KEY_KP_5)
		if game.screen_line() == "dialogue":
			if not game.dialogue_line().contains("Walker"):
				return _fail("unexpected street speaker")
			await _shot("hailed")
			await _key(KEY_ESCAPE)
			await _finish()
			return
	_fail("no burglar called out")


func _run_shares(bluff: bool) -> void:
	await get_tree().process_frame
	await get_tree().process_frame
	await _key(KEY_ENTER)
	await _key(KEY_ENTER)
	_alone()
	game.camp_checkpoint(107, 90, 0, 0, false)
	if not game.do_in_reach("Talk to") or not game.dialogue_line().contains("Walker"):
		return _fail("no passing burglar for a share")
	var friendly: bool = game.dialogue_line().contains("Advice")
	await _key(KEY_5 if friendly else KEY_4)
	await _key(KEY_3)
	var asked := 15 if friendly else 20
	var purse := _silver("purse")
	if not game.dialogue_line().contains("JoinForShare(%d)" % asked):
		return _fail("no opening share " + game.dialogue_line())
	await _key(KEY_DOWN)
	await _shot("01_share_terms")
	await _key(KEY_2)
	var result: String = game.dialogue_line()
	if not result.contains("2d6") or result.contains("Haggle") or _silver("purse") != purse:
		return _fail("negotiate a share once at no charge " + result)
	var rate := asked - 5 if result.to_lower().contains("success") else asked
	if not result.contains("JoinForShare(%d)" % rate):
		return _fail("wrong percentage " + result)
	await _shot("02_share_roll")
	await _key(KEY_1)
	if not game.hired_line().contains("Torchbearer Out Follow") or _silver("purse") != purse:
		return _fail("a share should cost no silver up front")
	game.restock_line("post")
	if not game.do_in_reach("Take the trail") or not game.silver_line().contains("camp false"):
		return _fail("take the new partner out")
	if not game.qa_take_silver(20):
		return _fail("pick up twenty silver in the field")
	if not game.qa_take_treasure(scenario == "kept"):
		return _fail("take the grave goods from the field")
	game.restock_line("post")
	if not game.do_in_reach("Take the trail") or not game.silver_line().contains("visit 2 camp true"):
		return _fail("bring the loot back")
	if not game.hired_line().contains("out 0") or not game.hired_line().contains("owed 0"):
		return _fail("the partner should leave without wages")
	var demand: String = game.dialogue_line()
	if not demand.contains("DivideSilver") or not demand.contains("Bluff") or not demand.contains("20 silver"):
		return _fail("the partner should count the coin " + demand)
	await _key(KEY_ESCAPE)
	if demand != game.dialogue_line():
		return _fail("Escape must not skip the division")
	purse = _silver("purse")
	await _shot("02a_coin_demand")
	var due := 2 * rate
	if bluff:
		await _key(KEY_2)
		var answer: String = game.dialogue_line()
		if not answer.contains("2d6") or answer.contains("Bluff"):
			return _fail("a single roll should settle the bluff " + answer)
		await _shot("02b_bluff")
		if answer.contains("Refuse"):
			if _silver("purse") != purse or not answer.contains("Pay"):
				return _fail("a caught cheat still owes the whole amount")
			await _key(KEY_2)
			if not game.hired_line().contains("owed %d shunned 3" % due):
				return _fail("refusal must reach the post " + game.hired_line())
			await _shot("02c_refused")
		elif _silver("purse") != purse - rate:
			return _fail("the partner should accept half after a successful bluff")
		await _key(KEY_ENTER)
		await _finish()
		return
	await _key(KEY_1)
	if _silver("purse") != purse - due or game.dialogue_line().contains("DivideSilver"):
		return _fail("the partner gets the promised cut exactly once")
	await _shot("02b_paid")
	await _key(KEY_ENTER)
	if scenario == "kept":
		game.restock_line("post")
		purse = _silver("purse")
		if not game.do_in_reach("Take the trail"):
			return _fail("reach the signpost")
		var goods: String = game.dialogue_line()
		if not goods.contains("KeepFinds") or not goods.contains("30 silver") or not goods.contains("Bluff"):
			return _fail("demand a cut of unsold finds " + goods)
		await _shot("03_keep")
		await _key(KEY_4)
		if not game.dialogue_line().contains("Appraisal") and not game.dialogue_line().contains("Goods("):
			return _fail("inspect the appraisal " + game.dialogue_line())
		await _shot("04_appraisal")
		await _key(KEY_1)
		if not game.dialogue_line().contains("Give(") or not game.dialogue_line().contains("change"):
			return _fail("show the terms before handing over a piece " + game.dialogue_line())
		await _shot("04a_offer")
		await _key(KEY_1)
		if not game.dialogue_line().contains("KeepFinds"):
			return _fail("return to the demand")
		await _key(KEY_5)
		if not game.silver_line().contains("camp true") or _silver("purse") != purse:
			return _fail("going back to sell is free")
		if not game.do_in_reach("Take the trail") or game.dialogue_line() != goods:
			return _fail("still owed before leaving")
		await _key(KEY_1)
		if _silver("purse") != purse - 3 * rate:
			return _fail("pay for both kept goods just once")
		await _shot("05_keep_paid")
		await _key(KEY_ENTER)
		if not game.do_in_reach("Take the trail") or not game.silver_line().contains("camp false"):
			return _fail("take the trail after buying out the share")
		await _finish()
		return
	game.trade_line("open collector")
	var basket: String = game.trade_line("sell figurine")
	var gross := _band_number(basket, "selling")
	var net := gross - int(gross * rate / 100.0)
	if gross <= 0 or _band_number(basket, "net") != -net:
		return _fail("the counter must deduct the share " + basket)
	await _shot("03_split")
	purse = _silver("purse")
	await _key(KEY_ENTER)
	if _silver("purse") != purse + net:
		return _fail("the split should match the quoted amount")
	await _key(KEY_ESCAPE)
	await _shot("04_paid")
	game.restock_line("post")
	if not game.do_in_reach("Take the trail") or not game.silver_line().contains("camp false"):
		return _fail("a sold find must not be charged again")
	await _finish()


func _run_burglar() -> void:
	await get_tree().process_frame
	await get_tree().process_frame
	await _key(KEY_ENTER)
	await _key(KEY_ENTER)
	await _decline_guide()
	_alone()
	game.camp_checkpoint(107, 90, 0, 0, false)
	if not game.do_in_reach("Talk to") or not game.dialogue_line().contains("Walker"):
		return _fail("no passer-by on the inn road")
	await _shot("01_passer")
	var friendly: bool = game.dialogue_line().contains("Advice")
	await _key(KEY_3 if friendly else KEY_2)
	var purse: String = game.silver_line()
	if not game.dialogue_line().contains("Buy(Torch"):
		return _fail("missing supplies " + game.dialogue_line() + purse)
	await _shot("02_supplies")
	await _key(KEY_1)
	if game.silver_line() == purse or game.dialogue_line().contains("Buy(Torch"):
		return _fail("the torch costs silver and leaves the pack")
	await _key(KEY_3)
	if not game.dialogue_line().contains("Sell(ItemId"):
		return _fail("the burglar should bid on packed goods " + game.dialogue_line())
	await _shot("03_bids")
	purse = game.silver_line()
	await _key(KEY_1)
	if game.silver_line() == purse or game.dialogue_line().contains("Sell("):
		return _fail("sale should pay out once")
	await _keys(KEY_UP, 2)
	await _key(KEY_ENTER)
	await _key(KEY_4 if friendly else KEY_3)
	if not game.dialogue_line().contains("Exchange("):
		return _fail("no rumour swap " + game.dialogue_line())
	var before: String = game.rumour_line("")
	await _key(KEY_1)
	if game.rumour_line("") == before or game.dialogue_line().contains("Exchange("):
		return _fail("exchange must add a rumour once")
	await _shot("04_rumour")
	await _key(KEY_1)
	await _key(KEY_5 if friendly else KEY_4)
	await _key(KEY_DOWN)
	await _shot("05_terms")
	purse = game.silver_line()
	await _key(KEY_2)
	var line: String = game.dialogue_line()
	if not line.contains("2d6") or line.contains("Haggle") or game.silver_line() != purse:
		return _fail("bargain once without paying " + line)
	await _shot("06_bargain")
	await _key(KEY_1)
	if game.screen_line() == "dialogue" or not game.hired_line().contains("Torchbearer Out Follow") or game.silver_line() == purse:
		return _fail("pay for an actual follower " + game.hired_line())
	await _shot("07_joined")
	await _finish()


func _run_dialogue() -> void:
	await get_tree().process_frame
	await get_tree().process_frame
	await _key(KEY_ENTER)
	await _key(KEY_ENTER)
	await _decline_guide()
	_alone()
	game.story_line("fence")
	await _key(KEY_KP_5)
	await _wait_for_guard(false)
	await _key(KEY_ESCAPE)
	if not game.stand_by_trader("patron") or not game.do_in_reach("Talk to"):
		return _fail("cannot speak to the buyer")
	var start: String = game.state_line()
	var line: String = game.dialogue_line()
	if game.screen_line() != "dialogue" or not line.begins_with("the veiled buyer") or not line.contains("burial mask"):
		return _fail("wrong greeting in the red tent " + line)
	for approach in ["StandFirm", "ReadHer", "Flatter", "Negotiate"]:
		if not line.contains(approach):
			return _fail("a checked reply is missing " + line)
	var hover := InputEventMouseMotion.new()
	hover.position = _viewport_point(Vector2(540, 522))
	SHIELD.send(hover)
	await _shot("dialogue_bottom")
	if get_viewport().get_camera_2d().offset.y <= 0:
		return _fail("both speakers should be above the choices")
	await _key(KEY_4)
	line = game.dialogue_line()
	if not line.contains("Empathy: 2d6") or line.contains("Reply(ReadHer)") or game.state_line() != start:
		return _fail("the selected answer must roll once at no cost " + line)
	await _shot("dialogue_answer")
	if line.contains("Further"):
		await _key(KEY_1)
		if game.dialogue_line().contains("2d6"):
			return _fail("a follow-up rolled again")
	await _key(KEY_1)
	if game.dialogue_line().contains("ReadHer") or not game.dialogue_line().contains("StandFirm"):
		return _fail("the question was forgotten")
	await _key(KEY_3)
	if not game.dialogue_line().contains("Guts: 2d6"):
		return _fail("standing firm needs Willpower and Guts")
	await _key(KEY_ESCAPE)
	if game.screen_line() != "none" or get_viewport().get_camera_2d().offset != Vector2.ZERO or not game.do_in_reach("Talk to"):
		return _fail("could not leave and return")
	await _key(KEY_4)
	if not game.dialogue_line().contains("Bargain: 2d6"):
		return _fail("negotiating must roll Bargain " + game.dialogue_line())
	await _key(KEY_ESCAPE)
	game.hand_item("burial mask", 1)
	game.do_in_reach("Talk to")
	await _click(506, 437)
	if not game.dialogue_line().contains("Errand(1)"):
		return _fail("clicking the question should show the handover " + game.dialogue_line())
	await _key(KEY_1)
	if not game.story_line("").contains("errands 1 open 2") or not game.dialogue_line().contains("He squinted"):
		return _fail("the mask was not handed over")
	await _key(KEY_2)
	if game.screen_line() == "dialogue" or not game.silver_line().contains("dealing true"):
		return _fail("business must lead to the buyer's list")
	await _key(KEY_ESCAPE)
	game.options_line("open")
	game.options_line("select 0")
	game.options_line("key Right")
	game.options_line("close")
	game.do_in_reach("Talk to")
	await _shot("dialogue_large")
	await _key(KEY_UP)
	await _key(KEY_ENTER)
	if game.screen_line() != "none" or game.silver_line().contains("dealing true"):
		return _fail("the farewell should leave the tent")
	game.options_line("reset")
	# Once she has shown her face to a looter she likes.
	var talk := preload("res://tests/leads.gd")
	game.story_line("fond")
	game.do_in_reach("Talk to")
	await _shot("dialogue_fond")
	for part in ["didn't come about work", "What was Maelis like", "to that mask", "sit very close", "play a dead man's nose", "You told me you never learned", "Pick up the mask"]:
		if not await talk._say(self, part):
			return _fail("no reply holds '%s': %s" % [part, game.dialogue_line()])
		await _shot("dialogue_" + part.to_lower().replace(" ", "_").replace("'", ""))
	for part in ["something else", "didn't come about work", "always wet", "Move the dry one"]:
		if not await talk._say(self, part):
			return _fail("no reply holds '%s': %s" % [part, game.dialogue_line()])
	await _shot("dialogue_the_dry_chair")
	await _key(KEY_ESCAPE)
	await _key(KEY_U)
	await _key(KEY_UP)
	await _shot("dialogue_journal")
	await _key(KEY_U)
	await _finish()


func _run_story() -> void:
	await _key(KEY_ENTER)
	await _decline_guide()
	await _key(KEY_ENTER)
	_alone()
	await _key(KEY_KP_5)
	var line: String = game.story_line("")
	print("at the start: ", line)
	if not line.begins_with("act 1 fired proclamation ") or not line.contains("mood Stranger"):
		return _fail("a new looter's first turn reads the proclamation: " + line)
	game.show_journal()
	await _shot("370_the_proclamation")
	await _key(KEY_ESCAPE)
	# Two hundred silver through the fence, and the buyer sends for them.
	game.story_line("fence")
	await _key(KEY_KP_5)
	line = game.story_line("")
	print("fenced: ", line)
	if not line.contains("veiled_buyer") or not line.contains("open 1") or not line.contains("mood Asking"):
		return _fail("the buyer calls once the fence has paid out two hundred: " + line)
	await _wait_for_guard(false)
	await _shot("guard")
	await _key(KEY_ESCAPE)
	game.deal_with("patron", "Hand over a burial mask")
	if not game.story_line("").contains("errands 0 open 1"):
		return _fail("no mask, no errand")
	await _shot("371_the_buyer_asks_for_a_mask")
	await _key(KEY_ESCAPE)
	if game.portrait_line() != "portraits/ysveth_veiled":
		return _fail("no early reveal at the red tent")
	await _shot("371a_behind_the_veil")
	game.hand_item("burial mask", 1)
	if not game.deal_with("patron", "Hand over a burial mask"):
		return _fail("the mask is handed over")
	await _key(KEY_ESCAPE)
	game.hand_item("organ jar", 3)
	if not game.deal_with("patron", "Hand over three organ jars"):
		return _fail("the jars are handed over")
	await _shot("372_the_jars_handed_over")
	await _key(KEY_ESCAPE)
	line = game.story_line("")
	print("two errands: ", line)
	if not line.contains("errands 2 open 3") or not line.contains("third_errand") or not line.contains("door true"):
		return _fail("the third errand marks a door in this near field: " + line)
	# Out to the marked mound to copy the name.
	if game.story_line("door").begins_with("could not"):
		return _fail("the looter can be stood by the marked door")
	if not game.do_in_reach("Copy the name"):
		return _fail("the name over the door can be copied")
	await _shot("373_the_name_copied")
	line = game.story_line("")
	if not line.contains("copied true"):
		return _fail("the name is copied: " + line)
	game.story_line("camp")
	if not game.deal_with("patron", "Give her the name"):
		return _fail("the name is given to the buyer")
	await _key(KEY_ESCAPE)
	line = game.story_line("")
	print("three errands: ", line)
	if not line.contains("errands 3 open none strength 3") or not line.contains("mood Waiting"):
		return _fail("three errands done: " + line)
	# Under the ground with the nerve half gone, one of the dead follows.
	if game.story_line("down").begins_with("could not"):
		return _fail("the looter can be stood in a crypt")
	_alone()
	await _key(KEY_L)
	var nerve := int(game.dread_line(-1).get_slice(" of ", 1).get_slice(" ", 0))
	game.dread_line(nerve / 2 + 1)
	await _key(KEY_KP_5)
	line = game.story_line("")
	print("followed: ", line)
	if not line.contains("first_whisperer") or line.contains("follower none"):
		return _fail("one of the dead follows for good: " + line)
	await _shot("374_one_follows")
	# The palisade goes up, and the second act begins.
	game.story_line("palisade")
	await _key(KEY_KP_5)
	line = game.story_line("")
	print("second act: ", line)
	for beat in ["proclamation", "veiled_buyer", "second_errand", "third_errand", "first_whisperer", "act_two"]:
		if line.count(beat) != 1:
			return _fail("every beat of the first act fired once: " + line)
	if not line.begins_with("act 2 "):
		return _fail("the palisade opens the second act: " + line)
	game.show_journal()
	await _shot("375_the_journal_of_the_first_act")
	await _key(KEY_ESCAPE)
	# The third errand taught her Red sight: said in a crypt, the living
	# show through the stone.
	if not game.sorcery_line().contains("red_sight"):
		return _fail("the copied name teaches Red sight: " + game.sorcery_line())
	# A hand of the lich is seen, and she drops her veil.
	game.story_line("hand")
	await _key(KEY_KP_5)
	line = game.story_line("")
	print("unveiled: ", line)
	if not line.contains("buyer_unveils") or not line.contains("open 4") or not line.contains("mood Unveiled"):
		return _fail("with three errands done and a hand seen she unveils: " + line)
	# Her fourth errand: a hand's black jar lifted whole.
	if game.story_line("down").begins_with("could not"):
		return _fail("the looter can be stood in a crypt again")
	_alone()
	if game.story_line("jar").begins_with("could not"):
		return _fail("a black jar can be stood beside the looter")
	if not game.do_in_reach("Lift"):
		return _fail("the black jar is lifted whole while she asks for it")
	await _shot("376_the_black_jar_lifted")
	game.qa_legacy_rites(true)
	game.do_rite("Red sight")
	game.qa_legacy_rites(false)
	await _shot("377_red_sight")
	game.story_line("camp")
	if not game.deal_with("patron", "Give her a black jar"):
		return _fail("the jar is given to her")
	await _shot("378_she_takes_the_jar")
	await _key(KEY_ESCAPE)
	if game.portrait_line() != "portraits/ysveth":
		return _fail("the buyer has lifted her veil")
	await _shot("378a_without_the_veil")
	if not game.do_in_reach("Talk to") or game.screen_line() != "dialogue":
		return _fail("she still speaks after the reveal")
	await _key(KEY_2)
	if not await preload("res://tests/leads.gd")._say(self, "What was Maelis like"):
		return _fail("she can be asked about her sister " + game.dialogue_line())
	if game.dialogue_line().begins_with("the veiled buyer") or not game.dialogue_line().contains("could whistle"):
		return _fail("the sisters' names should be known " + game.dialogue_line())
	await _shot("378b_the_sisters")
	await _key(KEY_ESCAPE)
	line = game.story_line("")
	print("four errands: ", line)
	if not line.contains("errands 4 open 5 strength 4"):
		return _fail("the fourth errand done opens the fifth: " + line)
	if not game.sorcery_line().contains("bind_the_risen"):
		return _fail("the jar teaches Bind the risen: " + game.sorcery_line())
	if not game.deal_with("patron", "Ask for the blood rite"):
		return _fail("after four errands she teaches the blood rite")
	await _key(KEY_ESCAPE)
	if not game.sorcery_line().contains("blood_rite"):
		return _fail("the blood rite is known: " + game.sorcery_line())
	# Her fifth: the piece a barrow lord let fall.
	game.story_line("piece")
	if not game.deal_with("patron", "Give her what the lord let fall"):
		return _fail("the lord's piece is given to her")
	await _key(KEY_ESCAPE)
	# Her sixth: a vault deep in a maze field, left open for her own to
	# empty. The near fields have no maze: out to the middle ring's.
	if game.story_line("walk 8").begins_with("could not"):
		return _fail("the looter walks to the maze field: " + game.region_line(""))
	_alone()
	if game.story_line("vault").begins_with("could not"):
		return _fail("a vault of the maze field can be opened")
	game.story_line("camp")
	if not game.deal_with("patron", "Tell her where the open vault lies"):
		return _fail("the open vault is told to her: " + game.story_line(""))
	await _shot("379_six_errands_done")
	await _key(KEY_ESCAPE)
	line = game.story_line("")
	print("six errands: ", line)
	if not line.contains("errands 6 open none strength 6"):
		return _fail("her strength is raised to six: " + line)
	# The second act is under way: ten days on, the dead of this maze
	# field have woken two districts more, if its maze has a hand.
	var spread: String = game.spread_line("days 10")
	print("spread: ", spread)
	await _shot("379a_the_dead_spread_through_the_maze")
	if game.hand_line().begins_with("no hand"):
		if not spread.contains("restless 0"):
			return _fail("no hand, no spread: " + spread)
	elif spread.contains("restless 0"):
		return _fail("the spread woke a district: " + spread)
	if not spread.contains("end [8:") and not game.hand_line().begins_with("no hand"):
		return _fail("this field's hand is listed for the last fight: " + spread)
	# The Sealkeepers came with her unveiling: their grey tent stands in
	# this field's camp too. Three stones, three mounds sealed.
	line = game.keepers_line("")
	print("keepers: ", line)
	if not line.begins_with("here true trust 0"):
		return _fail("the keepers are in camp: " + line)
	if not game.stand_by_trader("keepers") or not game.do_in_reach("Talk to") or not game.dialogue_line().contains("Business(Keepers)"):
		return _fail("the Sealkeepers should have a conversation of their own")
	await _shot("379a_grey_tent")
	await _key(KEY_ESCAPE)
	if not game.deal_with("keepers", "Take seal-stones"):
		return _fail("the keepers hand out seal-stones")
	await _shot("380_the_sealkeepers")
	await _key(KEY_ESCAPE)
	if not game.keepers_line("").contains("stones 3"):
		return _fail("three seal-stones: " + game.keepers_line(""))
	for n in 3:
		if game.keepers_line("mouth").begins_with("could not"):
			return _fail("an open mound to seal")
		_alone()
		line = game.keepers_line("seal")
		print("sealed: ", line)
		if not line.contains("sealed %d" % (n + 1)):
			return _fail("the mound is sealed: " + line)
		if n == 0:
			await _shot("381_a_mound_sealed")
	# Three of her letters shown to them. Her errands from the second on
	# each left one with the pay, so they are read already.
	game.story_line("camp")
	var letters: String = game.threads_line("")
	print("her letters read: ", letters)
	if not letters.contains("Letters 5 paid 1"):
		return _fail("five of her errands left a letter each: " + letters)
	for n in 3:
		if not game.deal_with("keepers", "Show them one of her letters"):
			return _fail("the letter is shown to them")
		await _key(KEY_ESCAPE)
	await _key(KEY_KP_5)
	line = game.keepers_line("")
	print("trusted: ", line)
	if not line.contains("trust 6 sealed 3 broken 0 letters 3"):
		return _fail("the keepers' trust is raised to six: " + line)
	line = game.story_line("")
	for beat in ["keepers_mark", "keepers_anchors", "keepers_hold"]:
		if not line.contains(beat):
			return _fail("each beat of their trust fired: " + line)
	game.show_journal()
	await _shot("382_the_journal_of_the_second_act")
	await _key(KEY_ESCAPE)

func _run_options() -> void:
	# The settings file outlives the run: start and end with the defaults.
	game.options_line("reset")
	await _shot("o1_menu_with_options")
	print("options: ", game.options_line("open"))
	await _shot("o2_options")
	# Larger text, high contrast, the master volume down a step.
	game.options_line("select 0")
	game.options_line("key Right")
	game.options_line("select 1")
	game.options_line("key Enter")
	game.options_line("select 3")
	var line: String = game.options_line("key Left")
	print("changed: ", line)
	if not line.begins_with("text 2 contrast true display 0 volume [9, 10, 10, 10] hints true moved 0 font 22 art new"):
		return _fail("text, colours and volume change at once")
	# The old art is a step away, on the menu and on the looter.
	game.options_line("select 8")
	line = game.options_line("key Right")
	if not line.contains("art old"):
		return _fail("the old art can be chosen: " + line)
	game.options_line("close")
	await _shot("o2b_old_menu")
	game.options_line("open")
	game.options_line("select 8")
	line = game.options_line("key Right")
	if not line.contains("art new"):
		return _fail("and the new art again: " + line)
	# Step south on S: sneak takes the old key.
	game.options_line("select 10")
	line = game.options_line("key Enter")
	if not line.contains("waiting true"):
		return _fail("Enter waits for the key to bind")
	line = game.options_line("key S")
	print("bound: ", line)
	if not line.contains("moved 2") or not line.contains("Sneak takes Down"):
		return _fail("S steps south and Down sneaks")
	await _shot("o3_key_bound")
	line = game.options_line("key Escape")
	if not line.contains("closed"):
		return _fail("Escape leaves the options")
	if game.options_line("play S") != "Down" or game.options_line("play Down") != "S":
		return _fail("play reads S as Down and Down as S: %s %s" % [game.options_line("play S"), game.options_line("play Down")])
	# A forgiving world, chosen as it starts.
	await _key(KEY_ENTER)
	print("creation: ", game.forgiving_line("on"))
	await _shot("o4_a_forgiving_world")
	await _key(KEY_ENTER)
	line = game.forgiving_line("")
	print("begun: ", line)
	if not line.begins_with("forgiving true alive true"):
		return _fail("the world forgives")
	# S steps south now.
	var before: String = game.state_line()
	await _key(KEY_S)
	await _key(KEY_S)
	print("stepped: ", before, " -> ", game.state_line())
	if game.state_line() == before:
		return _fail("S takes a step")
	await _shot("o5_larger_text")
	# The list of keys and the sheet, in large letters: both name what is
	# bound now and stay on the screen.
	await _key(KEY_F1)
	line = game.keys_line()
	if game.screen_line() != "help" or line.contains("{") or not line.contains("Up, S, Left, Right") or not line.contains("Down\nSneak"):
		return _fail("F1 names the keys as they are bound: " + line)
	await _shot("o5a_keys")
	await _key(KEY_ESCAPE)
	if game.screen_line() != "none":
		return _fail("any key closes the list of keys")
	await _key(KEY_C)
	await _shot("o5b_sheet")
	await _key(KEY_C)
	game.legacy_line("die")
	await _shot("o6_goes_down")
	var report: String = game.legacy_line("report")
	if not report.contains("one dressed serious wound") or not report.contains("Wake in your tent") or report.contains("next looter") or report.contains("{"):
		return _fail("forgiving rescue names the wound and keeps the looter: " + report)
	line = game.forgiving_line("wake")
	print("woke: ", line)
	if not line.begins_with("forgiving true alive true camp true wounds 1 carried 0 dead false spared 1"):
		return _fail("the looter wakes in camp with one wound and nothing")
	if not line.ends_with("(a forgiving world)"):
		return _fail("the menu marks a forgiving world")
	await _shot("o7_woke_in_camp")
	# Reopen the title with the rescue still pending. Continue must load
	# the death save and wake the same looter exactly once.
	var saved_name: String = game.state_line().get_slice(" turn ", 0)
	game.legacy_line("die")
	if not game.forgiving_line("menu").contains("awaits rescue"):
		return _fail("the title must offer rescue for a pending forgiving save")
	await _key(KEY_ENTER)
	line = game.forgiving_line("")
	if not line.begins_with("forgiving true alive true camp true wounds 1 carried 0 dead false spared 2") or game.state_line().get_slice(" turn ", 0) != saved_name:
		return _fail("Continue must complete the pending rescue: " + line)
	game.options_line("reset")
	await _finish()


func _wait_for_guide(capture := false) -> void:
	var deadline := Time.get_ticks_msec() + 8000
	var first := Vector2(-1, -1)
	var moved := 0.0
	var before: String = game.state_line()
	var purse := _silver("purse")
	while not game.dialogue_line().contains("AnswerGuide(Refuse)") and Time.get_ticks_msec() < deadline:
		var pos: Vector2 = game.guide_pixel()
		if pos.x >= 0:
			if first.x < 0:
				first = pos
			moved = maxf(moved, first.distance_to(pos))
			if capture and moved >= 12:
				capture = false
				await _snap("approach")
		await get_tree().process_frame
	if moved < 20 or game.state_line() != before or _silver("purse") != purse:
		return _fail("the guide must walk up before speaking, for free and without spending turns")

func _decline_guide() -> void:
	var arrival: String = game.state_line()
	var money := _silver("purse")
	if not game.dialogue_line().contains("Page(Cart(Camp))"):
		return _fail("the cart ride comes first on a new adventure")
	await _key(KEY_ESCAPE)
	if game.screen_line() == "dialogue" or game.state_line() != arrival or _silver("purse") != money:
		return _fail("skipping the ride is free and does not decide the guide offer")
	await _wait_for_guide()
	if not game.dialogue_line().contains("AnswerGuide(Refuse)"):
		return _fail("missing tutorial invitation")
	var before: String = game.state_line()
	var purse := _silver("purse")
	await _key(KEY_2)
	if game.screen_line() != "none" or game.state_line() != before or _silver("purse") != purse:
		return _fail("declining must leave the camp, purse and time unchanged")

func _wait_for_guard(with_mask: bool) -> void:
	var deadline := Time.get_ticks_msec() + 8000
	var first := Vector2(-1, -1)
	var moved := 0.0
	var before: String = game.state_line()
	var purse := _silver("purse")
	while game.screen_line() != "dialogue" and Time.get_ticks_msec() < deadline:
		var pos: Vector2 = game.guard_pixel()
		if pos.x >= 0:
			if first.x < 0:
				first = pos
			moved = maxf(moved, first.distance_to(pos))
		await get_tree().process_frame
	var line: String = game.dialogue_line()
	if moved < 20 or not line.contains("guard") or not line.contains("burial mask") or line.contains("you brought") != with_mask:
		return _fail("wrong summons " + line + " distance " + str(moved))
	if game.state_line() != before or _silver("purse") != purse:
		return _fail("a summons cannot spend money or turns")

func _run_summons() -> void:
	await _key(KEY_ENTER)
	await _key(KEY_ENTER)
	await _decline_guide()
	game.restock_line("post")
	if not game.do_in_reach("Take the trail") or not game.silver_line().contains("camp false"):
		return _fail("leave for the first field")
	if not game.hand_item("burial mask", 1) or game.story_line("").contains("open 1"):
		return _fail("a mask in the field should wait for homecoming")
	if not game.qa_trail_home() or not game.story_line("").contains("errands 0 open 1"):
		return _fail("a returning party with a mask should meet the buyer early")
	await _wait_for_guard(true)
	await _shot("summons")
	await _key(KEY_1)
	if not game.dialogue_line().contains("palm") or not game.dialogue_line().contains("Travel("):
		return _fail("guard answers a question and offers the way to the pavilion")
	await _key(KEY_ESCAPE)
	await _key(KEY_ESCAPE)
	await _key(KEY_ENTER)
	await get_tree().create_timer(2.0).timeout
	if game.guard_pixel().x >= 0 or game.screen_line() != "none" or not game.story_line("").contains("errands 0 open 1"):
		return _fail("the invitation must survive, and the guard should come only once")
	if not game.deal_with("patron", "Hand over a burial mask") or not game.story_line("").contains("errands 1 open 2"):
		return _fail("the early mask can be delivered to the buyer")
	for i in 3:
		if game.screen_line() == "none":
			break
		await _key(KEY_ESCAPE)
	for inside in [false, true]:
		if inside:
			game.camp_checkpoint(72, 75, 0, 0, false)
		else:
			game.camp_checkpoint(71, 77, 0, 0, false)
		await _shot("pavilion_inside" if inside else "pavilion_outside")
		var post: Vector2 = game.pavilion_pixel(inside)
		if post.x < 0 or game.guard_pixel().x >= 0:
			return _fail("the assigned sentry should be visible after the messenger leaves")
		if not inside and game.pavilion_pixel(true).x >= 0:
			return _fail("the closed pavilion should hide the bodyguard")
		var before: String = game.state_line()
		var point: Vector2 = game.get_global_transform_with_canvas() * post
		await _click(point.x, point.y)
		var who := "Sentry(true)" if inside else "Sentry(false)"
		var line: String = game.dialogue_line()
		if not line.contains(who) or not line.contains("Follow("):
			return _fail("each sentry should introduce themselves on the first click " + line)
		await _key(KEY_ESCAPE)
		await _click(point.x, point.y)
		line = game.dialogue_line()
		if not line.contains(who) or line.contains("Follow(") or game.state_line() != before:
			return _fail("a repeat conversation should be free and skip the meeting " + line)
		await _key(KEY_ESCAPE)
	await _finish()

func _run_night() -> void:
	await _key(KEY_ENTER)
	await _key(KEY_ENTER)
	await _decline_guide()
	var before: String = game.state_line()
	var purse := _silver("purse")
	var here := _here()
	var bed := Vector2(here + Vector2i.LEFT)
	var point: Vector2 = game.get_global_transform_with_canvas() * (bed * 32 + Vector2(16, 16))
	await _click(point.x, point.y)
	if not game.dialogue_line().contains("SleepHome"):
		return _fail("clicking the bed in the blue tent must ask first")
	await _shot("bed")
	await _key(KEY_ESCAPE)
	if game.state_line() != before or _silver("purse") != purse:
		return _fail("closing the prompt must leave the night unspent")
	await _key(KEY_X)
	await _key(KEY_1)
	if not game.dialogue_line().contains("SleepHome"):
		return _fail("the bed must also be on the Use list")
	await _key(KEY_1)
	if _here() != here or not game.state_line().contains(" turn 8640 ") or _silver("purse") != purse:
		return _fail("sleeping at home is free until dawn " + game.state_line())
	await _key(KEY_C)
	await _shot("mood")
	await _key(KEY_C)
	await _key(KEY_ESCAPE)
	if game.state_line().contains("playing true"):
		return _fail("leave for the main menu before continuing the next dawn")
	await _key(KEY_ENTER)
	await get_tree().create_timer(2.0).timeout
	if game.screen_line() != "none" or game.guide_pixel().x >= 0 or not game.state_line().contains(" turn 8640 "):
		return _fail("dawn and the guide refusal must survive a reload " + game.screen_line() + str(game.guide_pixel()))
	game.camp_checkpoint(98, 67, 0, 0, false)
	await _shot("alehouse")
	before = game.state_line()
	purse = _silver("purse")
	if not game.do_in_reach("Talk to") or not game.dialogue_line().contains("Advice(Magic)"):
		return _fail("find the sorcerer beside the alehouse after declining " + game.dialogue_line())
	await _key(KEY_1)
	if not game.dialogue_line().contains("Advice(Spells)") or not game.dialogue_line().contains("Advice(Risks)"):
		return _fail("ask how sorcery works")
	await _shot("magic")
	await _key(KEY_3)
	await _key(KEY_2)
	if not game.dialogue_line().contains("Advice(Companions)") or not game.dialogue_line().contains("Advice(Buyers)"):
		return _fail("ask about the people of camp")
	await _shot("people")
	await _key(KEY_4)
	if not game.dialogue_line().contains("Varashi") or game.state_line() != before or _silver("purse") != purse:
		return _fail("advice on hiring is free")
	await _key(KEY_ESCAPE)
	await _on_road(KEY_KP_5, 95)
	game.camp_checkpoint(96, 62, 0, 0, false)
	var bar: String = game.alehouse_line()
	if not bar.contains(" Mug 95,62") or not bar.contains(" BeerSkin 98,62"):
		return _fail("customers at the taps " + bar)
	await _shot("customers")
	var clock: String = game.clock_line(true)
	if not clock.contains("Day 2 · Early morning") or clock.contains("Turn ") or clock.contains("turns of daylight"):
		return _fail("the clock should name the morning on the second day " + clock)
	if not clock.contains("Next light wound heals around Day 3 · Early morning") or not clock.contains("light body"):
		return _fail("a light wound should show its recovery time " + clock)
	await _key(KEY_C)
	await _shot("recovery")
	await _key(KEY_C)
	if not game.deal_with("keeper", "Thin broth") or not game.alehouse_line().contains("mood 0 checks 0"):
		return _fail("poor food undoes the good rest " + game.alehouse_line())
	if not game.qa_pick("Roast mutton") or not game.alehouse_line().contains("mood 3 checks 1"):
		return _fail("upgrade to a fine meal " + game.alehouse_line())
	await _shot("supper")
	if not game.qa_pick("Beer in a wooden mug") or not game.alehouse_line().contains("WoodenMug 1"):
		return _fail("buy a real mug of beer " + game.alehouse_line())
	await _key(KEY_ESCAPE)
	if not game.do_make("Drink beer from the wooden mug") or not game.alehouse_line().contains("WoodenMug 0"):
		return _fail("drain the mug " + game.alehouse_line())
	if not game.deal_with("keeper", "Refill a wooden mug") or not game.alehouse_line().contains("WoodenMug 1"):
		return _fail("reuse the mug " + game.alehouse_line())
	before = game.state_line()
	purse = _silver("purse")
	if not game.qa_pick("Fill a waterskin with beer") or game.state_line() != before or _silver("purse") != purse:
		return _fail("a full waterskin must be refused without cost")
	if not game.qa_pick("Pour out a skin") or not game.qa_pick("Fill a waterskin with beer") or not game.alehouse_line().contains("BeerSkin 4"):
		return _fail("fill the empty skin " + game.alehouse_line())
	await _key(KEY_ESCAPE)
	for i in 4:
		if not game.do_make("Drink beer from the skin"):
			return _fail("drink beer from the skin")
	if not game.alehouse_line().contains("Waterskin 0") or not game.alehouse_line().contains("mood 4 checks 1"):
		return _fail("the skin is empty and the second beer earns no more mood " + game.alehouse_line())
	purse = _silver("purse")
	if not game.deal_with("keeper", "Fill a waterskin with water") or _silver("purse") != purse or not game.alehouse_line().contains("Waterskin 4"):
		return _fail("free well water after the last beer " + game.alehouse_line())
	await _key(KEY_ESCAPE)
	game.camp_checkpoint(96, 62, 0, 0, true)
	game.rumour_line("rich")
	for i in 2:
		if not game.deal_with("keeper", "Drink and dice: 10 silver"):
			return _fail("spend an hour drinking after dusk")
		await _key(KEY_ESCAPE)
	game.camp_checkpoint(125, 59, 0, 0, false)
	bar = game.alehouse_line()
	if not bar.contains("Sleep 124,58"):
		return _fail("a thief sleeps in the tent by the east road " + bar)
	await _shot("bunks")
	game.camp_checkpoint(97, 92, 0, 0, false)
	if not game.alehouse_line().contains("Sleep 96,92"):
		return _fail("the ranger sleeps at home " + game.alehouse_line())
	await _shot("sleeping")
	if not game.clock_line(false).contains("Day 2 · Evening"):
		return _fail("two rounds should leave the looter awake in the evening")
	if not game.deal_with("keeper", "Sleep: a bed"):
		return _fail("the keeper should offer a bed")
	await _key(KEY_ESCAPE)
	clock = game.clock_line(false)
	if not clock.contains("Day 3 · Early morning") or not clock.contains("light body"):
		return _fail("the night was shorter than a full day of recovery " + clock)
	for i in 4:
		if not game.deal_with("keeper", "Drink and dice: 10 silver"):
			return _fail("spend the morning at dice")
		await _key(KEY_ESCAPE)
		if i == 0 and game.clock_line(false).contains("light body"):
			return _fail("the last hour of recovery should close the wound")
	clock = game.clock_line(false)
	if not clock.contains("Day 3 · Midday") or clock.contains("Next light wound") or clock.contains("light body"):
		return _fail("the wound should be gone at midday " + clock)
	await _shot("midday")
	game.qa_dressed_wounds()
	clock = game.clock_line(false)
	if not clock.contains("Next light wound heals around Day 3 · Midnight") or not clock.contains("Serious wound becomes light around Day 6 · Midday"):
		return _fail("both stages should be dated on the sheet " + clock)
	await _key(KEY_C)
	await _shot("dressed")
	await _key(KEY_C)
	game.camp_checkpoint(96, 62, 0, 3, false)
	clock = game.clock_line(false)
	if not clock.contains("light legs (treated)") or clock.contains("light body") or not clock.contains("Next light wound heals around Day 6 · Midnight"):
		return _fail("the dressing stays on as a serious wound heals " + clock)
	game.camp_checkpoint(96, 62, 0, 1, false)
	if game.clock_line(false).contains("light legs"):
		return _fail("the remaining dressed leg wound should have healed")
	await _finish()

func _run_tutorial() -> void:
	await _key(KEY_ENTER)
	await _key(KEY_ENTER)
	var arrival: String = game.state_line()
	var purse := _silver("purse")
	if not game.dialogue_line().contains("Page(Cart(Camp))") or game.guide_pixel().x >= 0:
		return _fail("the other passengers are still on the cart")
	await _shot("cart-ride")
	await _click(432, 564)
	for step in ["Pack", "Country", "Crossing", "Cairns", "Below", "Arrival"]:
		if not game.dialogue_line().contains("Page(Cart(%s))" % step):
			return _fail("the cart leads to %s: %s" % [step, game.dialogue_line()])
		await _shot("cart-to-" + step.to_lower())
		await _key(KEY_ENTER)
	if not game.dialogue_line().contains("Country map") or not game.dialogue_line().contains("Leave"):
		return _fail("the last lesson explains the road home")
	await _shot("cart-arrival")
	await _key(KEY_ENTER)
	if game.screen_line() == "dialogue" or game.state_line() != arrival or _silver("purse") != purse:
		return _fail("stepping down from the cart costs no time or silver")
	await _wait_for_guide(true)
	if not game.dialogue_line().contains("AnswerGuide(Accept)") or not game.dialogue_line().contains("10 silver"):
		return _fail("the sorcerer finds the new looter and quotes the fee")
	await _shot("offer")
	var start: String = game.state_line()
	await _key(KEY_3)
	if not game.dialogue_line().contains("poor walk") or game.dialogue_line().contains("Follow("):
		return _fail("the sorcerer answers the introduction without closing the offer")
	await _click(430, 437)
	if _silver("purse") != 200 or game.state_line() != start or not game.dialogue_line().contains("two steps south"):
		return _fail("the first lesson costs ten silver and no turns")
	await _shot("first-steps")
	await _key(KEY_ESCAPE)
	await _key(KEY_F4)
	if not game.dialogue_line().contains("two steps south") or _silver("purse") != 200:
		return _fail("reviewing the first lesson is free")
	await _key(KEY_ENTER)
	await _keys(KEY_DOWN, 2)
	if not game.dialogue_line().contains("signpost"):
		return _fail("the lesson follows the looter through the flap")
	await _shot("camp-road")
	await _key(KEY_2)
	if not game.dialogue_line().contains("buried with silver") or not game.dialogue_line().contains("signpost at the south"):
		return _fail("reviewing the first lesson should give directions from outside the tent")
	await _key(KEY_ESCAPE)
	await _shot("companions")
	await _to_signpost()
	var at_gate := _turn()
	await _key(KEY_X)
	if not game.region_line("").contains("map open") or not game.dialogue_line().contains("Each hex"):
		return _fail("the second lesson opens above the real country map")
	await _shot("country-lesson")
	await _click(430, 437)
	if game.screen_line() == "dialogue" or not game.region_line("").contains("map open") or game.region_line("").contains("walking true") or _turn() != at_gate:
		return _fail("closing the lesson leaves the route open without starting the walk")
	await _key(KEY_F4)
	if not game.dialogue_line().contains("Each hex"):
		return _fail("F4 reviews the lesson over the open country map")
	await _key(KEY_ESCAPE)
	if not game.region_line("").contains("map open") or _turn() != at_gate:
		return _fail("review leaves the map open at the same time")
	await _key(KEY_ESCAPE)
	await _key(KEY_X)
	if not game.region_line("").contains("map open") or game.screen_line() == "dialogue":
		return _fail("the second lesson does not interrupt the next departure")
	await _shot("country-map")
	await _walk_there()
	if not game.dialogue_line().contains("Country map"):
		return _fail("the guide comes to the moor")
	await _shot("moor")
	await _key(KEY_ESCAPE)
	var walkers: String = game.market_line()
	await _key(KEY_KP_5)
	if walkers.is_empty() or game.market_line().is_empty() or walkers == game.market_line():
		return _fail("a burglar must walk past the trailhead")
	await _shot("burglars")
	await _key(KEY_M)
	await _shot("moor-map")
	await _key(KEY_ESCAPE)
	_alone()
	var mouth: Vector2i = game.mound_near("plundered")
	for i in 400:
		if game.screen_line() == "dialogue" or not game.walk_toward(mouth.x, mouth.y):
			break
		await get_tree().process_frame
	if not game.dialogue_line().contains("open mouth"):
		return _fail("the guide points out a mound")
	await _shot("entrance")
	await _key(KEY_ESCAPE)
	await _key(KEY_L)
	await _walk_to(mouth, 400)
	if not game.dialogue_line().contains("cleaner than the rest"):
		return _fail("a warning on the stair")
	await _shot("crypt")
	await _key(KEY_ENTER)
	await _key(KEY_Q)
	if not game.dialogue_line().contains("Urns, niches"):
		return _fail("listen before looting")
	await _key(KEY_ESCAPE)
	await _key(KEY_GREATER)
	if not game.dialogue_line().contains("Peat smoke"):
		return _fail("the guide remembers the way out")
	await _key(KEY_ESCAPE)
	await _key(KEY_LESS)
	if not game.country_line().contains("abroad true"):
		return _fail("the guide can return straight from the opened mound")
	await _walk_there()
	if not game.dialogue_line().contains("did I go too fast"):
		return _fail("the guide says farewell in camp")
	await _shot("home")
	await _key(KEY_ESCAPE)
	await _key(KEY_ESCAPE)
	await _key(KEY_ENTER)
	await _key(KEY_F4)
	if not game.dialogue_line().contains("did I go too fast"):
		return _fail("lessons survive a save and reload")
	await _key(KEY_ESCAPE)
	await _key(KEY_ESCAPE)
	game.options_line("open")
	game.options_line("select 0")
	game.options_line("key Right")
	game.options_line("select 43") # Review guide lessons
	game.options_line("key Enter")
	game.options_line("key F5")
	game.options_line("select 46") # Open the map
	game.options_line("key Enter")
	game.options_line("key F6")
	game.options_line("key Escape")
	await _key(KEY_ENTER)
	await _key(KEY_F5)
	if not game.dialogue_line().contains("did I go too fast"):
		return _fail("the rebound guide key opens the saved lessons")
	await _shot("rebound-guide")
	await _key(KEY_ESCAPE)
	await _key(KEY_F6)
	if not game.region_line("").contains("map open"):
		return _fail("the rebound map key previews the country in camp")
	await _key(KEY_F5)
	if not game.dialogue_line().contains("did I go too fast"):
		return _fail("the rebound review key works on the country map")
	game.options_line("reset")
	await _finish()

# The reply that holds these words, on the page that is open.
func _say(words: String) -> void:
	var index: int = game.reply_index(words)
	if index < 0:
		return _fail("no reply: " + words)
	game.choose_reply(index)
	for n in 4:
		await get_tree().process_frame

func _run_trainer() -> void:
	await _key(KEY_ENTER)
	await _key(KEY_ENTER)
	await _decline_guide()
	game.camp_checkpoint(104, 79, 0, 0, false)
	await get_tree().process_frame
	await _key(KEY_X)
	await _key(KEY_2)
	if not game.dialogue_line().contains("AskFighter(Hire)"):
		return _fail("meet the fighter by the board")
	await _shot("trainer")
	await _key(KEY_ESCAPE)
	game.rumour_line("rich")
	if not game.stand_by_trader("hiring") or not game.do_in_reach("Talk to"):
		return _fail("speak to the hiring clerk")
	await _say("What would you teach me")
	if not game.dialogue_line().contains("I’ve ruled the columns"):
		return _fail("the clerk waits until he has seen the looter leave")
	await _shot("not-yet")
	await _say("Let’s talk about something else")
	await _say("I’d like to speak to")
	await _say("What would you teach me")
	var page: String = game.dialogue_line()
	if not page.contains("Learn(People(Fighter), Skill(Melee))") or not page.contains("Attribute(Strength)"):
		return _fail("ask the trainer what she teaches")
	await _shot("lessons")
	var purse := _silver("purse") + _silver("banked")
	await _say("Melee from")
	if _silver("purse") + _silver("banked") >= purse:
		return _fail("a lesson is paid for in silver")
	page = game.dialogue_line()
	if not page.contains("kicks your back foot") or page.contains("Learn(People(Fighter), Skill("):
		return _fail("one skill a visit")
	if not page.contains("Attribute(Strength)"):
		return _fail("an attribute is a lesson of its own")
	await _shot("training")
	await _key(KEY_ESCAPE)
	if not game.stand_by_trader("witch") or not game.do_in_reach("Talk to"):
		return _fail("speak to the witch")
	await _say("What would you teach me")
	if game.dialogue_line().contains("Learn(People(Witch), School("):
		return _fail("a school of magic is the skill of the visit")
	await _shot("witch")
	await _key(KEY_ESCAPE)
	game.camp_checkpoint(104, 79, 0, 0, false)
	await get_tree().process_frame
	await _key(KEY_X)
	await _key(KEY_2)
	if not game.dialogue_line().contains("AskFighter(Hire)"):
		return _fail("back to the fighter")
	var funds := _silver("purse") + _silver("banked")
	await _key(KEY_1)
	if not game.hired_line().contains("Varashi ManAtArms Out") or _silver("purse") + _silver("banked") >= funds:
		return _fail("the trainer joins as a paid fighter")
	await _shot("hired")
	await _key(KEY_O)
	await _shot("orders")
	await _key(KEY_ESCAPE)
	await _finish()

func _run_hints() -> void:
	# A quick start: the next looter is drawn at random and set going.
	await _key(KEY_ENTER)
	await _shot("h1_quick_start")
	await _click(270, 664)
	while game.is_making():
		await get_tree().process_frame
	await _decline_guide()
	await _shot("h1b_after_click")
	var free: String = game.state_line()
	await _key(KEY_F4)
	for chapter in ["Camp", "Country", "Cairns"]:
		if not game.dialogue_line().contains("Page(Cart(%s))" % chapter):
			return _fail("a looter going alone can review " + chapter)
	await _shot("h1c_cart_review")
	await _key(KEY_3)
	if not game.dialogue_line().contains("Page(Cart(Below))"):
		return _fail("a looter can jump to the cairn lesson")
	await _click(1165, 26)
	if game.screen_line() == "dialogue" or game.state_line() != free:
		return _fail("clicking Close returns to camp without spending a turn")
	var line: String = game.hints_line("")
	print("begun: ", line)
	if not line.begins_with("shown 0 boards 0 hints true"):
		return _fail("quick start keeps hints without field signs: " + line)
	line = game.hints_line("out")
	print("out: ", line)
	if not line.ends_with("surface true"):
		return _fail("out on the first field: " + line)
	await _shot("h2_first_field")
	line = game.hints_line("sealed")
	if line.begins_with("shown 0 ") or not game.log_markup().contains("A sealed way in"):
		return _fail("standing by a sealed cairn shows its tip: " + line)
	if not game.log_markup().contains("e8d48a"):
		return _fail("the tip is in the log, in chalk")
	await _shot("h3_sealed_hint")
	await _key(KEY_KP_5)
	if game.log_markup().count("A sealed way in") != 1:
		return _fail("a first-time hint is given only once")
	await _shot("h4_once_only")
	# Without hints, nothing more is said.
	game.options_line("open")
	game.options_line("select 7")
	game.options_line("key Enter")
	game.options_line("key Escape")
	line = game.hints_line("")
	print("hints off: ", line)
	if not line.contains("hints false"):
		return _fail("the options turn the hints off: " + line)
	game.options_line("reset")
	await _finish()
