extends RefCounted

# Use the live list, prepared materials and normal key/click handling.
# Only the room setup and selection by label come from the practice hooks.
static func run(test: Node) -> void:
	var game: Node = test.game
	if not game.qa_magic_start("rituals", 7):
		return test._fail("Could not prepare the ritual chamber")
	var before: String = game.qa_ritual_state()
	await test._key(KEY_Z)
	var rows: String = game.qa_rows()
	for name in ["Eternal Flame", "Ward the Threshold", "Sever the Thread", "Unseal",
			"Blood Preservation", "Blood Scrying", "Blood Pact", "The Blood Rite",
			"Name the Dead", "Bind a Whisperer", "Bind the Risen", "The Long Sleep"]:
		if not rows.contains(name):
			return test._fail("Missing " + name + " in " + rows)
	if rows.contains("Corpse-light") or not game.qa_highlight("Eternal Flame"):
		return test._fail("The ritual list lacks an available Eternal Flame. " + rows)
	await test._shot("01_rituals")
	# Upper-right tab, then back by keyboard.
	await test._click(1071, 116)
	if not game.qa_ritual_state().contains("kit true") or game.qa_rows().is_empty():
		return test._fail("The ritual kit did not open")
	await test._shot("02_supplies")
	await test._key(KEY_TAB)
	if not game.qa_highlight("Unseal"):
		return test._fail("No attribute is available for Unseal. " + game.qa_rows())
	await test._key(KEY_ENTER)
	if not game.qa_ritual_state().contains("confirm true"):
		return test._fail("Unseal skipped its permanent sacrifice prompt")
	await test._shot("03_sacrifice")
	await test._key(KEY_ESCAPE)
	if game.qa_ritual_state() != before or game.screen_line() != "rites":
		return test._fail("Refusing to give up an attribute changed the world or closed Z")
	if not game.qa_highlight("Eternal Flame"):
		return test._fail("Refusing Unseal changed the supplied rites")
	await test._key(KEY_ENTER)
	if not game.qa_ritual_state().contains("preparing true"):
		return test._fail("Preparation did not start on Enter")
	await test._snap("04_preparation")
	await test._key(KEY_ESCAPE)
	var stopped: String = game.qa_ritual_state()
	if not stopped.contains("preparing false eternal false"):
		return test._fail("Stopping awarded a flame or left a task running. " + stopped)
	var start_turn := int(stopped.get_slice("turn ", 1))
	await test._key(KEY_Z)
	if not game.qa_highlight("Eternal Flame"):
		return test._fail("The spare supplies cannot prepare a second flame")
	await test._key(KEY_ENTER)
	await test._shot("05_flame")
	var finished: String = game.qa_ritual_state()
	if not finished.contains("preparing false eternal true") or int(finished.get_slice("turn ", 1)) - start_turn != 30:
		return test._fail("The flame must take exactly 30 turns. " + finished + " " + game.qa_probe_events())
	print("Ritual practice passed. ", finished)
