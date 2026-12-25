extends RefCounted

# For Vergevil, from the promise to the feast: the talk at the hiring post,
# the Leads page and its ring on the map, the couple's tomb, the husband
# who will not stay down, and the coffin broken for good.
static func run(test: Node) -> void:
	var game: Node = test.game
	await test._key(KEY_ENTER)
	await test._key(KEY_ENTER)
	await test._decline_guide()
	game.camp_checkpoint(104, 79, 400, 0, false)
	await _settle(test)
	if not game.leads_line("").contains("stage Unasked"):
		return test._fail("Nothing is asked of a stranger. " + game.leads_line(""))

	# She asks only somebody she knows.
	game.leads_line("ready")
	await _settle(test)
	if not game.do_in_reach("Talk to"):
		return test._fail("Varashi is at the hiring post.")
	await _settle(test)
	# The fire comes first, and it is what she remembers the looter by.
	await test._shot("00_at_the_post")
	if not await _say(test, "in that brazier"):
		return test._fail("She feeds the fire. " + game.dialogue_line())
	await test._shot("00_gristle_for_the_fire")
	for part in ["Take a lump", "You were a shaman", "What happened to the drum", "What did you write back"]:
		if not await _say(test, part):
			return test._fail("No reply holds '%s'. %s" % [part, game.dialogue_line()])
		if part == "You were a shaman":
			await test._shot("00_nine_winters")
	if not await _say(test, "something else") or not await _say(test, "your side of the brazier"):
		return test._fail("The seat by the fire is kept. " + game.dialogue_line())
	if game.reply_index("What does your name mean") >= 0:
		return test._fail("She does not tell a stranger her name.")
	if not await _say(test, "something else"):
		return test._fail("Back to her first page.")
	if not await _say(test, "watching that hill"):
		return test._fail("She has been watching the hill. " + game.dialogue_line())
	await test._shot("01_she_is_counting")
	for part in ["give you a lot of room", "Who is it that", "I'll hold the light"]:
		if not await _say(test, part):
			return test._fail("No reply holds '%s'. %s" % [part, game.dialogue_line()])
	await test._shot("02_a_promise")
	await test._key(KEY_ESCAPE)
	var line: String = game.leads_line("")
	print("promised: ", line)
	if not line.contains("stage Search") or not line.contains("pins 1"):
		return test._fail("The promise is on the map. " + line)
	await test._key(KEY_U)
	await _settle(test)
	if not game.leads_line("").contains("page 1"):
		return test._fail("The journal opens on the leads. " + game.leads_line(""))
	await test._shot("03_leads")
	await test._key(KEY_TAB)
	await _settle(test)
	if not game.leads_line("").contains("page -1"):
		return test._fail("Tab turns to what has been read.")
	await test._shot("04_what_was_read")
	await test._key(KEY_U)

	# She comes along for nothing.
	if not game.do_in_reach("Talk to") or not await _say(test, "Come with me and find"):
		return test._fail("She comes along. " + game.dialogue_line())
	await _settle(test)
	if game.dialogue_line() != "":
		await test._key(KEY_ESCAPE)
	if not game.leads_line("").contains("hands 1"):
		return test._fail("She is out with the looter. " + game.leads_line(""))

	# The ring round its mound on the map of the moor.
	game.leads_line("mound")
	await _settle(test)
	await test._shot("05_the_mound")
	await test._key(KEY_M)
	await test._key(KEY_TAB)
	await _settle(test)
	if not game.burial_line().contains("couple's tomb"):
		return test._fail("The map names the place. " + game.burial_line())
	await test._shot("05_the_ring")
	await test._key(KEY_ESCAPE)

	# The tomb of the couple, and who is lying in it.
	line = game.leads_line("tomb")
	await _settle(test)
	await test._shot("05_two_coffins")
	await test._key(KEY_X)
	await _settle(test)
	line = game.leads_line("")
	if not line.contains("stage Found"):
		if not game.do_in_reach("Open"):
			return test._fail("Her coffin opens. " + line)
		await _settle(test)
		line = game.leads_line("")
	print("found: ", line)
	if not line.contains("stage Found groom") and not line.contains("groom true"):
		return test._fail("He is in it, and the husband gets up. " + line)
	await test._shot("06_found_and_seen")
	await test._key(KEY_M)
	await _settle(test)
	await test._shot("07_the_level_below")
	await test._key(KEY_ESCAPE)

	# Home, and what came home with him.
	line = game.leads_line("home")
	if not line.contains("stage Home"):
		return test._fail("He walks home. " + line)
	line = game.leads_line("night")
	if not line.contains("stage Cursed"):
		return test._fail("He is cold by morning. " + line)
	line = game.leads_line("him")
	await _settle(test)
	if not game.do_in_reach("Talk to"):
		return test._fail("He can be spoken to.")
	await _settle(test)
	await test._shot("08_vergevil")
	if not await _say(test, "for his supper"):
		return test._fail("He sits over his supper. " + game.dialogue_line())
	await test._shot("08_the_other_voice")
	for part in ["I'm home now", "Give him the salt"]:
		if not await _say(test, part):
			return test._fail("No reply holds '%s'. %s" % [part, game.dialogue_line()])
	await test._shot("08_salt")
	if not await _say(test, "Does she ever argue") or not game.dialogue_line().contains("Empathy: 2d6"):
		return test._fail("What the voice leaves out is a check. " + game.dialogue_line())
	await test._shot("08_does_she_argue")
	if not await _say(test, "something else") or not await _say(test, "Who do you dream about"):
		return test._fail("He tells the name. " + game.dialogue_line())
	await test._shot("09_the_name")
	await test._key(KEY_ESCAPE)
	await test._key(KEY_U)
	await _settle(test)
	await test._shot("10_leads_with_days")
	await test._key(KEY_U)

	# The husband gets up again until her coffin is broken.
	game.leads_line("tomb")
	await _settle(test)
	if not game.leads_line("").contains("groom true"):
		return test._fail("He gets up for anyone near it. " + game.leads_line(""))
	await test._shot("11_the_husband")
	if not game.leads_line("down").contains("groom false"):
		return test._fail("He goes down.")
	await _settle(test)
	if not game.do_in_reach("Break"):
		return test._fail("The coffin can be broken now. " + game.leads_line(""))
	await _settle(test)
	line = game.leads_line("")
	print("broken: ", line)
	if not line.contains("stage Cold"):
		return test._fail("Nothing calls him back. " + line)
	await test._shot("12_broken")
	line = game.leads_line("home")
	await _settle(test)
	await test._shot("13_the_feast")
	await test._key(KEY_U)
	await _settle(test)
	await test._shot("14_what_is_read_again")
	await test._key(KEY_U)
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
