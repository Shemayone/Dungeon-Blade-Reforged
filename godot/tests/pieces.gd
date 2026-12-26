extends RefCounted

# The great traps of the mounds: a stone let go, a covered pit of spears,
# and oil lit by its flint, by a foot on the plate and by the lever.
static func run(test: Node) -> void:
	var game: Node = test.game
	await test._key(KEY_ENTER)
	await test._key(KEY_ENTER)
	test._alone()

	for piece in ["stone", "oil", "spears"]:
		var line: String = game.piece_line(piece)
		if line.begins_with("piece none"):
			return test._fail("the field has one: " + piece)
		await test._shot("01_%s_before" % piece)
		line = game.piece_line("tread")
		await test.get_tree().create_timer(0.3).timeout
		print(piece, ": ", line)
		if not line.contains("sprung true"):
			return test._fail("a foot on the plate sets it off: " + line)
		await test._shot("02_%s_sprung" % piece)
		if piece == "oil" and not line.contains("fires 0"):
			return test._fail("the oil runs before it burns: " + line)
		if piece == "spears":
			break
		for turn in 4:
			await test._key(KEY_KP_5)
			await test.get_tree().create_timer(0.2).timeout
			await test._shot("03_%s_%d" % [piece, turn])
		line = game.piece_line("")
		if piece == "oil" and line.contains("fires 0"):
			return test._fail("the flint lights the oil: " + line)

	await test._finish()


# The lever by itself: the oil is let go, held, and lit.
static func lever(test: Node) -> void:
	var game: Node = test.game
	await test._key(KEY_ENTER)
	await test._key(KEY_ENTER)
	test._alone()
	game.piece_line("oil")
	game.piece_line("show")
	game.piece_line("lever")
	await test._shot("04_lever")
	for step in ["looses", "holds", "lights"]:
		var line: String = game.piece_line("pull")
		await test.get_tree().create_timer(0.3).timeout
		await test._shot("04_lever_%s" % step)
		line = game.piece_line("")
		print("lever ", step, ": ", line)
		if line.contains("fires 0") != (step != "lights"):
			return test._fail("the lever %s: %s" % [step, line])
	await test._finish()
