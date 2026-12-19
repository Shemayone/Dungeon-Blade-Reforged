extends Node
## Smoke test: plays a short scripted session and saves screenshots.
##
## Run from the repository root, after `cargo build`:
##   godot --path godot --rendering-driver opengl3 res://tests/smoke.tscn -- <output dir>
## (under `xvfb-run -a` on a machine without a display).
## Exits with code 0 when every step ran.

var out_dir := "user://smoke"
var game: Node

func _ready() -> void:
	var args := OS.get_cmdline_user_args()
	if args.size() > 0:
		out_dir = args[0]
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
	await _shot("01_start")
	# Stand still: only the rats move.
	await _keys(KEY_KP_5, 12)
	await _shot("02_after_waiting")
	# Round the first mound and go down its stairs.
	await _keys(KEY_DOWN, 9)
	await _keys(KEY_RIGHT, 5)
	await _keys(KEY_UP, 2)
	await _shot("03_barrow_in_the_dark")
	# Light a torch from the pack and look around.
	await _key(KEY_L)
	await _shot("04_barrow_by_torchlight")
	await _keys(KEY_UP, 3)
	await _keys(KEY_PERIOD, 10)
	await _shot("05_deeper_in")
	# Put it out: what was seen stays on the map, dimmed.
	await _key(KEY_L)
	await _shot("06_torch_out_remembered")
	await _key(KEY_L)
	await _key(KEY_I)
	await _shot("07_inventory")
