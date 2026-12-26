extends Node
## Playtest driver: plays the game from a script of plain commands, one a
## line, and prints what the log says after each. Unlike the smoke test it
## uses no shortcuts: the looter is made, wakes in camp and walks.
##
## Run from the repository root, after `cargo build`:
##   godot --path godot --rendering-driver opengl3 res://tests/playtest.tscn -- \
##       <script file> <output dir> --seed=7 --save=<folder>
## (under `xvfb-run -a` on a machine without a display).
##
## Commands (a `#` starts a comment):
##   key NAME [shift]      press a key, such as ENTER, DOWN, KP_5, X, COMMA
##   keys NAME N           press it N times
##   type some text        letters as a keyboard sends them
##   click X Y [right]     a mouse click at a place on the screen
##   drag X1 Y1 X2 Y2      press at one place, let go at another
##   shot NAME             a screenshot, once the view has settled
##   bird NAME X Y ZOOM    a picture of the ground from high up, without the
##                         bars, with a cell in the middle
##   wait N                let N frames pass (a long job runs by itself)
##   walk X Y [N]          up to N steps (default 400) toward a cell
##   go X Y                walk to a known cell as a click on the ground does
##   work                  let a walk or a long job run to its end
##   uses                  what the Use key would offer, and where
##   bump X Y              walk up to a person or a thing and into it
##   mound STATE           print the mouth of the nearest mound in that state
##   tomound STATE [N]     walk to the mouth of the nearest such mound
##   state                 print who, when, where and the purse
##   log                   print the whole log as shown
##   map [R]               the ground R cells round the looter, as text
##   dump [R]              creatures, things and what lies on the ground
##   stairs                every stair to the maze, and every mound's state
##   rows                  the rows of the trader's list that is open
##   pick LABEL            choose the first row holding LABEL, and deal
##   hook NAME [ARG]       a test hook of the game, such as `hook sunk_line`,
##                         to get to a place that is a long way off
##   save                  Escape until the main menu is up, which saves
##   fuzz N [SEED]         N random keys and clicks, to shake out panics
##   quit                  stop here
## With `--live` the driver goes on reading lines as they are added to the
## script file, until `quit`: play a turn, look, and play the next.
## Every command prints the log lines that are new since the one before.
##
## To play in stages, keep the `--save` folder: copy it after `save`, and
## begin the next script with `key ENTER`, which is Continue.
##
## On `map`: `@` the looter, `m` a creature, `#` wall, `.` floor seen and
## `,` floor not yet seen, `+` a shut door and `'` an open one, `<` `>`
## stairs, `s` sarcophagus, `c` chest, `u` urn, `k` coffin, `n` niche,
## `S` a secret door, `o` a shaft, `X` something to break or dig through,
## `&` any other thing, `$` goods on the ground, `~` water, `"` bog. The first
## column of the map is the cell the line above it names.

var out_dir := "user://playtest"
var script_path := ""
var game: Node
var seen: PackedStringArray = []

func _ready() -> void:
	var plain: Array[String] = []
	for arg in OS.get_cmdline_user_args():
		if not arg.begins_with("--"):
			plain.append(arg)
	if plain.size() < 1:
		push_error("playtest: no script file given")
		get_tree().quit(2)
		return
	script_path = plain[0]
	if plain.size() > 1:
		out_dir = plain[1]
	DirAccess.make_dir_recursive_absolute(out_dir)
	game = load("res://main.tscn").instantiate()
	add_child(game)
	game.skip_intro()
	# `--practice`: the trail leads to the small hand-made field, where a
	# locked chest, an altar and a dead looter with a key are a short walk.
	if OS.get_cmdline_user_args().has("--practice"):
		game.use_practice_field()
	await get_tree().process_frame
	# `--live`: go on reading lines as they are added to the script, so that
	# somebody can play a turn at a time and look at what came of it.
	var live := OS.get_cmdline_user_args().has("--live")
	var number := 0
	while true:
		var lines := FileAccess.get_file_as_string(script_path).split("\n")
		# While live, the last line may still be half written.
		var whole := lines.size() - 1 if live else lines.size()
		if number >= whole:
			if not live:
				break
			for i in 6:
				await get_tree().process_frame
			continue
		var line := lines[number].get_slice("#", 0).strip_edges()
		number += 1
		if line == "":
			continue
		if line == "quit":
			break
		print("> ", line)
		await _command(line)
		_news()
	print("END ", game.state_line(), " | ", game.silver_line())
	get_tree().quit(0)

