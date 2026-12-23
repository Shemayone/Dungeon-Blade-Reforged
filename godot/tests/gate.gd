extends RefCounted

# Who opened the gate: a dead rider and his letter, the sergeant in the
# crypt, the key, what is said in the red tent and what is said to the
# chamberlain. Then the deep: the two in the door who will not let the
# princess by, the Wyrm, and whoever comes for its place.

static func run(test: Node) -> void:
	var game: Node = test.game
	await test._key(KEY_ENTER)
	await test._key(KEY_ENTER)
	await test._decline_guide()
	game.gate_line("act2")

	# What the dead have on them.
	if game.gate_line("rider") == "refused":
		return test._fail("A rider lies on the moor. " + game.gate_line(""))
	await _settle(test)
	await test._shot("01_a_rider_in_the_heather")
	if not game.do_in_reach("Search"):
		return test._fail("He can be searched. " + game.gate_line(""))
	await _settle(test)
	if not game.gate_line("").contains("known 1"):
		return test._fail("The letter is read. " + game.gate_line(""))
	await test._key(KEY_U)
	await _settle(test)
	await test._key(KEY_TAB)
	await _settle(test)
	await test._shot("02_the_sergeants_letter")
	await test._key(KEY_U)
	if game.gate_line("sergeant") == "refused":
		return test._fail("The sergeant got further. " + game.gate_line(""))
	game.dread_line(0)
	if not game.has_light():
		await test._key(KEY_L)
	await _settle(test)
	await test._shot("03_his_boots_beside_him")
	if not game.do_in_reach("Search"):
		return test._fail("So can he. " + game.gate_line(""))
	game.gate_line("iron")
	await test._key(KEY_KP_5)
	await _settle(test)
	if not game.gate_line("").contains("known 3"):
		return test._fail("The key says whose it was. " + game.gate_line(""))
	await test._key(KEY_I)
	await test._menu_of("castle key")
	await test._shot("04_a_key_with_a_name")
	await test._key(KEY_ESCAPE)
	await test._key(KEY_I)

	# The man at the hiring post, and the tent.
	game.story_line("camp")
	await test._key(KEY_KP_5)
	if game.dialogue_line() != "":
		await test._key(KEY_ESCAPE)
	if game.gate_line("threlk") == "refused":
		return test._fail("He is in camp. " + game.gate_line(""))
	await _settle(test)
	await test._shot("05_the_kings_chamberlain")
	if not game.do_in_reach("Talk to") or not game.dialogue_line().contains("Hamon Threlk"):
		return test._fail("He gets up from his stool. " + game.dialogue_line())
	for part in ["What happened the night", "How many keys"]:
		if not await _say(test, part):
			return test._fail("No reply holds '%s'. %s" % [part, game.dialogue_line()])
	await test._shot("06_three_keys")
	await test._key(KEY_ESCAPE)
	game.gate_line("tent")
	await _settle(test)
	if not game.do_in_reach("Talk to") or not await _say(test, "You opened the gate."):
		return test._fail("She is told to her face. " + game.dialogue_line())
	await test._shot("07_nobody_pours_any_tea")
	for part in ["Why?", "Are you sorry?"]:
		if not await _say(test, part):
			return test._fail("No reply holds '%s'. %s" % [part, game.dialogue_line()])
	await test._shot("08_one_on_its_side")
	await test._key(KEY_ESCAPE)
	game.gate_line("threlk")
	await _settle(test)
	if not game.do_in_reach("Talk to") or not await _say(test, "She is in the red tent"):
		return test._fail("He is given her name. " + game.dialogue_line())
	await test._shot("09_two_cups_on_a_table")
	await test._key(KEY_ESCAPE)
	await _settle(test)
	if not game.gate_line("").begins_with("gate Given") or not game.gate_line("").contains("tent false"):
		return test._fail("The tent is empty. " + game.gate_line(""))
	# She is still down there, so the journal opens at the lead.
	await test._key(KEY_U)
	await _settle(test)
	await test._shot("10_the_leads_page")
	await test._key(KEY_U)

	# The door of the last hall, with the Wyrm awake behind her.
	game.story_line("walk 11")
	game.ending_line("act3")
	game.gathering_line("trust 6")
	game.depths_line("open")
	game.depths_line("stair")
	test._alone_deep()
	if game.depths_line("down").begins_with("could not"):
		return test._fail("The stair down to the deep is taken.")
	test._alone_deep()
	game.wyrm_line("her")
	game.steal_line("away")
	game.steal_line("chains")
	game.steal_line("carry")
	game.gathering_line("keepers")
	game.gate_line("door")
	game.dread_line(0)
	if not game.has_light():
		await test._key(KEY_L)
	await test._key(KEY_KP_5)
	await _settle(test)
	if game.reply_index("Come here and look at her") < 0:
		return test._fail("Two in the door. " + game.dialogue_line() + game.gate_line(""))
	await test._shot("11_two_in_the_door")
	await test._key(KEY_ESCAPE)
	await _settle(test)

	# The Wyrm falls, and she comes for its place.
	game.wyrm_line("hall 12")
	game.gate_line("slay")
	game.gate_line("come")
	game.gate_line("answer")
	game.dread_line(0)
	await _settle(test)
	if not game.do_in_reach("Talk") or not game.dialogue_line().contains("Ysveth"):
		return test._fail("She asks. " + game.dialogue_line() + game.gate_line(""))
	await test._shot("12_her_last_offer")
	if not await _say(test, "What would you do with it?"):
		return test._fail("She is asked. " + game.dialogue_line())
	await test._shot("13_and_i_would_say_thank_you")
	if not await _say(test, "She will fight you"):
		return test._fail("She is refused. " + game.dialogue_line())
	if game.dialogue_line() != "":
		await test._key(KEY_ESCAPE)
	await _settle(test)
	var line: String = game.gate_line("")
	print("the fight: ", line)
	if not line.contains("fighting true") or not line.contains("riders 3"):
		return test._fail("Three of the king's riders come for her. " + line)
	await test._shot("14_the_last_of_the_blood")
	game.gate_line("beat")
	await _settle(test)
	line = game.gate_line("")
	print("end: ", line)
	if not line.ends_with("crown Beaten"):
		return test._fail("She is beaten. " + line)
	await test._shot("15_nobody_has_it")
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
