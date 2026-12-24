extends RefCounted

# The jobs of the village: what lies in the barrows for them, what is said
# in camp and in the village about them, and how the village takes a looter
# it shuns and one it likes.

static func run(test: Node) -> void:
	var game: Node = test.game
	await test._key(KEY_ENTER)
	await test._key(KEY_ENTER)
	await test._decline_guide()
	game.region_line("quiet")
	game.restock_line("post")

	# The camp knows where to look.
	game.jobs_line("Glove Asked")
	game.jobs_line("Ham Asked")
	game.jobs_line("Hallams Asked")
	if not game.stand_by_trader("diggers"):
		return test._fail("The diggers are at their table.")
	await _settle(test)
	if not game.do_in_reach("Talk to") or not await _say(test, "yellow hair"):
		return test._fail("They remember her. " + game.dialogue_line())
	await test._shot("01_the_diggers_remember_her")
	await test._key(KEY_ESCAPE)
	game.stand_by_trader("hiring")
	await _settle(test)
	if not game.do_in_reach("Talk to") or not await _say(test, "called Hallam"):
		return test._fail("He has them in the roll. " + game.dialogue_line())
	await test._shot("02_eleven_hallams")
	if not await _say(test, "something else") or not await _say(test, "left-handed"):
		return test._fail("And line nineteen. " + game.dialogue_line())
	if not await _say(test, "It's from his wife"):
		return test._fail("The ham is handed over. " + game.dialogue_line())
	await test._shot("03_a_ham_for_line_nineteen")
	await test._key(KEY_ESCAPE)
	var line: String = game.jobs_line("")
	print("camp: ", line)
	if not line.contains("Glove:Marked") or not line.contains("Ham:Well") or not line.contains("Hallams:Marked"):
		return test._fail("Two mounds are marked. " + line)

	# What lies there. The boy is fetched last.
	game.jobs_line("hill Water")
	game.jobs_line("hill Corm")
	var n := 4
	for job in ["Glove", "Water", "Hallams"]:
		if game.jobs_line("to " + job) == "refused":
			return test._fail(job + " lies in a mound.")
		game.dread_line(0)
		if not game.has_light():
			await test._key(KEY_L)
		await _settle(test)
		if not game.do_in_reach("Search"):
			return test._fail(job + " can be looked over. " + game.jobs_line(""))
		await test._shot("%02d_found_%s" % [n, job.to_lower()])
		n += 1
		if not game.jobs_line("").contains(job + ":Found"):
			return test._fail(job + " is found. " + game.jobs_line(""))
	game.jobs_line("to Corm")
	await _settle(test)
	if not game.do_in_reach("Talk to") or not await _say(test, "on the table"):
		return test._fail("He is still there. " + game.dialogue_line())
	await test._shot("07_the_boy_with_one_candle")
	if not await _say(test, "Get up."):
		return test._fail("He is sent home. " + game.dialogue_line())
	await test._key(KEY_U)
	await _settle(test)
	await test._shot("08_the_leads_page")
	await test._key(KEY_U)

	# Down the road.
	game.story_line("camp")
	await test._key(KEY_KP_5)
	if game.dialogue_line() != "":
		await test._key(KEY_ESCAPE)
	game.jobs_line("news Hand")
	await test._key(KEY_X)
	await test._key(KEY_1)
	game.wild_line("at 14,10")
	await test.get_tree().create_timer(0.15).timeout
	await test._key(KEY_ENTER)
	line = game.village_line("noon")
	if not line.begins_with("in true"):
		return test._fail("The looter comes down to the green. " + line)
	print("village: ", game.jobs_line(""))
	for ask in [["nan", "I found her."], ["farrier", "with the wet side"], ["sele", "became of the Hallams"]]:
		if not game.village_talk(ask[0]) or not await _say(test, ask[1]):
			return test._fail(ask[0] + " is told. " + game.dialogue_line())
		if ask[0] == "sele" and not await _say(test, "took the children"):
			return test._fail("The letter is read out. " + game.dialogue_line())
		await test._shot("%02d_told_%s" % [n + 2, ask[0]])
		n += 1
		await test._key(KEY_ESCAPE)
	line = game.jobs_line("")
	print("after: ", line)
	if not line.contains("Own") or not line.contains("Water:Well"):
		return test._fail("It is one of theirs who has done all that. " + line)

	# How it takes one it shuns, and one of its own.
	game.village_line("evening bar")
	game.do_in_reach("Talk to")
	await test._key(KEY_ESCAPE)
	for word in ["-8", "9"]:
		game.jobs_line("word " + word)
		line = game.village_line("evening bar")
		if line.contains("nan:") == (word == "-8"):
			return test._fail("Nan is kept in from some. " + line)
		if not game.do_in_reach("Talk to"):
			return test._fail("The alewife is at the bar. " + line)
		print("alewife at ", word, ": ", game.dialogue_line())
		await test._shot("%02d_the_alewife_at_%s" % [n + 2, "shunned" if word == "-8" else "home"])
		n += 1
		await test._key(KEY_1)
		await test._key(KEY_TAB)
		await test._shot("%02d_the_counter_at_%s" % [n + 2, "shunned" if word == "-8" else "home"])
		n += 1
		await test._key(KEY_ESCAPE)
	if not game.village_talk("sele") or not await _say(test, "sleep at the croft"):
		return test._fail("The croft is open. " + game.dialogue_line())
	await _settle(test)
	if test.game.dialogue_line() != "":
		await test._key(KEY_ESCAPE)
	await test._shot("16_a_night_at_the_croft")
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
