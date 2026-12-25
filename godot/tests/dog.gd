extends RefCounted

# The marsh and the dog: the log way over the mire, a trap woven at a willow,
# set in the shallows and emptied, and Bryde's dog, who points at game,
# growls at what is no game, is scratched, and lies by the fire at night. Last
# an hour in Osk's hut of hot stones.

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

	# Over the mire dry-shod.
	game.wild_line("at " + test.GROUNDS["marsh"])
	await test._key(KEY_ENTER)
	await _wait(test, 0.4)
	test._alone()
	game.bushcraft_line("logs")
	await _wait(test, 0.4)
	await test._shot("01_logs_over_the_marsh")
	await test._key(KEY_M)
	await _wait(test, 0.3)
	await test._shot("02_the_marsh_on_the_map")
	await test._key(KEY_M)

	# A trap for fish.
	game.bushcraft_line("willow")
	await _wait(test, 0.2)
	if not game.do_in_reach("Weave a withy trap"):
		return test._fail("A willow gives rods. " + game.bushcraft_line(""))
	await test._work_done("the weaving")
	game.bushcraft_line("shallows")
	await _wait(test, 0.2)
	if not game.do_in_reach("Set a withy trap"):
		return test._fail("The trap goes into the shallows. " + game.bushcraft_line(""))
	await test._work_done("the trap")
	await _wait(test, 0.4)
	await test._shot("03_a_trap_set")
	var nights := 0
	while nights < 12 and not game.do_in_reach("Empty"):
		game.bushcraft_line("morning")
		test._alone()
		nights += 1
	await _wait(test, 0.1)
	await test._shot("04_something_in_it")
	await test._work_done("the emptying")
	print("after ", nights, " nights: ", game.bushcraft_line(""))
	if game.bushcraft_line("").contains(" fish 0 "):
		return test._fail("There was a fish in it. " + game.bushcraft_line(""))
	await test._up_to_the_map()

	# Where the dog is.
	game.home_line("shieling")
	await _wait(test, 0.2)
	await test._key(KEY_ENTER)
	await _wait(test, 0.4)
	test._alone()
	game.home_line("morning")
	game.home_line("goods")
	game.home_line("door")
	await _wait(test, 0.3)
	if not game.do_in_reach("Talk"):
		return test._fail("Bryde is at home.")
	await _wait(test, 0.3)
	await test._shot("05_a_dog_in_the_offing")
	await test._say("What about that dog?")
	await _wait(test, 0.2)
	await test._shot("06_burr")
	await test._key(KEY_ESCAPE)
	if not game.dog_line("").begins_with("dog at"):
		return test._fail("He comes along. " + game.dog_line(""))
	for step in [KEY_DOWN, KEY_DOWN, KEY_RIGHT, KEY_RIGHT, KEY_DOWN]:
		await test._key(step)
	await _wait(test, 0.05)
	await test._shot("07_at_heel")
	print(game.dog_line(""))

	# What his nose tells.
	game.dog_line("game")
	await test._key(KEY_KP_5)
	await _wait(test, 0.3)
	await test._shot("08_he_points")
	print(game.dog_line(""))
	if not game.dog_line("").contains("pose Points"):
		return test._fail("He has it in his nose. " + game.dog_line(""))
	test._alone()

	# A fuss, one step nearer.
	await test._key(KEY_LEFT)
	await _wait(test, 0.4)
	var by: Vector2 = game.dog_beside()
	await test._click(640 + by.x * 64, 360 + by.y * 64, MOUSE_BUTTON_RIGHT)
	if not game.context_line().contains("Scratch Burr"):
		return test._fail("He can be scratched. " + game.context_line())
	await test._shot("09_behind_the_ears")
	await test._choose("Scratch Burr")

	# A night out with him.
	game.bushcraft_line("night")
	game.bushcraft_line("fire")
	await test._key(KEY_KP_5)
	await _wait(test, 0.4)
	await test._shot("10_by_the_fire")
	game.dog_line("hungry")
	print(game.dog_line(""))

	# An hour over the stones at Osk's.
	game.bushcraft_line("morning")
	test._alone()
	await test._up_to_the_map()
	game.home_line("trapper")
	await _wait(test, 0.2)
	await test._key(KEY_ENTER)
	await _wait(test, 0.4)
	test._alone()
	game.home_line("morning")
	game.home_line("door")
	game.bushcraft_line("cold")
	game.bushcraft_line("wood 3")
	await _wait(test, 0.3)
	await test._shot("11_osks_yard")
	if not game.do_in_reach("Talk"):
		return test._fail("Osk is at home.")
	await _wait(test, 0.3)
	await test._shot("12_a_hut_to_ask_about")
	await test._say("Is that hut warm?")
	await _wait(test, 0.4)
	await test._shot("13_steamed")
	if not game.bushcraft_line("").begins_with("cold 0 "):
		return test._fail("The stones drive the cold out. " + game.bushcraft_line(""))
	await test._finish()


static func _wait(test: Node, time: float) -> void:
	await test.get_tree().create_timer(time).timeout
