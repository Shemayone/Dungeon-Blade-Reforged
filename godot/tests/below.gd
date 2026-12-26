extends RefCounted

# The people below: supper in the lit room, a body at the three skulls,
# the king of the ghouls and his letter, and the lamplighter by daylight.
# Then the two other roads: the king gets up, and the lamps go out.

static func run(test: Node) -> void:
	var game: Node = test.game
	await test._key(KEY_ENTER)
	await test._key(KEY_ENTER)
	await test._decline_guide()
	game.camp_checkpoint(104, 79, 400, 0, false)
	await _settle(test)

	# The first field with a maze under it.
	if game.blade_line("field") == "refused":
		return test._fail("The way to a maze is open. " + game.region_line(""))
	await _settle(test)
	var line: String = game.below_line("maze")
	if not line.contains("placed true"):
		return test._fail("Somebody lives down here. " + line)
	game.below_line("home")
	await _settle(test)
	await test._shot("01_the_lit_room")
	if not game.do_in_reach("Talk to") or not game.dialogue_line().contains("Aunt Taper"):
		return test._fail("She trims the lamp. " + game.dialogue_line())
	await test._shot("02_that_is_somebodys")
	for part in ["Sit down in the chair", "How long ago", "There's something else", "Some of the beds"]:
		if not await _say(test, part):
			return test._fail("No reply holds '%s'. %s" % [part, game.dialogue_line()])
		if part.begins_with("How"):
			await test._shot("03_they_count_in_oil")
	await test._shot("04_the_arrangement")
	await test._key(KEY_ESCAPE)
	await _settle(test)

	# The three skulls.
	game.below_line("body")
	line = game.below_line("skulls")
	await _settle(test)
	if not line.contains("skulls true"):
		return test._fail("Three skulls. " + line)
	await test._key(KEY_I)
	await test._menu_of("wrapped body")
	await test._shot("05_something_wrapped")
	await test._key(KEY_ESCAPE)
	await test._key(KEY_I)
	if not game.do_in_reach("Leave a body at") or not game.below_line("").contains("aside true"):
		return test._fail("They let the looter by. " + game.below_line(""))
	await _settle(test)
	await test._shot("06_the_three_skulls")

	# At the king's table.
	game.below_line("court")
	await _settle(test)
	await test._shot("07_the_kings_table")
	if not game.do_in_reach("Talk to") or not game.dialogue_line().contains("King Ermund"):
		return test._fail("The king receives. " + game.dialogue_line())
	for part in ["You've been eating", "And if somebody had already"]:
		if not await _say(test, part):
			return test._fail("No reply holds '%s'. %s" % [part, game.dialogue_line()])
		if part.begins_with("You"):
			await test._shot("08_eleven_times_since_the_thaw")
	if game.below_line("").contains("people Hunted") and not await _say(test, "Nobody but you could"):
		return test._fail("He can be asked again. " + game.dialogue_line())
	if not game.below_line("").contains("people Bargain"):
		return test._fail("He will try it. " + game.below_line(""))
	await test._key(KEY_ESCAPE)
	for n in 3:
		game.below_line("body")
		game.below_line("skulls")
		await _settle(test)
		if not game.do_in_reach("Leave a body at"):
			return test._fail("One more at the skulls. " + game.below_line(""))
		await _settle(test)
	game.below_line("court")
	await _settle(test)
	if not game.do_in_reach("Talk to") or not await _say(test, "How was it?"):
		return test._fail("They have eaten. " + game.dialogue_line())
	await test._shot("09_the_napkin")
	await test._key(KEY_ESCAPE)
	game.below_line("home")
	await _settle(test)
	if not game.do_in_reach("Talk to") or not await _say(test, "He's written to you"):
		return test._fail("She reads it. " + game.dialogue_line())
	await test._shot("10_theyre_late")
	await test._key(KEY_ESCAPE)
	await test._key(KEY_U)
	await _settle(test)
	# With no promise open the journal opens at what was read.
	await test._key(KEY_TAB)
	await _settle(test)
	await test._shot("11_the_leads_page")
	await test._key(KEY_U)

	# The lamplighter by daylight.
	game.below_line("clerk")
	game.below_line("day")
	if game.below_line("lighter") == "refused":
		return test._fail("He has come up to look. " + game.below_line(""))
	await _settle(test)
	await test._shot("12_tied_to_a_peg")
	if not game.do_in_reach("Talk to") or not await _say(test, "Why are you tied"):
		return test._fail("He is asked. " + game.dialogue_line())
	await test._shot("13_so_i_dont_fall_up")
	if not await _say(test, "What do you think of it") and not await _say(test, "There's something else"):
		return test._fail("He is asked again. " + game.dialogue_line())
	await test._key(KEY_ESCAPE)
	await _settle(test)

	# The king gets up, and after that the lamps go out.
	game.below_line("court")
	game.below_line("duel")
	await _settle(test)
	await test._shot("14_at_table")
	game.below_line("home")
	game.below_line("sold")
	await _settle(test)
	await test._shot("15_the_lamps_are_out")
	line = game.below_line("")
	print("end: ", line)
	if not line.contains("people Sold") or not line.contains("dark true"):
		return test._fail("The lamps are out. " + line)

	# And the clerk at the hiring post has something to sign.
	game.below_line("clerk")
	game.below_line("day")
	game.below_line("clerk")
	await _settle(test)
	if not game.do_in_reach("Talk to") or not await _say(test, "You have a share"):
		return test._fail("There is a share. " + game.dialogue_line())
	await test._shot("16_nobody")
	await test._finish()

# Chooses the reply that holds these words, by its number.
static func _say(test: Node, part: String) -> bool:
	var index: int = test.game.reply_index(part)
	if index < 0:
		return false
	test.game.choose_reply(index)
	await _settle(test)
	return true

static func _settle(test: Node) -> void:
	for n in 4:
		await test.get_tree().process_frame