func _command(line: String) -> void:
	var words := line.split(" ", false)
	match words[0]:
		"key":
			await _key(_code(words[1]), words.size() > 2 and words[2] == "shift")
		"keys":
			for i in int(words[2]):
				await _key(_code(words[1]))
		"type":
			await _type(line.trim_prefix("type "))
		"click":
			await _click(Vector2(float(words[1]), float(words[2])), words.size() > 3)
		"drag":
			await _drag(Vector2(float(words[1]), float(words[2])), Vector2(float(words[3]), float(words[4])))
		"shot":
			await _shot(words[1])
		"bird":
			await _bird(words[1], Vector2(float(words[2]), float(words[3])), float(words[4]))
		"walk":
			var most := int(words[3]) if words.size() > 3 else 400
			await _walk(Vector2i(int(words[1]), int(words[2])), most)
		"go":
			game.qa_go(int(words[1]), int(words[2]))
			await _work()
			print("  went: ", game.state_line())
		"hook":
			var arg := " ".join(words.slice(2))
			print("  ", game.call(words[1]) if game.has_method(words[1]) and game.get_method_argument_count(words[1]) == 0 else game.call(words[1], arg))
		"work":
			await _work()
		"uses":
			print(game.qa_uses())
		"bump":
			# Walk up to a cell that cannot be stood on, then walk into it.
			var goal := Vector2i(int(words[1]), int(words[2]))
			game.qa_go(goal.x, goal.y)
			await _work()
			if maxi(absi(goal.x - _place().x), absi(goal.y - _place().y)) > 1:
				await _walk(goal, 400)
			var here := _place()
			var d := goal - here
			if maxi(absi(d.x), absi(d.y)) == 1:
				var keys := {
					Vector2i(0, -1): KEY_KP_8, Vector2i(0, 1): KEY_KP_2, Vector2i(-1, 0): KEY_KP_4,
					Vector2i(1, 0): KEY_KP_6, Vector2i(-1, -1): KEY_KP_7, Vector2i(1, -1): KEY_KP_9,
					Vector2i(-1, 1): KEY_KP_1, Vector2i(1, 1): KEY_KP_3,
				}
				await _key(keys[d])
			else:
				print("  not beside it: ", here)
		"save":
			# Escape until the main menu is up, which saves.
			for i in 4:
				if not game.state_line().ends_with("playing true"):
					break
				await _key(KEY_ESCAPE)
		"map":
			print("  first column is x = ", _place().x - (int(words[1]) if words.size() > 1 else 14))
			print(game.qa_map(int(words[1]) if words.size() > 1 else 14))
		"rows":
			print(game.qa_rows())
		"pick":
			if not game.qa_pick(line.trim_prefix("pick ")):
				print("  no such row")
			await get_tree().process_frame
		"stairs":
			print(game.qa_stairs())
		"fuzz":
			# Random keys, to shake out panics. `fuzz N [seed]`.
			var rng := RandomNumberGenerator.new()
			rng.seed = int(words[2]) if words.size() > 2 else 1
			var keys: Array = [
				KEY_KP_1, KEY_KP_2, KEY_KP_3, KEY_KP_4, KEY_KP_6, KEY_KP_7, KEY_KP_8, KEY_KP_9,
				KEY_KP_1, KEY_KP_2, KEY_KP_3, KEY_KP_4, KEY_KP_6, KEY_KP_7, KEY_KP_8, KEY_KP_9,
				KEY_KP_5, KEY_X, KEY_X, KEY_1, KEY_2, KEY_3, KEY_4, KEY_COMMA, KEY_L, KEY_S, KEY_E,
				KEY_R, KEY_V, KEY_Q, KEY_M, KEY_O, KEY_K, KEY_I, KEY_C, KEY_TAB, KEY_F, KEY_H,
				KEY_G, KEY_T, KEY_P, KEY_ENTER, KEY_ESCAPE, KEY_DOWN, KEY_UP, KEY_EQUAL, KEY_MINUS,
				KEY_N, KEY_DELETE, KEY_HOME, KEY_SPACE, KEY_A, KEY_PAGEDOWN,
			]
			for i in int(words[1]):
				var code: Key = keys[rng.randi() % keys.size()]
				# The main menu has Quit on it: only ever take its first entry.
				if not game.state_line().ends_with("playing true"):
					code = KEY_ENTER
				await _key(code, rng.randi() % 12 == 0)
				if rng.randi() % 25 == 0:
					await _click(Vector2(rng.randf_range(0, 1280), rng.randf_range(0, 720)), rng.randi() % 2 == 0)
				if i % 500 == 0:
					print("  fuzz ", i, " ", game.state_line())
		"dump":
			print(game.qa_dump(int(words[1]) if words.size() > 1 else 12))
		"mound":
			print("  mound ", game.mound_near(words[1]))
		"tomound":
			var at: Vector2i = game.mound_near(words[1])
			print("  mound ", at)
			await _walk(at, int(words[2]) if words.size() > 2 else 400)
		"wait":
			for i in int(words[1]):
				await get_tree().process_frame
		"state":
			print("  ", game.state_line(), " | ", game.silver_line(), " | ", game.field_line())
		"log":
			print(_plain(game.log_markup()))
		_:
			push_error("playtest: unknown command: " + line)

