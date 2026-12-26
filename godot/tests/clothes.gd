extends RefCounted

# A looter is given a body, a head and hair of their own, sets out in the
# colors that were picked, and changes clothes layer by layer. The pictures
# are of the page of looks, of the figure on the ground and in the pack.
static func run(test: Node) -> void:
	var game: Node = test.game
	await test._key(KEY_ENTER)
	var line: String = game.looks_line("open")
	if not line.begins_with("Body Man, Build Lean, Face Gaunt"):
		return test._fail("The thief as he comes. " + line)
	await test._shot("01_the_page_of_looks")
	for change in ["Body 1", "Build 2", "Face 3", "Skin 3", "Hair 3", "Hair color 2", "Cloak or hood 3"]:
		line = game.looks_line(change)
	if not line.begins_with("Body Woman, Build Heavy"):
		return test._fail("Changed part by part. " + line)
	var picked := line
	# Another trade leaves the figure as it is, and brings its own colors.
	await test._keys(KEY_DOWN, 3)
	line = game.looks_line("")
	if line.get_slice(", Clothes", 0) != picked.get_slice(", Clothes", 0):
		return test._fail("Another trade changed the figure. " + line)
	game.looks_line("Cloak or hood 1")
	await test._shot("02_a_knight_of_ones_own")
	await test._key(KEY_ENTER)
	await test._decline_guide()

	line = game.clothes_line("")
	if not line.begins_with("WomanHeavy wears") or not line.contains("surcoat"):
		return test._fail("She sets out as she was made. " + line)
	if not game.dress_line().begins_with("~woman_heavy."):
		return test._fail("The figure is laid together. " + game.dress_line())
	await test._shot("03_in_the_camp")

	var sets := {
		"04_bare": "bare",
		"05_wool": "bare, blue wool tunic, brown wool trousers, leather boots, felt hat",
		"06_leather": "studded coat, leather bracers, red wool cloak",
		"07_mail": "padded jack, mail hauberk, chainmail legs, mail mittens, nasal helm",
		"08_plate": "breastplate, leg plates, gauntlets, great helm, green surcoat",
		"09_bronze": "cuirass, greaves, armguards, crested helm, dark cloak",
		"10_hides": "bare, hide vest, hide kilt, fur boots, wolf hood, fur cloak",
		"11_a_robe": "bare, violet robe, sandals, wool hood",
	}
	var figures := {}
	for name in sets:
		line = game.clothes_line(sets[name])
		figures[game.dress_line()] = true
		await test._key(KEY_I)
		await test._shot(name)
		await test._key(KEY_I)
	if figures.size() != sets.size():
		return test._fail("Every layer shows. " + str(figures.keys()))
	for n in 4:
		game.clothes_line("look %d, wool tunic, leather cap" % n)
		await test._snap("12_somebody_%d" % n)
	await test._finish()
