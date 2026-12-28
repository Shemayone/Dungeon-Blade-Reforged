extends RefCounted

# The burglars of the camp who are out on the field by themselves: one
# digging between the mounds, a pair at a shut door until it gives way, one
# who goes in and is followed, a cairn that changes hands, and a fire at
# night with the pits of the day before in the morning.
static func run(test: Node) -> void:
	var game: Node = test.game
	await test._key(KEY_ENTER)
	await test._keys(KEY_DOWN, 7)
	await test._key(KEY_ENTER)
	await test._decline_guide()
	game.restock_line("post")
	if not game.do_in_reach("Take the trail"):
		return test._fail("The trail leads to a field.")
	test._alone()
	game.deep_line("bogwalker", true)

	# A rod tests the turf before the shovel goes in.
	var probe: String = game.wanderers_line("to probe")
	if not probe.contains("Probe "):
		return test._fail("A digger probes the turf before digging. " + probe)
	await test._shot("00_testing_the_turf")

	# Somebody digs a pit, and has something to say about it.
	game.wanderers_line("at 1250")
	var line: String = game.wanderers_line("to dig")
	if not line.contains("Dig ") or not line.contains("Pit("):
		return test._fail("Somebody digs between the mounds. " + line)
	await test._shot("01_a_trial_pit")
	if not await _ask(test):
		return
	await test._shot("02_what_for")
	await test._key(KEY_ESCAPE)

	# A deeper lead is optional. Asking does not reveal the map or take
	# the place of the ordinary question about work.
	if not game.do_in_reach("Talk to") or game.reply_index("deeper cairns") >= 0:
		return test._fail("Too soon for directions. " + game.dialogue_line())
	await test._key(KEY_ESCAPE)
	game.wanderers_line("landings")
	if not game.do_in_reach("Talk to"):
		return test._fail("The worker has moved away.")
	var lead: int = game.reply_index("deeper cairns")
	if lead < 0:
		return test._fail("No deeper lead. " + game.dialogue_line())
	game.choose_reply(lead)
	await test.get_tree().process_frame
	if not game.dialogue_line().contains("second stair"):
		return test._fail("No directions to a stair. " + game.dialogue_line())
	await test._shot("02a_deeper_cairn")
	await test._key(KEY_ESCAPE)

	# The digger sees a rich pack and calls out. Only the named piece goes.
	game.wanderers_line("rich")
	await test._key(KEY_KP_5)
	if not game.dialogue_line().contains("Give(ItemId") or not game.dialogue_line().contains("Stand(ItemId"):
		return test._fail("A digger demands a find. " + game.dialogue_line())
	await test._shot("02b_a_rich_pack")
	await test._key(KEY_2)
	var goods: String = game.wanderers_line("goods")
	if goods.contains("bronze mirror") or not goods.contains("ivory comb"):
		return test._fail("Hand over only the mirror. " + goods)

	# Two at a shut door: one digs, one carries, and it gets done.
	line = game.wanderers_line("to open")
	if not (line.contains("Unearth ") or line.contains("Break ")) or not line.contains("Carry "):
		return test._fail("A pair is at a door. " + line)
	await test._shot("03_a_pair_at_the_door")
	if not await _ask(test):
		return
	await test._key(KEY_1)
	if not game.dialogue_line().contains("StandAside"):
		return test._fail("They would leave it for silver. " + game.dialogue_line())
	await test._shot("04_whose_cairn")
	await test._key(KEY_ESCAPE)
	await test._key(KEY_KP_5)
	if not game.dialogue_line().contains("Help(StructureId"):
		return test._fail("The pair asks for help with the seal. " + game.dialogue_line())
	await test._shot("04b_a_hand_for_beads")
	await test._key(KEY_1)
	if not game.wanderers_line("goods").contains("blue glass beads"):
		return test._fail("The pair pays in beads for clearing spoil.")
	line = game.wanderers_line("at 2700")
	if not line.contains("said ") or not line.contains("Mind "):
		return test._fail("The door gives way. " + line)
	game.wanderers_line("at 2720")
	await test._shot("05_the_mound_stands_open")

	# After one of them, down into a mound where nothing moves.
	game.wanderers_line("under")
	game.wanderers_line("still")
	var met := false
	for turn in range(2740, 2960, 10):
		line = game.wanderers_line("at %d" % turn)
		if line.contains("Search ") or line.contains("Walking "):
			met = true
			break
	if not met:
		return test._fail("Somebody is down there. " + line)
	await test._shot("06_a_light_below")

	# Up again, and beside one who goes in and out of an open mound.
	game.shovel_line("mouth")
	line = game.wanderers_line("to explore")
	await test._shot("07_one_who_explores")

	# Dusk: they sit down by their fires.
	line = game.wanderers_line("at 4300")
	line = game.wanderers_line("to dig")
	if not line.contains("Camp ") or not line.contains("Fire "):
		return test._fail("They sit by a fire at night. " + line)
	await test._shot("08_fires_on_the_moor")
	line = game.wanderers_line("at 1300")
	line = game.wanderers_line("to dig")
	if not line.contains("Old "):
		return test._fail("Yesterday's pits are still there. " + line)
	await test._shot("09_the_day_after")
	# After returning to camp, follow a real rival to the trailhead.
	var leader: String = game.crew_line("return")
	if leader.is_empty():
		return test._fail("A party is leaving by the camp road.")
	await test._shot("10_crew_in_camp")
	game.restock_line("post")
	if not game.do_in_reach("Take the trail"):
		return test._fail("Leave after the diggers.")
	var party: String = game.crew_line("greet")
	if not party.begins_with(leader + " at ") or game.screen_line() != "dialogue":
		return test._fail("Meet the same leader on the field. " + leader + " " + party)
	await test._shot("11_the_same_leader")
	var dig: int = game.reply_index("about this dig")
	if dig < 0:
		return test._fail("The crew has a destination. " + game.dialogue_line())
	game.choose_reply(dig)
	await test.get_tree().process_frame
	if game.reply_index("Buy out") < 0 or game.reply_index("Bargain for") < 0:
		return test._fail("A claim can be bought or shared. " + game.dialogue_line())
	await test._shot("12_the_dig")
	await test._key(KEY_ESCAPE)
	dig = game.reply_index("about this dig")
	if dig < 0:
		return test._fail("Esc returns to the crew with no deal signed. " + game.dialogue_line())
	game.choose_reply(dig)
	await test.get_tree().process_frame
	if not game.say_to_gang("Work the lid together"):
		return test._fail("Accept the fixed share.")
	var signed: String = game.crew_line("")
	if not signed.ends_with("joint true"):
		return test._fail("The agreement survives the conversation. " + signed)
	await test._keys(KEY_KP_5, 6)
	var moving: String = game.crew_line("")
	if moving == signed or not moving.ends_with("joint true"):
		return test._fail("The crew heads for its cairn. " + signed + " " + moving)
	await test._shot("13_on_the_way")
	await test._finish()


# Talks to whoever is beside the looter and asks about the work.
static func _ask(test: Node) -> bool:
	var game: Node = test.game
	if not game.do_in_reach("Talk to") or not game.dialogue_line().contains("Walker"):
		test._fail("They stop to talk. " + game.dialogue_line())
		return false
	var before: String = game.dialogue_line()
	await test._key(KEY_1)
	if game.dialogue_line() == before:
		test._fail("They answer. " + before)
		return false
	return true
