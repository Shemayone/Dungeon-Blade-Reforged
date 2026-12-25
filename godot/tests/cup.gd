extends RefCounted

# The elven cup: a cup of fresh blood that cannot be poured, Radnar's
# lesson, the pouring from the right-click menu, and what the third skin
# finds.
const TILE := 64

static func run(test: Node) -> void:
	var game: Node = test.game
	await test._key(KEY_ENTER)
	await test._key(KEY_ENTER)
	await test._decline_guide()
	game.camp_checkpoint(104, 79, 400, 0, false)
	await _settle(test)
	if not game.cup_line("").contains("stage Unseen"):
		return test._fail("Nobody has seen a cup. " + game.cup_line(""))

	# The first cup, and no way to get the blood out of it.
	var line: String = game.cup_line("cup")
	await _settle(test)
	if not line.contains("stage Seen"):
		return test._fail("The cup is seen. " + line)
	await test._shot("01_a_cup_of_fresh_blood")
	await _menu_on_cup(test)
	print("before: ", game.context_line())
	if not game.context_line().contains("(x) Pour it into something"):
		return test._fail("It does not pour for a stranger. " + game.context_line())
	await test._shot("02_it_will_not_pour")
	await test._key(KEY_ESCAPE)

	# Radnar has smelled it.
	game.cup_line("home")
	await _settle(test)
	game.cup_line("radnar")
	await _settle(test)
	if not game.do_in_reach("Talk to") or not await _say(test, "I found a cup of blood"):
		return test._fail("He asks about the cup. " + game.dialogue_line())
	await test._shot("03_radnar_has_smelled_it")
	for part in ["A line?", "Show me how to bring it"]:
		if not await _say(test, part):
			return test._fail("No reply holds '%s'. %s" % [part, game.dialogue_line()])
	await test._shot("04_the_lesson")
	await test._key(KEY_ESCAPE)
	if not game.cup_line("").contains("stage Wanted"):
		return test._fail("He has asked for it. " + game.cup_line(""))
	await test._key(KEY_U)
	await _settle(test)
	await test._shot("05_the_leads_page")
	await test._key(KEY_U)

	# Another cup, and this time it pours.
	game.cup_line("cup")
	await _settle(test)
	await _menu_on_cup(test)
	print("after: ", game.context_line())
	await test._shot("06_what_it_can_be_poured_into")
	await test._choose("Pour it into the empty waterskin")
	await _settle(test)
	line = game.cup_line("")
	if not line.contains("skins 1"):
		return test._fail("The blood is in the skin. " + line)
	await test._key(KEY_I)
	await test._menu_of("skin of blood")
	await test._shot("07_a_skin_of_elven_blood")
	await test._key(KEY_ESCAPE)
	await test._key(KEY_I)

	# The first skin, the third, and the search.
	game.cup_line("home")
	await _settle(test)
	game.cup_line("radnar")
	await _settle(test)
	if not game.do_in_reach("Talk to") or not await _say(test, "It didn't leave a line"):
		return test._fail("He takes the first. " + game.dialogue_line())
	await test._shot("08_juniper")
	await test._key(KEY_ESCAPE)
	line = game.cup_line("skins")
	await _settle(test)
	if not game.do_in_reach("Talk to") or not await _say(test, "That's three"):
		return test._fail("He takes the third. " + game.dialogue_line())
	await test._shot("09_what_they_are_for")
	for part in ["What were they like", "I'll stand with you", "pointing at the barrows"]:
		if not await _say(test, part):
			return test._fail("No reply holds '%s'. %s" % [part, game.dialogue_line()])
	await test._shot("10_the_search")
	if not await _say(test, "pointing at you"):
		return test._fail("It points at him. " + game.dialogue_line())
	await test._shot("11_the_last_of_them")
	if not await _say(test, "Did she teach you anything"):
		return test._fail("He has two things to teach. " + game.dialogue_line())
	await test._shot("12_two_games")
	await test._key(KEY_ESCAPE)
	line = game.cup_line("")
	print("end: ", line)
	if not line.contains("stage Last") or not line.contains("spells true"):
		return test._fail("He is the last. " + line)
	await test._key(KEY_U)
	await _settle(test)
	# With no promise open the journal opens at what was read.
	await test._key(KEY_TAB)
	await _settle(test)
	await test._shot("13_nobody_else")
	await test._key(KEY_U)
	await test._finish()

# A right click on the cup, wherever it stands beside the looter.
static func _menu_on_cup(test: Node) -> void:
	var at: PackedStringArray = test.game.cup_line("").get_slice(" cup ", 1).get_slice(" ", 0).split(",")
	for frame in 30:
		await test.get_tree().process_frame
	await test._click(640 + TILE * int(at[0]), 360 + TILE * int(at[1]), MOUSE_BUTTON_RIGHT)
	await _settle(test)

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
