extends RefCounted

# The twelve artifacts of the kept houses: how they look in the pack, on
# the looter and in the hand, and what the ones that are used say.
const SMALL := ["tithe scales", "otter clasp", "hearth ring", "reed whistle", "smith-king's nail",
	"reckoner's tally", "quiet hand", "gravewife's thimble"]
const LARGE := ["lampbearer's helm", "mourner's hood", "crown of the low door", "old standfast"]

static func run(test: Node) -> void:
	var game: Node = test.game
	await test._key(KEY_ENTER)
	await test._key(KEY_ENTER)
	test._alone()
	game.dread_line(0)
	for name in ["torch", "rope", "crowbar", "bandage", "rations", "waterskin", "leather cap", "chainmail coif"]:
		game.qa_take_away(name)
	for name in SMALL + LARGE:
		if not game.hand_item(name, 1):
			return test._fail("no room for the " + name)
	await test._key(KEY_I)
	await test._shot("01_the_twelve")

	# What is used has a line of its own, and works once a day.
	await test._menu_of("reed whistle")
	if not game.context_line().contains("Blow the reed whistle"):
		return test._fail("a whistle is blown: " + game.context_line())
	await test._choose("Blow the reed whistle")
	if not game.log_markup().contains("hear nothing at all"):
		return test._fail("the whistle says nothing")
	await test._menu_of("reed whistle")
	if not game.context_line().contains("(x) Blow the reed whistle"):
		return test._fail("once a day: " + game.context_line())
	await test._shot("02_a_whistle_blown")
	await test._key(KEY_ESCAPE)
	await test._menu_of("gravewife's thimble")
	if not game.context_line().contains("(x) Sew a wound shut"):
		return test._fail("there is no wound yet: " + game.context_line())
	await test._key(KEY_ESCAPE)
	await test._menu_of("reckoner's tally")
	await test._choose("Keep the tally in hand")
	if not game.log_markup().contains("nobody has counted yet"):
		return test._fail("the tally is taken in hand")

	# The helm lights the way by itself, and can be covered.
	for name in ["torch", "oil lamp"]:
		game.qa_take_away(name)
	var worn := [["lampbearer's helm", "helm_lamp", "LampbearersHelm"],
		["mourner's hood", "helm_hood", "MournersHood"],
		["crown of the low door", "helm_crown", "CrownOfTheLowDoor"]]
	for n in worn.size():
		await test._menu_of(worn[n][0])
		await test._choose("Put it on")
		if not game.dress_line().contains(worn[n][2]):
			return test._fail("%s is not to be seen: %s" % [worn[n][0], game.dress_line()])
		await test._key(KEY_ESCAPE)
		if n == 0 and not game.has_light():
			return test._fail("the helm gives light")
		await test._shot("%02d_%s" % [3 + n, worn[n][1]])
		await test._key(KEY_I)
	await test._menu_of("old standfast")
	await test._shot("06_old_standfast")
	await test._key(KEY_ESCAPE)
	await test._key(KEY_ESCAPE)
	await test._finish()
