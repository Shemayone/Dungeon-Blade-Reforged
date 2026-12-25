extends RefCounted

# A day in the camp: the signs, a cart in the yard, the ring, a word with the
# cook, four hours on the palisade and stakes for it, the wall growing day by
# day, and over the edge of the camp onto the moor and back.
static func run(test: Node) -> void:
	var game: Node = test.game
	await test._key(KEY_ENTER)
	await test._key(KEY_ENTER)
	await test._decline_guide()

	# A cart stands in the yard, half unloaded, with people at it.
	var line: String = game.camp_life_line("at 700")
	if not line.contains("cart 119,79 load 1") or not line.contains("Carry("):
		return test._fail("A cart is being unloaded. " + line)
	if not line.contains("swordsman 113,87 Spar; axeman 114,87 Spar"):
		return test._fail("Two are at it in the ring. " + line)
	game.camp_life_line("by 98,71")
	await test._shot("01_the_square")
	game.camp_life_line("by 121,83")
	await test._shot("02_the_yard")
	game.camp_life_line("by 110,88")
	await test._shot("03_the_ring")

	# The cook has something to say, and it costs no time.
	game.camp_life_line("by 92,79")
	await _settle(test)
	var before: String = game.state_line()
	if not game.do_in_reach("Talk"):
		return test._fail("The cook answers.")
	if game.state_line() != before or not game.log_markup().contains("cook:"):
		return test._fail("A word with the cook. " + game.state_line())

	# Nothing stands on the first day, and there is no work yet.
	line = game.palisade_line("")
	if not line.begins_with("stakes 0 of "):
		return test._fail("The camp is open at first. " + line)
	game.camp_life_line("by 104,92")
	if game.do_in_reach("Work on the palisade"):
		return test._fail("There is no timber yet.")

	# On the third day there is.
	for day in 2:
		game.camp_life_line("at 100")
	game.camp_life_line("at 110")
	game.camp_life_line("by 104,92")
	await test._shot("04_the_works")
	var purse: int = test._silver("purse")
	var stood := _stakes(game)
	if not game.do_in_reach("Work on the palisade"):
		return test._fail("Aldith Crane takes hands on. " + game.state_line())
	await _settle(test)
	if test._silver("purse") != purse + 10 or _stakes(game) < stood + 6:
		return test._fail("A silver piece for four hours. " + game.palisade_line(""))
	await test._shot("05_four_hours_later")
	game.palisade_line("stakes 2")
	purse = test._silver("purse")
	if not game.do_in_reach("Hand over stakes") or test._silver("purse") != purse + 4:
		return test._fail("Two tenths a stake. " + game.palisade_line(""))

	# A part more every day, till it is round.
	stood = _stakes(game)
	game.palisade_line("day")
	if _stakes(game) <= stood:
		return test._fail("A part goes up every day. " + game.palisade_line(""))
	game.palisade_line("100")
	game.camp_life_line("by 110,91")
	await test._shot("06_half_way")
	game.palisade_line("1000")
	line = game.palisade_line("")
	if line.get_slice(" ", 1) != line.get_slice(" ", 3):
		return test._fail("The ring closes. " + line)
	game.camp_life_line("by 110,91")
	await test._shot("07_all_round")
	await test._key(KEY_M)
	await test._shot("08_the_map")
	await test._key(KEY_ESCAPE)

	# Over the edge of the camp's ground and onto the moor.
	game.camp_life_line("by 98,137")
	for n in 12:
		if not game.silver_line().contains("camp true"):
			break
		await test._key(KEY_DOWN)
	await _settle(test)
	if game.silver_line().contains("camp true"):
		return test._fail("The moor goes on past the last tents. " + game.state_line())
	await test._shot("09_past_the_tents")
	for n in 6:
		if game.silver_line().contains("camp true"):
			break
		await test._key(KEY_UP)
	await _settle(test)
	if not game.silver_line().contains("camp true"):
		return test._fail("And back in from there. " + game.state_line())
	await test._shot("10_back_in")

	# After dark the fires are what one sees by.
	game.camp_life_line("at 4400")
	game.camp_life_line("by 98,71")
	await test._shot("11_after_dark")
	await test._finish()

static func _stakes(game: Node) -> int:
	return int(game.palisade_line("").get_slice(" ", 1))

static func _settle(test: Node) -> void:
	for n in 4:
		await test.get_tree().process_frame
