extends RefCounted

# The icons beside the bars: the card under the pointer, the whole list on
# A, a click on an icon, and the room they give way to the pack, the sheet
# and work in hand.
static func run(test: Node) -> void:
	var game: Node = test.game
	await test._key(KEY_ENTER)
	test._alone()
	await _settle(test)
	var fresh: String = game.status_line("")
	if fresh.contains("wound") or fresh.contains("mood") or not fresh.contains("list false"):
		return test._fail("A fresh looter carries no wounds. " + fresh)
	await test._shot("01_fresh")

	# Hurt, hungry, bitten and afraid.
	for step in ["body weak", "mood -1"]:
		if game.status_line(step) == "refused":
			return test._fail("No such state: " + step)
	await _settle(test)
	var hurt: String = game.status_line("")
	for id in ["serious_wound", "light_wound", "poisoned", "hungry", "thirsty", "low_mood", "shaken", "careful"]:
		if not hurt.contains(id):
			return test._fail("No icon for %s. %s" % [id, hurt])
	await test._shot("02_row")
	var before: String = game.state_line()
	for id in ["light_wound", "low_mood"]:
		Input.warp_mouse(game.status_icon(id))
		await test._shot("03_card_" + id)
	# A click on an icon opens the list and leaves the ground alone.
	await _click(test, MOUSE_BUTTON_LEFT, game.status_icon("light_wound"))
	await _settle(test)
	var list: String = game.status_line("")
	if not list.contains("list true page 1 of"):
		return test._fail("A click on an icon should open the list. " + list)
	Input.warp_mouse(Vector2(640, 700))
	await test._shot("04_list")
	await test._key(KEY_DOWN)
	await _settle(test)
	if not game.status_line("").contains("page 2 of"):
		return test._fail("Down should turn the page. " + game.status_line(""))
	await test._shot("05_list_second")
	await test._key(KEY_A)
	await _settle(test)
	if not game.status_line("").contains("list false") or game.state_line() != before:
		return test._fail("The list should cost no time. " + game.state_line())

	# The first row stays over the pack, and says how many it leaves out.
	await test._key(KEY_I)
	await _settle(test)
	if not game.status_line("").contains(",more"):
		return test._fail("The pack covers the later rows. " + game.status_line(""))
	await test._shot("06_pack")
	await test._key(KEY_I)
	await test._key(KEY_C)
	await test._shot("07_sheet")
	await test._key(KEY_C)

	# Work in hand has its bar under the others: the icons stand clear.
	# The clock is held, or the wounds would break the work off at once.
	game.set_process(false)
	game.status_line("clean")
	if not game.hud_line("work").contains("/"):
		return test._fail("No work begun")
	game.status_line("body weak")
	for part in game.find_children("*", "Control", true, false):
		part.queue_redraw()
	await _settle(test)
	var under: Vector2 = game.status_icon("sore_head")
	if under.y < 100 or under.x < 426:
		return test._fail("The icons should stand beside the work in hand. %s" % under)
	await test._snap("11_work")
	game.set_process(true)
	await test._key(KEY_ESCAPE)

	# In good heart, and every spell and rite at once.
	for step in ["clean", "mood 4"]:
		game.status_line(step)
	await _settle(test)
	if not game.status_line("").contains("cheerful") or game.status_line("").contains("wound"):
		return test._fail("Only good cheer should be left. " + game.status_line(""))
	Input.warp_mouse(game.status_icon("cheerful"))
	await test._shot("08_cheerful")
	if game.status_line("magic") == "refused":
		return test._fail("No room for the rites")
	await _settle(test)
	Input.warp_mouse(game.status_icon("borrowed_strength"))
	await test._shot("09_magic")
	Input.warp_mouse(Vector2(640, 700))
	await test._key(KEY_A)
	await test._shot("10_magic_list")
	await test._key(KEY_ESCAPE)
	await _settle(test)
	if not game.status_line("").contains("list false"):
		return test._fail("Escape should close the list")
	print("Status icons passed. ", game.status_line(""))

static func _settle(test: Node) -> void:
	for i in 3:
		await test.get_tree().process_frame
	await RenderingServer.frame_post_draw

static func _click(test: Node, button: MouseButton, at: Vector2) -> void:
	for pressed in [true, false]:
		var ev := InputEventMouseButton.new()
		ev.button_index = button
		ev.position = at
		ev.global_position = at
		ev.pressed = pressed
		preload("res://tests/shield.gd").send(ev)
	await test.get_tree().process_frame
