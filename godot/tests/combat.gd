extends Node
## Open combat.tscn to play. Pass -- --capture <folder> for the same
## fights by key, with the guide hidden and an event trace beside each PNG.

const CASES := [
	{ "id": "duel", "title": "Thief against bone-walker",
	  "hint": "Try F, then restart and step left.", "keys": [KEY_F, KEY_F] },
	{ "id": "heavy", "title": "Barbarian against shambler",
	  "hint": "H swings hard. G holds your guard.", "keys": [KEY_H, KEY_H] },
	{ "id": "bow", "title": "Ranger against stone warden",
	  "hint": "Tab marks the sleeper. F shoots.", "keys": [KEY_F, KEY_F] },
	{ "id": "flanks", "title": "Warrior against three walkers",
	  "hint": "G guards. Tab chooses a foe. F strikes.", "keys": [KEY_G, KEY_F, KEY_F, KEY_F] },
	{ "id": "wound", "title": "Mage against bone-walker",
	  "hint": "Press . to wait for a blow. T treats a wound.", "keys": [KEY_PERIOD] },
]

var game: Node
var index := 0
var probe_seed := 7
var batch := false
var output := "user://combat-probe"
var failed := false

func _ready() -> void:
	for arg in OS.get_cmdline_user_args():
		if arg in ["--capture", "--scenario=combat"]:
			batch = true
		elif arg.begins_with("--seed="):
			probe_seed = int(arg.trim_prefix("--seed="))
		elif not arg.begins_with("--"):
			output = arg
	$Guide.visible = not batch
	if batch:
		await _capture_all()
		if is_instance_valid(game):
			game.queue_free()
		await get_tree().create_timer(0.3).timeout
		get_tree().quit(1 if failed else 0)
	else:
		_start(0)

func _start(n: int) -> void:
	if is_instance_valid(game):
		game.queue_free()
		remove_child(game)
	index = n
	var fight: Dictionary = CASES[n]
	game = preload("res://main.tscn").instantiate()
	add_child(game)
	if not game.qa_combat_start(fight.id, probe_seed):
		_fail("Could not place actors for " + fight.id)
		return
	$Guide/Panel/Rows/Title.text = "%d / %d    %s" % [index + 1, CASES.size(), fight.title]
	$Guide/Panel/Rows/Notes.text = "%s\nSeed %d" % [fight.hint, probe_seed]
	$Guide/Panel.reset_size()

func _input(event: InputEvent) -> void:
	if batch or not event is InputEventKey or not event.pressed or event.echo:
		return
	match event.keycode:
		KEY_F5:
			_start(index)
		KEY_F6:
			_start((index + 1) % CASES.size())
		KEY_F7:
			$Guide.visible = not $Guide.visible
		KEY_F9:
			_snap("%s_%d_%d" % [CASES[index].id, Time.get_unix_time_from_system(), Time.get_ticks_msec()])
		KEY_ESCAPE:
			get_tree().quit()
		_:
			return
	get_viewport().set_input_as_handled()

func _fail(reason: String) -> void:
	failed = true
	push_error("Combat probe: " + reason)

func _snap(label: String) -> void:
	await RenderingServer.frame_post_draw
	_save_frame(label)

func _save_frame(label: String) -> void:
	var path := output.path_join(label)
	if DirAccess.make_dir_recursive_absolute(output) != OK:
		return _fail("Cannot create " + output)
	var image := get_viewport().get_texture().get_image()
	if not image or image.save_png(path + ".png") != OK:
		return _fail("Cannot save " + path + ".png")
	var file := FileAccess.open(path + ".txt", FileAccess.WRITE)
	if not file:
		return _fail("Cannot write " + path + ".txt")
	file.store_line("%s seed %d\n%s\n\nLast action\n%s\n\nVisible log\n%s" % [
		label, probe_seed, game.qa_combat_state(), game.qa_combat_events(), game.log_markup()])
	print(label, "  ", game.qa_combat_state())

