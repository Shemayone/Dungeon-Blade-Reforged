extends Node
## Smoke test: plays a short scripted session and saves screenshots.
##
## Run from the repository root, after `cargo build`:
##   godot --path godot --rendering-driver opengl3 res://tests/smoke.tscn -- <output dir> --seed=7
## (under `xvfb-run -a` on a machine without a display).
## Exits with code 0 when every step ran.

var out_dir := "user://smoke"
var game: Node

func _ready() -> void:
	for arg in OS.get_cmdline_user_args():
		if not arg.begins_with("--"):
			out_dir = arg
	DirAccess.make_dir_recursive_absolute(out_dir)
	game = load("res://main.tscn").instantiate()
	add_child(game)
	await _run()
	get_tree().quit(0)

func _key(code: Key) -> void:
	for pressed in [true, false]:
		var ev := InputEventKey.new()
		ev.keycode = code
		ev.physical_keycode = code
		ev.pressed = pressed
		Input.parse_input_event(ev)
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

func _run() -> void:
	# Character creation: the thief first, then down the list to the barbarian.
	await _shot("01_creation_thief")
	await _keys(KEY_DOWN, 4)
	await _shot("02_creation_barbarian")
	await _key(KEY_ENTER)
	await _shot("03_start")
	# Stand still: only the rats move.
	await _keys(KEY_KP_5, 12)
	await _shot("04_after_waiting")
	# Round the first mound and go down its stairs.
	await _keys(KEY_DOWN, 9)
	await _keys(KEY_RIGHT, 5)
	await _keys(KEY_UP, 2)
	await _shot("05_barrow_in_the_dark")
	# Light a torch from the pack and look around.
	await _key(KEY_L)
	await _shot("06_barrow_by_torchlight")
	# Try the west wall of the hall row by row until the stuck door gives.
	await _key(KEY_LEFT)
	for row in 4:
		await _keys(KEY_LEFT, 4)
		await _shot("07_west_wall_row_%d" % row)
		await _key(KEY_UP)
	await _key(KEY_C)
	await _shot("08_character_sheet")
	await _key(KEY_C)
	# Put the torch out: what was seen stays on the map, dimmed.
	await _key(KEY_L)
	await _shot("09_torch_out_remembered")
	await _key(KEY_L)
	await _key(KEY_I)
	await _shot("10_inventory")
