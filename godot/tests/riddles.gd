extends RefCounted

# The two who can be spoken with at the end: the Wyrm through its slab and
# in its hall, and the princess on the moor and at the king's fire. On the
# way, the others who have more to say: the guide, the chamberlain and the
# keepers of the seal.

const Gate := preload("res://tests/gate.gd")

static func run(test: Node) -> void:
	var game: Node = test.game
	await test._key(KEY_ENTER)
	await test._keys(KEY_DOWN, 4)
	await test._key(KEY_ENTER)
	if game.dialogue_line() != "":
		await test._key(KEY_ESCAPE)
	game.gathering_line("region")

	# The others in camp who have more to say.
	game.story_line("camp")
	game.gate_line("act2")
	await test._key(KEY_KP_5)
	if game.dialogue_line() != "":
		await test._key(KEY_ESCAPE)
	if game.gate_line("threlk") == "refused":
		return test._fail("He has his stool in camp. " + game.gate_line(""))
	await Gate._settle(test)
	if not game.do_in_reach("Talk to"):
		return test._fail("The chamberlain is in camp. " + game.gate_line(""))
	if not await _says(test, ["Ask me your four questions."]):
		return
	await test._shot("01_one_of_four")
	if not await _says(test, ["I was running.", "Towards the door."]):
		return
	await test._key(KEY_ESCAPE)
	if not game.stand_by_trader("keepers") or not game.do_in_reach("Talk to"):
		return test._fail("The keepers have their stall. " + game.dialogue_line())
	if not await _says(test, ["May we talk about you"]):
		return
	await test._shot("02_we_may_even_know")
	await test._key(KEY_ESCAPE)

	game.ending_line("act3")
	game.dread_line(0)

	# A polite knock, from underneath.
	game.depths_line("stair")
	test._alone_deep()
	if game.deep_talk_line("slab") == "refused":
		return test._fail("The slab can be stood at.")
	if not game.has_light():
		await test._key(KEY_L)
	await test._key(KEY_KP_5)
	await Gate._settle(test)
	if not game.log_markup().contains("Somebody knocks"):
		return test._fail("It knocks. " + game.deep_talk_line(""))
	await test._shot("03_a_polite_knock")
	if not game.do_in_reach("Talk to") or not game.dialogue_line().contains("clears its throat"):
		return test._fail("It is answered. " + game.dialogue_line())
	await test._shot("04_a_voice_under_the_slab")
	if not await _says(test, ["Go on, then. Ask."]):
		return
	await test._shot("05_goes_down_full")
	if not await _says(test, ["Me.", "You owe me", "How does anyone get out of the way"]):
		return
	await test._shot("06_it_breathes_in_first")
	if not game.deep_talk_line("").ends_with("right 1 owed false"):
		return test._fail("One right, and paid for. " + game.deep_talk_line(""))
	await test._key(KEY_ESCAPE)

	# Round to the front.
	game.depths_line("open")
	game.depths_line("stair")
	test._alone_deep()
	if game.depths_line("down").begins_with("could not"):
		return test._fail("The stair down to the deep is taken.")
	test._alone_deep()
	game.dread_line(0)
	game.wyrm_line("hall 9")
	await test._key(KEY_KP_5)
	await Gate._settle(test)
	if not game.dialogue_line().contains("left-hand lean"):
		return test._fail("It knows who it is. " + game.dialogue_line())
	await test._shot("07_the_left_hand_lean")
	if not await _says(test, ["I'll play."]):
		return
	await test._shot("08_one_for_the_dark")
	if not await _says(test, ["My shadow."]):
		return
	# Put down, and taken up again in the dark.
	await test._key(KEY_ESCAPE)
	if not game.do_in_reach("Talk to") or not game.dialogue_line().contains("I'm still here"):
		return test._fail("It is still there. " + game.dialogue_line())
	if not await _says(test, ["Another.", "Your last breath.", "You owe me"]):
		return
	await test._shot("09_what_shall_it_be")
	if not await _says(test, ["What holds you together?"]):
		return
	if not game.ways_line("").contains("hidden 0"):
		return test._fail("The three spikes are known. " + game.ways_line(""))
	await test._shot("10_nails_with_red_string")
	await test._key(KEY_ESCAPE)
	if not game.do_in_reach("Talk to"):
		return test._fail("Once more. " + game.dialogue_line())
	if not await _says(test, ["Let me ask you one.", "a digger with clean hands"]):
		return
	await test._shot("11_what_a_buyer_is")
	await test._key(KEY_ESCAPE)
	if not game.do_in_reach("Talk to"):
		return test._fail("And once more. " + game.dialogue_line())
	if not await _says(test, ["That's enough games"]):
		return
	if not game.deep_talk_line("").contains("counting true"):
		return test._fail("It counts. " + game.deep_talk_line(""))
	await test._shot("12_i_was_very_well_brought_up")
	for i in 12:
		if game.log_markup().contains("here I come"):
			break
		await test._key(KEY_KP_5)
	if not game.log_markup().contains("here I come"):
		return test._fail("Here it comes. " + game.deep_talk_line(""))

	# Out of there with her, and up onto the moor.
	game.wyrm_line("her")
	game.steal_line("away")
	game.steal_line("chains")
	game.dread_line(0)
	game.story_line("camp")
	await test._key(KEY_KP_5)
	if game.dialogue_line() != "":
		await test._key(KEY_ESCAPE)
	if game.deep_talk_line("sky") == "refused":
		return test._fail("She is on the moor with the looter. " + game.steal_line(""))
	game.dread_line(4)
	await Gate._settle(test)
	if not game.do_in_reach("Talk to") or not game.dialogue_line().contains("What is that one called?"):
		return test._fail("She has stopped. " + game.dialogue_line())
	await test._shot("13_what_is_that_one_called")
	if not await _says(test, ["What is what called?", "A grouse."]):
		return
	await test._shot("14_no_thank_you")
	await test._key(KEY_ESCAPE)
	if not game.do_in_reach("Talk to"):
		return test._fail("She keeps up slowly. " + game.dialogue_line())
	if not await _says(test, ["has promised a reward", "Your hand.", "Not until you've slept."]):
		return
	await test._shot("15_with_the_shutters_open")
	await test._key(KEY_ESCAPE)
	await test._finish()

# Says these one after another, and stops the run at the one it cannot.
static func _says(test: Node, parts: Array) -> bool:
	for part in parts:
		if not await Gate._say(test, part):
			test._fail("No reply holds '%s'. %s" % [part, test.game.dialogue_line()])
			return false
	return true