# Sample the frame Godot actually drew. Do not guess the frame rate or
# spend another turn waiting for the animation.
func _exchange(label: String) -> void:
	var contacts := 0
	var flight := false
	var fallen := false
	var state: String = game.qa_combat_state()
	var deadline := Time.get_ticks_msec() + 15000
	while Time.get_ticks_msec() < deadline:
		await RenderingServer.frame_post_draw
		var frame: String = game.qa_combat_frame()
		if frame.is_empty():
			if contacts != game.qa_combat_rolls() or state != game.qa_combat_state():
				return _fail("Playback lost an attack or changed the world in " + label)
			return
		var parts := frame.split(" ")
		var n := int(parts[0])
		if parts[1] == "flight" and not flight and label.begins_with("bow"):
			flight = true
			_save_frame(label + "_flight")
		if parts[1] == "contact" and n != contacts:
			if n != contacts + 1:
				return _fail("Out of order in " + label + " at " + frame)
			contacts = n
			print("Contact ", frame)
			_save_frame(label + "_contact_%02d" % n)
		if parts[1] == "settle" and "Fell" in frame and not fallen:
			fallen = true
			_save_frame(label + "_fall")
	_fail("Playback did not finish in " + label)

func _key(code: Key) -> void:
	for pressed in [true, false]:
		var event := InputEventKey.new()
		event.keycode = code
		event.physical_keycode = code
		event.pressed = pressed
		Input.parse_input_event(event)
	await get_tree().process_frame
	await get_tree().process_frame

func _capture_all() -> void:
	if DisplayServer.get_name() == "headless":
		return _fail("Captures need a rendering display")
	print("Combat probe output ", ProjectSettings.globalize_path(output))
	for n in CASES.size():
		_start(n)
		if failed:
			return
		var fight: Dictionary = CASES[n]
		await _key(KEY_TAB)
		if game.in_view("") != (3 if fight.id == "flanks" else 1):
			return _fail("Wrong opponents for " + fight.id)
		var initial: String = game.qa_combat_state()
		await _snap(fight.id + "_00_target")
		if fight.id == "duel":
			# One complete idle cycle. Never send Wait, which spends a turn.
			for i in 4:
				await get_tree().create_timer(0.25).timeout
				await _snap("duel_00_idle_%d" % (i + 1))
				if game.qa_combat_state() != initial or game.qa_combat_events() != "" or game.qa_combat_frame() != "":
					return _fail("Time passed with no input")
		var opening := ""
		for step in fight.keys.size():
			if not game.is_standing() or game.in_view("") == 0:
				break
			var code: Key = fight.keys[step]
			var before: String = game.qa_combat_state()
			await _key(code)
			var label := "%s_%02d_%s" % [fight.id, step + 1, OS.get_keycode_string(code)]
			await _snap(label + "_input")
			if game.qa_combat_state() == before or game.qa_combat_rolls() == 0:
				return _fail("Expected a roll for " + label)
			if step == 0:
				opening = game.qa_combat_events()
				if fight.id == "flanks" and game.qa_combat_rolls() < 3:
					return _fail("Guard should face all three attackers")
			await _exchange(label)
			if failed:
				return
			await _snap(label + "_after")
		if fight.id == "duel":
			var settled: String = game.qa_combat_state()
			_start(n)
			await _key(KEY_TAB)
			if game.qa_combat_state() != initial:
				return _fail("Restart changed the encounter")
			await _key(KEY_LEFT)
			await _snap("duel_01_bump_input")
			if opening != game.qa_combat_events():
				return _fail("Stepping into the foe and striking produced different events")
			await _exchange("duel_01_bump")
			# Send the same keys before the first swing has finished.
			_start(n)
			await _key(KEY_TAB)
			await _key(KEY_F)
			if game.qa_combat_frame().is_empty():
				return _fail("No swing to interrupt")
			if game.is_standing() and game.in_view("") > 0:
				await _key(KEY_F)
			if game.qa_combat_state() != settled:
				return _fail("Fast input skipped or repeated an action")