## A picture from high up: the bars go away for it, and come back.
func _bird(name: String, cell: Vector2, zoom: float) -> void:
	var camera := get_viewport().get_camera_2d()
	var was := [camera.position, camera.zoom]
	var bars := get_tree().root.find_children("*", "CanvasLayer", true, false).filter(func(l): return l.visible)
	for layer in bars:
		layer.visible = false
	camera.position = (cell + Vector2(0.5, 0.5)) * 32
	camera.zoom = Vector2(zoom, zoom)
	camera.reset_smoothing()
	await _shot(name)
	for layer in bars:
		layer.visible = true
	camera.position = was[0]
	camera.zoom = was[1]
	camera.reset_smoothing()

func _code(name: String) -> Key:
	var named := {
		"COMMA": KEY_COMMA, "PERIOD": KEY_PERIOD, "EQUAL": KEY_EQUAL, "MINUS": KEY_MINUS,
		"ESC": KEY_ESCAPE, "ESCAPE": KEY_ESCAPE, "ENTER": KEY_ENTER, "TAB": KEY_TAB,
		"SPACE": KEY_SPACE, "BACKSPACE": KEY_BACKSPACE, "DELETE": KEY_DELETE,
		"UP": KEY_UP, "DOWN": KEY_DOWN, "LEFT": KEY_LEFT, "RIGHT": KEY_RIGHT,
		"HOME": KEY_HOME, "END": KEY_END, "PAGEUP": KEY_PAGEUP, "PAGEDOWN": KEY_PAGEDOWN,
		"F10": KEY_F10,
	}
	if named.has(name):
		return named[name]
	if name.begins_with("KP_"):
		return (KEY_KP_0 + int(name.trim_prefix("KP_"))) as Key
	return OS.find_keycode_from_string(name)

func _key(code: Key, shift := false) -> void:
	for pressed in [true, false]:
		var ev := InputEventKey.new()
		ev.keycode = code
		ev.physical_keycode = code
		ev.shift_pressed = shift
		ev.pressed = pressed
		Input.parse_input_event(ev)
	await get_tree().process_frame
	await get_tree().process_frame
	while game.is_making():
		await get_tree().process_frame

