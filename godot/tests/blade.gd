extends RefCounted

# The Dungeon Blade: a piece shown to Hild, Hild at the forge, and the
# two things that can be made of the sword when it is whole. The run goes
# down one road, turns back, and goes down the other.

static func run(test: Node) -> void:
	var game: Node = test.game
	await test._key(KEY_ENTER)
	await test._key(KEY_ENTER)
	await test._decline_guide()
	game.camp_checkpoint(104, 79, 400, 0, false)
	await _settle(test)
	if not game.blade_line("").contains("steel Unfound"):
		return test._fail("Nobody has seen a piece. " + game.blade_line(""))

	# The pieces, and the smith.
	game.blade_line("pieces")
	game.blade_line("smith")
	await _settle(test)
	await test._key(KEY_I)
	await test._menu_of("piece of a blade")
	await test._shot("01_a_third_of_a_sword")
	await test._key(KEY_ESCAPE)
	await test._key(KEY_I)
	if not game.do_in_reach("Talk to") or not await _say(test, "Can you tell me what this was"):
		return test._fail("Hild looks at the piece. " + game.dialogue_line())
	await test._shot("02_eleven_times")
	for part in ["Could you put it together", "There's something else", "I have all three"]:
		if not await _say(test, part):
			return test._fail("No reply holds '%s'. %s" % [part, game.dialogue_line()])
		if part.begins_with("Could"):
			await test._shot("03_what_it_would_take")
	# The buyer's guard may walk up while the smith packs.
	for n in 900:
		await test.get_tree().process_frame
		if game.dialogue_line() != "":
			await test._key(KEY_ESCAPE)
			break
	var line: String = game.blade_line("")
	if not line.contains("hild Some(Out)") or not line.contains("steel Read"):
		return test._fail("She comes. " + line)
	await _settle(test)
	await test._shot("04_the_smithy_is_empty")
	await test._key(KEY_U)
	await _settle(test)
	await test._shot("05_the_leads_page")
	await test._key(KEY_U)

	# The forge.
	if game.blade_line("field") == "refused":
		return test._fail("The way to the forge is open. " + game.region_line(""))
	await _settle(test)
	game.blade_line("hammer")
	game.blade_line("forge")
	await _settle(test)
	await test._shot("06_by_the_fire")
	for n in 4:
		if not game.do_in_reach("Work the pieces"):
			return test._fail("The pieces go in the fire, heat %d. %s" % [n + 1, game.blade_line("")])
		await _settle(test)
	line = game.blade_line("")
	if not line.contains("steel Nordic") or not line.contains("pieces 0"):
		return test._fail("The Blade is whole. " + line)
	await test._shot("07_the_dungeon_blade")

	# What is behind the red tent's offer.
	if game.blade_line("tent") == "refused":
		return test._fail("The red tent stands. " + game.blade_line(""))
	await _settle(test)
	if not game.do_in_reach("Talk to") or not await _say(test, "What do you make of this"):
		return test._fail("Ysveth looks at the sword. " + game.dialogue_line())
	await test._shot("08_what_it_lacks")
	await test._key(KEY_ESCAPE)
	await _settle(test)

	# The other road first: Radnar and his mother's song.
	game.blade_line("last")
	game.blade_line("guide")
	await _settle(test)
	if not game.do_in_reach("Talk to") or not await _say(test, "What do you hear in this"):
		return test._fail("Radnar sees the sword. " + game.dialogue_line())
	await test._shot("09_radnar_and_the_sword")
	if not await _say(test, "Here's the skin"):
		return test._fail("He sings. " + game.dialogue_line())
	await test._shot("10_it_was_underlined")
	await test._key(KEY_ESCAPE)
	await _settle(test)
	line = game.blade_line("")
	if not line.contains("steel Elven") or not line.contains("gone true"):
		return test._fail("He is in the sword. " + line)
	await test._shot("11_an_empty_bench")
	await test._key(KEY_I)
	await test._menu_of("speaking blade")
	await test._shot("12_what_can_be_asked_of_it")
	await test._choose("Speak with")
	await _settle(test)
	await test._shot("13_the_face_in_the_steel")
	if not await _say(test, "What is it like in there"):
		return test._fail("He answers. " + game.dialogue_line())
	await test._key(KEY_ESCAPE)
	await _settle(test)

	# And the bound one, to see it and what its hunger does.
	line = game.blade_line("hungry")
	await _settle(test)
	if not line.contains("steel Blood") or not line.contains("held true"):
		return test._fail("The bound one is in hand. " + line)
	line = game.blade_line("starve 3")
	await _settle(test)
	if not line.contains("hunger 3") or not game.status_line("").contains("blade_hunger"):
		return test._fail("It is hungry. " + line + " " + game.status_line(""))
	await test._shot("14_a_hungry_sword")
	await test._key(KEY_I)
	await test._menu_of("hungry blade")
	await test._choose("Feed it from your own arm")
	await _settle(test)
	await test._key(KEY_ESCAPE)
	line = game.blade_line("")
	print("end: ", line)
	if not line.contains("hunger 0"):
		return test._fail("It has been fed. " + line)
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
