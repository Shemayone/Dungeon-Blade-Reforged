extends RefCounted

# What answers when it is pressed: footpads and one of the dead who are
# fought on the ground where they were met, and a cairn with its count full.
static func run(test: Node) -> void:
	var game: Node = test.game
	await test._key(KEY_ENTER)
	await test._key(KEY_ENTER)
	await test._decline_guide()
	game.region_line("quiet")
	game.restock_line("post")
	await test._key(KEY_X)
	await test._key(KEY_1)
	await test._key(KEY_UP)
	await test._key(KEY_ENTER)
	await test.get_tree().create_timer(0.15).timeout
	await test._stand_still()

	for met in [["footpads", 1, KEY_4, "rival looter"], ["dead", 7, KEY_3, "walker"]]:
		game.region_line("meet %d" % met[1])
		await test.get_tree().create_timer(0.5).timeout
		await test._shot("01_%s_met" % met[0])
		await test._key(met[2])
		await test.get_tree().create_timer(0.6).timeout
		if game.region_line("").contains("map open") or game.country_line().contains("abroad true"):
			return test._fail("whoever stands and fights is on the ground: " + game.country_line())
		var line: String = game.roused_line(-1)
		print(met[0], ": ", line)
		if line.ends_with("up ") or not line.contains(met[3]):
			return test._fail("nobody came to the fight: " + line)
		await test._shot("02_%s_fight" % met[0])
		if met[0] == "footpads":
			test._alone()
			await test._up_to_the_map()
	await test._finish()


# The same for a cairn, in the crypts of a field.
static func cairn(test: Node) -> void:
	var game: Node = test.game
	await test._key(KEY_ENTER)
	await test._key(KEY_ENTER)
	test._alone()
	var wall: Vector2i = game.stand_by_discovery("stone")
	if wall.x < 0:
		return test._fail("no cairn to stand in")
	if not game.has_light():
		await test._key(KEY_L)
	await test._shot("11_quiet")
	game.roused_line(80)
	await test._keys(KEY_KP_5, 10)
	await test._shot("12_omens")
	game.roused_line(100)
	await test._keys(KEY_KP_5, 10)
	var line: String = game.roused_line(-1)
	print("roused: ", line)
	if line.ends_with("up "):
		return test._fail("a full count brings somebody: " + line)
	await test._shot("13_roused")
	await test._finish()