func _type(text: String) -> void:
	for i in text.length():
		var ev := InputEventKey.new()
		ev.unicode = text.unicode_at(i)
		ev.keycode = KEY_SPACE if text[i] == " " else (text.to_upper().unicode_at(i) as Key)
		ev.pressed = true
		Input.parse_input_event(ev)
		await get_tree().process_frame

func _click(at: Vector2, right := false) -> void:
	# The game reads the tile under the pointer from the viewport, so
	# the pointer itself has to be there too.
	get_viewport().warp_mouse(at)
	var move := InputEventMouseMotion.new()
	move.position = at
	move.global_position = at
	Input.parse_input_event(move)
	await get_tree().process_frame
	await get_tree().process_frame
	for pressed in [true, false]:
		var ev := InputEventMouseButton.new()
		ev.button_index = MOUSE_BUTTON_RIGHT if right else MOUSE_BUTTON_LEFT
		ev.position = at
		ev.global_position = at
		ev.pressed = pressed
		Input.parse_input_event(ev)
		await get_tree().process_frame
	await get_tree().process_frame

func _drag(from: Vector2, to: Vector2) -> void:
	var places := [from, from, from.lerp(to, 0.5), to]
	for i in places.size():
		var move := InputEventMouseMotion.new()
		move.position = places[i]
		move.global_position = places[i]
		move.button_mask = MOUSE_BUTTON_MASK_LEFT if i > 0 else 0
		Input.parse_input_event(move)
		await get_tree().process_frame
		if i == 0 or i == places.size() - 1:
			var ev := InputEventMouseButton.new()
			ev.button_index = MOUSE_BUTTON_LEFT
			ev.position = places[i]
			ev.global_position = places[i]
			ev.pressed = i == 0
			Input.parse_input_event(ev)
			await get_tree().process_frame
	await get_tree().process_frame

func _shot(name: String) -> void:
	for i in 40:
		await get_tree().process_frame
	await RenderingServer.frame_post_draw
	var path := out_dir.path_join(name + ".png")
	get_viewport().get_texture().get_image().save_png(path)
	print("  saved ", path)

func _walk(goal: Vector2i, most: int) -> void:
	var steps := 0
	var before: String = game.state_line()
	while steps < most and game.walk_toward(goal.x, goal.y):
		steps += 1
		if steps % 8 == 0:
			await get_tree().process_frame
		var now: String = game.state_line()
		if now.get_slice(" at ", 1) == before.get_slice(" at ", 1):
			# Something is in the way, or a fight: say so and stop.
			print("  held up after ", steps, " steps")
			break
		before = now
	await get_tree().process_frame
	print("  walked ", steps, " steps: ", game.state_line())

## Lets a walk or a long job run until it is done or something stops it.
func _work() -> void:
	var still := 0
	var before := ""
	while game.qa_busy() and still < 60:
		# A conversation or a menu holds the walk up.
		var now: String = game.state_line()
		still = still + 1 if now == before else 0
		before = now
		await get_tree().process_frame

func _place() -> Vector2i:
	var at: String = game.state_line().get_slice(" at ", 1).get_slice(" ", 0)
	return Vector2i(int(at.get_slice(",", 1)), int(at.get_slice(",", 2)))

func _plain(markup: String) -> String:
	var out := markup.replace("[lb]", "[")
	var tag := RegEx.new()
	tag.compile("\\[/?color[^\\]]*\\]")
	return tag.sub(out, "", true)

func _news() -> void:
	var now := _plain(game.log_markup()).split("\n")
	var fresh := now
	for shift in range(0, seen.size() + 1):
		var keep := seen.size() - shift
		if keep > now.size():
			continue
		var same := true
		for i in keep:
			if seen[shift + i] != now[i]:
				same = false
				break
		if same:
			fresh = now.slice(keep)
			break
	for line in fresh:
		if line.strip_edges() != "":
			print("  | ", line)
	seen = now
