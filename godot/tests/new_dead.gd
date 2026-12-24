extends RefCounted

# The six dead of barrow_dead.rs, each on ground of its own: what they look
# like, and the one thing each does that no other of the dead does.
static func run(test: Node) -> void:
	var game: Node = test.game

	# Three of them lie as heaps, and are not marked until found out.
	if not game.qa_combat_start("heaps", 7):
		return test._fail("no ground for the heaps")
	if game.in_view("") != 3 or game.barrow_dead_line("marked") != "0":
		return test._fail("a heap should not be marked: " + game.barrow_dead_line(""))
	await test._shot("01_heaps")

	# A hound howls, and leaves the looter for a piece of meat.
	game.qa_combat_start("hound", 7)
	await test._shot("02_hound")
	if not game.hand_item("raw meat", 1):
		return test._fail("no meat")
	await test._key(KEY_I)
	await test._menu_of("raw meat")
	await test._choose("Drop it")
	await test._key(KEY_I)
	await test._keys(KEY_RIGHT, 2)
	if not await _until(test, "fed", 8):
		return test._fail("the hound should take the meat: " + game.barrow_dead_line(""))
	await test._shot("03_hound_fed")

	# A bowman draws, and whoever leaves the line is not hit.
	game.qa_combat_start("bowman", 7)
	if not await _shows(test, 8):
		return test._fail("the bowman should draw: " + game.melee_line())
	await test._shot("04_bowman_draws")
	var before: String = _wounds(game)
	await test._key(KEY_UP)
	await test._snap("05_arrow")
	if _wounds(game) != before:
		return test._fail("the arrow should go by")
	await test._shot("06_arrow_gone_by")

	# The stones come off a cairn walker.
	game.qa_combat_start("cairn", 7)
	await test._shot("07_cairn_walker")
	if not game.barrow_dead_line("").contains("stones 3"):
		return test._fail("all its stones: " + game.barrow_dead_line(""))
	for i in 12:
		if not game.barrow_dead_line("").contains("stones 3") or not game.is_standing():
			break
		await test._key(KEY_F)
	await test._shot("08_stones_off")
	if game.barrow_dead_line("").contains("stones 3"):
		return test._fail("a wound should cost it a stone: " + game.barrow_dead_line(""))

	# The keener cries.
	game.qa_combat_start("keener", 7)
	await test._shot("09_keener")
	if not await _shows(test, 8):
		return test._fail("she should draw breath: " + game.barrow_dead_line("") + game.log_markup())
	await test._shot("10_keener_draws_breath")
	await test._key(KEY_PERIOD)
	await test._shot("11_keener_cries")
	if not game.log_markup().contains("cries out"):
		return test._fail("no cry: " + game.log_markup())

	# The pyre-dead lights the room it stands in, until it is wet.
	game.qa_combat_start("pyre", 7)
	if not game.barrow_dead_line("").contains("alight"):
		return test._fail("it should burn: " + game.barrow_dead_line(""))
	await test._shot("12_pyre_dead")
	game.barrow_dead_line("soak")
	await test._key(KEY_PERIOD)
	if game.barrow_dead_line("").contains("alight"):
		return test._fail("water should put it out: " + game.barrow_dead_line(""))
	await test._shot("13_pyre_dead_out")

	# The oathman's shield takes blows until one splits it.
	game.qa_combat_start("oathman", 7)
	await test._shot("14_oathman")
	for i in 14:
		if not game.barrow_dead_line("").contains("shield") or not game.is_standing():
			break
		await test._key(KEY_H)
	await test._shot("15_shield_split")
	if game.barrow_dead_line("").contains("shield"):
		return test._fail("a heavy blow should split it: " + game.barrow_dead_line(""))

	# The encyclopedia has a page for each, with its picture.
	await test._key(KEY_F2)
	for name in ["Barrow hound", "Keener"]:
		game.codex_line("search " + name)
		await test._shot("16_page_" + name.to_lower().replace(" ", "_"))
	await test._key(KEY_ESCAPE)
	await test._key(KEY_ESCAPE)

static func _wounds(game: Node) -> String:
	return game.qa_combat_state().get_slice("wounds", 1).get_slice("alive", 0)

static func _until(test: Node, what: String, turns: int) -> bool:
	for i in turns:
		if test.game.barrow_dead_line("").contains(what):
			return true
		await test._key(KEY_PERIOD)
	return test.game.barrow_dead_line("").contains(what)

# Whether somebody has a move on its way, read by the looter or not.
static func _shows(test: Node, turns: int) -> bool:
	for i in turns:
		if _coming(test.game):
			return true
		await test._key(KEY_PERIOD)
	return _coming(test.game)

static func _coming(game: Node) -> bool:
	return game.melee_line().contains("shows") or game.melee_line().contains("readies")
