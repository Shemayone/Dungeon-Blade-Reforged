extends Node
## A disposable, seedable practice game. Subclasses supply the encounters
## and the assertions used by their smoke runs.

var kind: String
var cases: Array
var game: Node
var index := 0
var probe_seed := 7
var case_seed := 7
var batch := false
var output: String
var failed := false
var guide := true

func _ready() -> void:
	output = "user://" + kind + "-probe"
	for arg in OS.get_cmdline_user_args():
		if arg in ["--capture", "--scenario=" + kind]:
			batch = true
		elif arg.begins_with("--seed="):
			probe_seed = int(arg.trim_prefix("--seed="))
		elif not arg.begins_with("--"):
			output = arg
	$Guide.visible = not batch
	if batch:
		if DisplayServer.get_name() == "headless":
			_fail("Captures need a rendering display")
		else:
			print(kind, " probe output ", ProjectSettings.globalize_path(output))
			await _capture_all()
		if is_instance_valid(game):
			game.queue_free()
		await get_tree().create_timer(0.3).timeout
		if not failed:
			print("script finished")
		get_tree().quit(1 if failed else 0)
	else:
		_start(0)

func _capture_all() -> void:
	_fail("Missing capture script")

func _start(n: int) -> void:
	if is_instance_valid(game):
		game.queue_free()
		remove_child(game)
	index = n
	var entry: Dictionary = cases[n]
	case_seed = probe_seed + int(entry.get("offset", 0))
	game = preload("res://main.tscn").instantiate()
	add_child(game)
	var ok: bool = game.qa_magic_start(entry.id, case_seed) if kind == "magic" else game.qa_combat_start(entry.id, case_seed)
	if not ok:
		return _fail("Could not start " + entry.id)
	$Guide/Panel/Rows/Title.text = "%d / %d    %s" % [index + 1, cases.size(), entry.title]
	$Guide/Panel/Rows/Notes.text = "%s\nSeed %d" % [entry.hint, case_seed]
	$Guide/Panel.reset_size()

func _process(_delta: float) -> void:
	if not batch and is_instance_valid(game):
		$Guide.visible = guide and game.screen_line() != "rites"

func _input(event: InputEvent) -> void:
	if batch or not event is InputEventKey or not event.pressed or event.echo:
		return
	match event.keycode:
		KEY_F4:
			_start(posmod(index - 1, cases.size()))
		KEY_F5:
			_start(index)
		KEY_F6:
			_start((index + 1) % cases.size())
		KEY_F7:
			guide = not guide
		KEY_F9:
			_snap("%s_%d_%d" % [cases[index].id, Time.get_unix_time_from_system(), Time.get_ticks_msec()])
		KEY_ESCAPE:
			if game.screen_line() == "rites":
				return
			get_tree().quit()
		_:
			return
	get_viewport().set_input_as_handled()

func _state() -> String:
	return game.qa_magic_state() if kind == "magic" else game.qa_combat_state()

func _fail(reason: String) -> void:
	failed = true
	push_error(kind + " probe: " + reason)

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
		label, case_seed, _state(), game.qa_probe_events(), game.log_markup()])
	print(label, "  ", _state())

func _key(code: Key) -> void:
	for pressed in [true, false]:
		var event := InputEventKey.new()
		event.keycode = code
		event.physical_keycode = code
		event.pressed = pressed
		preload("res://tests/shield.gd").send(event)
	await get_tree().process_frame
	await get_tree().process_frame
