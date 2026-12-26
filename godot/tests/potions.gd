extends RefCounted

# Draughts nobody has named: what they look like in the pack, how one is
# tasted, drunk, poured and thrown, and the small helps that go with them.
const MIXED := ["Mending", "Vigour", "OwlSight", "BottledFire", "Vitriol", "HallowedWater", "Venom", "Dregs"]
const GOODS := ["smelling salts", "splint", "whetstone", "caltrops", "watch candle", "clatter pot",
	"pot of grease", "chalk dust", "empty vial"]

static func run(test: Node) -> void:
	var game: Node = test.game
	await test._key(KEY_ENTER)
	await test._key(KEY_ENTER)
	test._alone()
	game.dread_line(0)
	for name in ["rope", "crowbar", "bandage", "rations", "waterskin", "pickaxe", "shovel"]:
		game.qa_take_away(name)

	# Every one is only a colour in a glass.
	for name in MIXED:
		if not game.qa_potions("vial " + name):
			return test._fail("no room for a vial of " + name)
	for name in ["Quickness", "Mending"]:
		game.qa_potions("flask " + name)
	await test._key(KEY_I)
	await test._shot("01_unknown")
	if not game.potion_line().begins_with("known=0 vials=8 flasks=2"):
		return test._fail("nobody knows what they are: " + game.potion_line())
	var flask: String = game.potion_name("Mending")
	var strange: String = "vial of " + flask.trim_prefix("flask of ").get_slice(" (", 0)
	await test._menu_of(strange)
	for line in ["Drink the ", "Smell and taste the ", "Throw the "]:
		if not game.context_line().contains(line):
			return test._fail("%s is on its menu: %s" % [line, game.context_line()])
	await test._shot("02_menu")

	# Drunk, it is known, and so is the flask of the same.
	await test._choose("Drink the ")
	if not game.log_markup().contains("Now you know it"):
		return test._fail("a drink tells what it was")
	if game.potion_name("Mending") != "flask of mending (3 draughts)":
		return test._fail("the flask is known too: " + game.potion_name("Mending"))
	for name in ["Vigour", "OwlSight", "Venom", "BottledFire"]:
		game.qa_potions("know " + name)
	await test._menu_of("flask of mending (3 draughts)")
	await test._shot("03_known")
	await test._choose("Pour a draught into an empty vial")
	if not game.potion_line().contains("vials=8"):
		return test._fail("a draught goes into the empty vial: " + game.potion_line())
	await test._key(KEY_I)

	# Thrown, with the eight tiles around it shown first.
	var way := 0
	for side in [3, -3, 2, -2]:
		if game.qa_potions("foe bone_walker %d 0" % side):
			way = side
			break
	if way == 0:
		return test._fail("there is floor to stand it on")
	game.start_potion_aim("HallowedWater")
	for step in absi(way):
		await test._key(KEY_RIGHT if way > 0 else KEY_LEFT)
	await test._shot("04_aim")
	await test._key(KEY_ENTER)
	await test._shot("05_thrown")
	if not game.log_markup().contains("breaks"):
		return test._fail("the glass breaks")
	test._alone()

	# What lasts has its icon.
	for name in ["Vigour", "OxStrength", "Quickness", "StoneSkin", "OwlSight", "StillHeart", "Courage",
			"BatEars", "Thistledown", "FireWard", "ClearBreath"]:
		game.qa_potions("drink " + name)
	game.qa_potions("grease")
	await test._key(KEY_A)
	await test._shot("06_at_work")
	await test._key(KEY_A)
	game.qa_potions("clean")

	# The small helps, in the pack and on the floor.
	for name in MIXED:
		game.qa_potions("drop " + name)
	game.qa_potions("drop Mending")
	game.qa_potions("drop Quickness")
	for name in GOODS:
		if not game.hand_item(name, 1):
			return test._fail("no room for " + name)
	await test._key(KEY_I)
	await test._shot("07_small_helps")
	await test._key(KEY_I)
	game.use_potion("Caltrops", "use", 0, 0)
	await test._key(KEY_KP_6 if way > 0 else KEY_KP_4)
	game.use_potion("WatchCandle", "use", 0, 0)
	await test._key(KEY_KP_6 if way > 0 else KEY_KP_4)
	await test._shot("08_on_the_floor")
	game.use_potion("ClatterPot", "throw", 2 if way > 0 else -2, 0)
	if not game.log_markup().contains("pot bursts"):
		return test._fail("a clatter pot is thrown")

	# Something behind the wall, heard.
	game.qa_potions("drink BatEars")
	game.qa_potions("heard")
	await test._shot("09_heard")

	# What the encyclopedia says about them.
	await test._key(KEY_F2)
	for page in ["potions", "vial"]:
		if game.codex_line("article " + page) != "open " + page:
			return test._fail("an article about " + page)
		await test._shot("10_codex_" + page)
