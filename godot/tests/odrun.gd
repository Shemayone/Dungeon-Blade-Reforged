extends RefCounted

# The dead master of melee: Varashi names her, the diggers sell her hill,
# she is on guard in it, and the hedge witch brings her back from her bones
# and her sword. Then she teaches further than anybody else in camp.

static func run(test: Node) -> void:
	var game: Node = test.game
	await test._key(KEY_ENTER)
	await test._key(KEY_ENTER)
	await test._decline_guide()
	game.region_line("quiet")
	game.restock_line("post")
	game.odrun_line("ready")

	# Who taught the one who taught Varashi, and where she went in.
	if game.odrun_line("varashi") == "refused" or not game.do_in_reach("Talk to"):
		return test._fail("Varashi is by the hiring post.")
	await _settle(test)
	if not await _say(test, "Who taught Vergevil?"):
		return test._fail("She names her teacher's teacher. " + game.dialogue_line())
	await test._shot("01_seven_fingers")
	await test._key(KEY_ESCAPE)
	game.stand_by_trader("diggers")
	await _settle(test)
	if not game.do_in_reach("Talk to") or not await _say(test, "seven fingers"):
		return test._fail("The diggers know the hill. " + game.dialogue_line())
	await test._shot("02_they_minded_her_stool")
	await test._key(KEY_ESCAPE)
	if not game.odrun_line("").begins_with("Marked"):
		return test._fail("The hill is marked. " + game.odrun_line(""))
	await test._key(KEY_U)
	await _settle(test)
	await test._shot("03_the_leads_page")
	await test._key(KEY_U)

	# On guard.
	if game.odrun_line("to") == "refused":
		return test._fail("She stands in a chamber. " + game.odrun_line(""))
	game.dread_line(0)
	if not game.has_light():
		await test._key(KEY_L)
	await _settle(test)
	await test._shot("04_on_guard")
	for n in 3:
		if game.odrun_line("").ends_with("true"):
			break
		await test._key(KEY_KP_5)
	await test.get_tree().create_timer(0.3).timeout
	if not game.odrun_line("").ends_with("true"):
		return test._fail("She has seen the looter. " + game.odrun_line(""))
	await test._shot("05_she_comes")
	game.odrun_line("fell")
	await test.get_tree().create_timer(0.8).timeout
	await test._shot("06_down")
	game.odrun_line("take")
	await _settle(test)
	var line: String = game.odrun_line("")
	print("under the hill: ", line)
	if not line.contains("bones true sword true"):
		return test._fail("Her bones and her sword are in the pack. " + line)
	await test._key(KEY_I)
	await test._menu_of("sword")
	await test._shot("07_her_sword")
	await test._key(KEY_ESCAPE)
	await test._key(KEY_I)

	# Silver, and a breath.
	game.story_line("camp")
	await test._key(KEY_KP_5)
	if game.dialogue_line() != "":
		await test._key(KEY_ESCAPE)
	var before: int = int(game.odrun_line("").get_slice(" ", 2))
	game.stand_by_trader("witch")
	await _settle(test)
	if not game.do_in_reach("Talk to") or not await _say(test, "Bring her back"):
		return test._fail("The witch can do it. " + game.dialogue_line())
	await test._shot("08_a_reed_and_a_breath")
	await test._key(KEY_ESCAPE)
	line = game.odrun_line("")
	print("raised: ", line)
	if not line.begins_with("Rite") or int(line.get_slice(" ", 2)) != before - 1:
		return test._fail("It costs a point of stamina. " + line)
	game.odrun_line("morning")
	await test._key(KEY_KP_5)
	if game.dialogue_line() != "":
		await test._key(KEY_ESCAPE)

	# In camp.
	if game.odrun_line("by") == "refused":
		return test._fail("She is up in the morning. " + game.odrun_line(""))
	await _settle(test)
	await test._shot("09_by_the_hiring_post")
	if not game.do_in_reach("Talk to") or not game.dialogue_line().contains("Odrun Half-Hand"):
		return test._fail("She can be spoken with. " + game.dialogue_line())
	await _settle(test)
	await test._shot("10_the_breath")
	if not await _say(test, "tried to kill me") or not await _say(test, "I stepped in"):
		return test._fail("She wants it from the start. " + game.dialogue_line())
	await test._shot("11_who_told_you_in")
	await test._key(KEY_ESCAPE)
	game.do_in_reach("Talk to")
	await _settle(test)
	if not await _say(test, "teach me, for silver"):
		return test._fail("She teaches. " + game.dialogue_line())
	await test._shot("12_what_she_teaches")
	if not await _say(test, "Melee from 3 to 4"):
		return test._fail("Further than Varashi. " + game.dialogue_line())
	await test._shot("13_melee_four")
	await test._key(KEY_ESCAPE)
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
