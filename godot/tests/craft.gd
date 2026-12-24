extends RefCounted

# What is to be seen on jewelry and grave art: the card in the pack, the
# words of a close look, and the card at a trader's counter.
static func run(test: Node) -> void:
	var game: Node = test.game
	await test._key(KEY_ENTER)
	await test._key(KEY_ENTER)
	# A pauper's copper ring has nothing on it, a king's cup a great deal.
	var ring: String = game.qa_craft("ring", 0, 0)
	if ring != "copper ring: ":
		return test._fail("a bare ring has nothing to say: " + ring)
	var plain: String = game.qa_craft("brooch", 2, 1)
	var cup: String = game.qa_craft("chalice", 3, 4)
	var figure: String = game.qa_craft("grave figurine", 2, 3)
	print(plain, "\n", cup, "\n", figure)
	if not cup.begins_with("peerless gold chalice: ") or cup.length() < 400 or plain.length() > 250:
		return test._fail("the best work has the most to look at: " + cup)
	game.camp_checkpoint(41, 41, 0, 0, false)
	await test._key(KEY_I)
	for pair in [["ring", "01_bare"], ["brooch", "02_simple"], ["chalice", "03_peerless"], ["grave figurine", "04_masterly"]]:
		for n in 60:
			if game.qa_pack(false).ends_with("/ " + pair[0]):
				break
			await test._key(KEY_TAB)
		if not game.qa_pack(false).ends_with("/ " + pair[0]):
			return test._fail("not in the pack: " + pair[0])
		await test._shot(pair[1])
	await test._menu_of("chalice")
	await test._choose("Look at it closely")
	await test._key(KEY_ESCAPE)
	await test._shot("05_a_close_look")
	# The same card over the counter.
	await test._key(KEY_UP)
	await test._key(KEY_1)
	if not game.trade_line("").contains("open collector"):
		return test._fail("walk up to the collector")
	var at: Vector2 = game.trade_point("grave figurine")
	if at.x < 0:
		return test._fail("the figure is not on show")
	var hover := InputEventMouseMotion.new()
	hover.position = test._viewport_point(at)
	hover.global_position = hover.position
	Input.parse_input_event(hover)
	await test._shot("06_over_the_counter")
	await test._key(KEY_ESCAPE)
	await test._finish()
