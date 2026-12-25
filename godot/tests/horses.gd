extends RefCounted

# Horses and mules: bought from the smith at the village, loaded, ridden over
# the ground and over the map, left at a mound, shied from the dead, and
# standing in the camp's lines.

static func run(test: Node) -> void:
	var game: Node = test.game
	await test._key(KEY_ENTER)
	await test._key(KEY_ENTER)
	await test._decline_guide()
	game.region_line("quiet")
	game.restock_line("post")
	await test._key(KEY_X)
	await test._key(KEY_1)
	await _wait(test, 0.15)
	await test._stand_still()

	# The smith sells them.
	game.wild_line("at 14,10")
	await test._key(KEY_ENTER)
	await _wait(test, 0.4)
	game.village_line("noon")
	game.village_line("farrier")
	game.horse_line("silver")
	await _wait(test, 0.3)
	if not game.do_in_reach("Talk"):
		return test._fail("The smith is at his anvil.")
	await _wait(test, 0.3)
	await test._shot("01_at_the_anvil")
	await test._key(KEY_1)
	await _wait(test, 0.3)
	await test._key(KEY_TAB)
	await _wait(test, 0.3)
	await test._keys(KEY_DOWN, 8)
	await test._shot("02_what_he_sells")
	await test._key(KEY_ENTER)
	await _wait(test, 0.3)
	if not game.horse_line("").contains("Horse at"):
		return test._fail("The horse is the looter's. " + game.horse_line(""))
	game.horse_line("mule")
	await test._key(KEY_ESCAPE)
	await _wait(test, 0.2)
	await test._key(KEY_DOWN)
	await _wait(test, 0.5)
	await test._shot("02b_before_the_forge")
	await test._up_to_the_map()

	# Over the moor, loaded, on foot and then up.
	game.wild_line("at 10,4")
	await _wait(test, 0.2)
	await test._shot("03_the_map_on_foot")
	await test._key(KEY_N)
	await _wait(test, 0.2)
	await test._shot("04_the_map_by_horse")
	if not game.horse_line("").begins_with("riding Some"):
		return test._fail("The key works on the map. " + game.horse_line(""))
	await test._key(KEY_N)
	await test._key(KEY_ENTER)
	await _wait(test, 0.4)
	test._alone()
	game.horse_line("load")
	for step in [KEY_DOWN, KEY_RIGHT, KEY_RIGHT, KEY_DOWN]:
		await test._key(step)
	await _wait(test, 0.6)
	await test._shot("05_leading_two")
	if game.horse_beside(0) == Vector2.ZERO:
		return test._fail("It walks behind. " + game.horse_line(""))
	var by: Vector2 = game.horse_beside(0)
	while maxf(absf(by.x), absf(by.y)) > 1:
		await test._key(KEY_N)
		by = game.horse_beside(0)
	await _wait(test, 0.4)
	await test._click(640 + by.x * 64, 360 + by.y * 64, MOUSE_BUTTON_RIGHT)
	if not game.context_line().contains("Look into the bags"):
		return test._fail("There is a menu over it. " + game.context_line())
	await test._shot("06_what_can_be_done")
	await test._choose("Look into the bags")
	await _wait(test, 0.3)
	await test._shot("07_the_bags")
	await test._key(KEY_I)
	await test._key(KEY_N)
	await _wait(test, 0.4)
	await test._shot("08_in_the_saddle")
	if not game.horse_line("").begins_with("riding Some"):
		return test._fail("The looter is up. " + game.horse_line(""))
	for step in [KEY_LEFT, KEY_LEFT, KEY_LEFT, KEY_LEFT]:
		await test._key(step)
	await _wait(test, 0.08)
	await test._shot("09_at_a_walk")
	await test._key(KEY_J)
	for step in [KEY_RIGHT, KEY_RIGHT, KEY_RIGHT]:
		await test._key(step)
	await _wait(test, 0.06)
	await test._shot("10_at_a_gallop")
	await test._key(KEY_J)

	# One of the dead, by daylight.
	game.horse_line("dead")
	for n in 12:
		if not game.horse_line("").begins_with("riding Some"):
			break
		await test._key(KEY_KP_5)
	await _wait(test, 0.4)
	await test._shot("11_the_dead_and_the_horse")
	test._alone()

	# Night, by the fire.
	game.horse_line("down")
	game.bushcraft_line("night")
	game.bushcraft_line("fire")
	await test._key(KEY_KP_5)
	await _wait(test, 0.4)
	await test._shot("12_by_the_fire")
	game.bushcraft_line("morning")
	test._alone()
	await test._up_to_the_map()

	# Home, and into the lines.
	game.wild_line("at 13,5")
	await test._key(KEY_ENTER)
	await _wait(test, 0.5)
	await test._shot("13_in_the_lines")
	print(game.horse_line(""))
	await test._finish()


static func _wait(test: Node, time: float) -> void:
	await test.get_tree().create_timer(time).timeout
