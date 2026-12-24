extends RefCounted

# The second lot of grave goods: what they look like in the pack, and what
# the bell, the box, the papers, the game and the lamp do.
const SHOWN := ["pair of earrings", "single earring", "hairpin", "circlet", "belt buckle", "cloak chain",
	"seal ring", "wide cuff", "anklet with bells", "string of amber beads", "string of blue glass beads",
	"bone pendant", "bone comb", "ivory comb", "bone dice", "small god", "perfume bottle", "clay toy horse"]

static func run(test: Node) -> void:
	var game: Node = test.game
	await test._key(KEY_ENTER)
	await test._key(KEY_ENTER)
	test._alone()
	game.dread_line(0)
	for name in ["torch", "rope", "crowbar", "bandage", "rations", "waterskin"]:
		game.qa_take_away(name)
	for name in SHOWN:
		if game.qa_craft(name, 3, 2) == "":
			return test._fail("no room for a " + name)
	await test._key(KEY_I)
	await test._shot("01_small_things")
	await test._menu_of("small god")
	await test._shot("02_a_small_god")
	await test._key(KEY_ESCAPE)
	for name in SHOWN:
		game.qa_take_away(name)
	for name in ["collar plate", "painted grave cloth", "bronze mirror", "candle holder", "incense burner",
			"set of scabbard fittings", "organ jar with a silver lid"]:
		if game.qa_craft(name, 2, 3) == "":
			return test._fail("no room for a " + name)
	await test._shot("03_large_things")
	for name in ["collar plate", "painted grave cloth", "candle holder", "incense burner",
			"set of scabbard fittings", "organ jar with a silver lid"]:
		game.qa_take_away(name)

	# The bell is rung from the pack.
	game.qa_craft("hand bell", 1, 1)
	await test._menu_of("hand bell")
	if not game.context_line().contains("Ring the bell"):
		return test._fail("a bell is rung: " + game.context_line())
	await test._choose("Ring the bell")
	if not game.log_markup().contains("ring it once"):
		return test._fail("the bell should ring")

	# A box is locked until somebody has picks for it.
	for name in ["lockpicks", "knife", "dagger", "sword"]:
		game.qa_take_away(name)
	game.qa_craft("carved ivory box", 0, 1)
	await test._menu_of("carved ivory box")
	if not game.context_line().contains("(x) Pick the lock of the ivory box"):
		return test._fail("bare hands do not open it: " + game.context_line())
	await test._shot("04_a_locked_box")
	await test._key(KEY_ESCAPE)
	game.hand_item("crowbar", 1)
	await test._menu_of("carved ivory box")
	await test._choose("Force the ivory box")
	if not game.log_markup().contains("like a tooth"):
		return test._fail("a crowbar opens it")
	await test._shot("05_a_box_forced")

	# Papers want a light.
	game.qa_craft("bundle of family papers", 0, 1)
	await test._menu_of("bundle of family papers")
	if not game.context_line().contains("Read the family papers"):
		return test._fail("papers are read: " + game.context_line())
	await test._key(KEY_ESCAPE)
	await test._key(KEY_ESCAPE)
	await test._finish()
