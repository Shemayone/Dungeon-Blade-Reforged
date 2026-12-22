extends RefCounted

# The prepared mage has a spellbook, a Fire Hands scroll, an empty
# amphora and one flask. Only the list selection uses a script hook.
static func run(test: Node) -> void:
	var game: Node = test.game
	if not game.qa_magic_start("schools", 7):
		return test._fail("Could not prepare the school practice field")
	await test._key(KEY_Z)
	var rows: String = game.qa_rows()
	if game.screen_line() != "rites" or not rows.contains("Study Mistform") or not rows.contains("Wind Blow"):
		return test._fail("The mage's list is missing a spell or book lesson. " + rows)
	await test._shot("01_school_menu")
	if not game.qa_highlight("Fill an amphora of oil"):
		return test._fail("No oil supply in the mage's list. " + rows)
	await test._key(KEY_ENTER)
	var filled: String = game.qa_school_state()
	if not filled.contains("tick 100 pots 1 scrolls 1 books 1 oil 0 fire 0"):
		return test._fail("The amphora was not filled in one turn. " + filled)
	for cancel in [true, false]:
		await test._key(KEY_Z)
		if not game.qa_highlight("Throw the amphora of oil"):
			return test._fail("The filled amphora cannot be thrown. " + game.qa_rows())
		await test._key(KEY_ENTER)
		await test._keys(KEY_RIGHT, 3)
		if game.qa_school_state() != filled:
			return test._fail("Aiming spent a turn or broke the vessel")
		if cancel:
			await test._key(KEY_ESCAPE)
			if game.qa_school_state() != filled:
				return test._fail("Cancelling the throw changed the field")
		else:
			await test._snap("02_aim")
			await test._key(KEY_ENTER)
	var thrown: String = game.qa_school_state()
	if not thrown.contains("tick 200 pots 0 scrolls 1 books 1 oil 9 fire 0"):
		return test._fail("The impact should leave nine tiles of oil. " + thrown)
	await test._shot("03_oil")
	await test._key(KEY_Z)
	if not game.qa_highlight("Read Fire Hands once"):
		return test._fail("No casting row for the Fire Hands scroll. " + game.qa_rows())
	await test._key(KEY_ENTER)
	await test._key(KEY_RIGHT)
	if game.qa_school_state() != thrown:
		return test._fail("The spell was spent before confirmation")
	await test._key(KEY_ENTER)
	var cast: String = game.qa_school_state()
	if not cast.contains("tick 300 pots 0 scrolls 0 books 1 oil 0 fire 9"):
		return test._fail("The scroll should ignite the oil and leave the book. " + cast + game.qa_probe_events())
	await test._shot("04_fire_hands")
	print("Schools practice passed. ", cast)
