extends "res://tests/probe.gd"
## Open combat.tscn to play. Pass -- --capture <folder> for the same
## fights by key, with the guide hidden and an event trace beside each PNG.

const CASES := [
	{ "id": "duel", "title": "Thief against bone-walker",
	  "hint": "Try F, then restart and step left.", "keys": [KEY_F, KEY_F] },
	{ "id": "heavy", "title": "Barbarian against shambler",
	  "hint": "H swings hard. G holds your guard.", "keys": [KEY_H, KEY_H] },
	{ "id": "bow", "title": "Ranger against stone warden",
	  "hint": "Tab marks the sleeper. F shoots.", "keys": [KEY_F, KEY_F] },
	{ "id": "flanks", "title": "Warrior against three walkers",
	  "hint": "G guards. Tab chooses a foe. F strikes.", "keys": [KEY_G, KEY_F, KEY_F, KEY_F] },
	{ "id": "wound", "title": "Mage against bone-walker",
	  "hint": "Press . to wait for a blow. T treats a wound.", "keys": [KEY_PERIOD] },
	{ "id": "answer", "title": "Thief against bone-walker, to be answered",
	  "hint": "When the tile under you is marked, step off it. Then strike.", "keys": [] },
	{ "id": "sweep", "title": "Thief against wight",
	  "hint": "The marks cover its whole side. Step straight back.", "keys": [] },
	{ "id": "strife", "title": "Three diggers against two ghouls",
	  "hint": "Press . to watch, or strike a ghoul down beside them.", "keys": [] },
	{ "id": "spear", "title": "Warrior against two walkers in line",
	  "hint": "4 runs both through. 3 drives the first back.", "keys": [KEY_4, KEY_3] },
	{ "id": "axe", "title": "Barbarian against three abreast",
	  "hint": "3 cuts across all three. 4 goes for the legs.", "keys": [KEY_3, KEY_4] },
	{ "id": "thrown", "title": "Thief against a shambler four tiles off",
	  "hint": "4 throws the dagger. Walk over it and press , to have it back.", "keys": [KEY_4] },
	{ "id": "crossbow", "title": "Ranger with a crossbow against stone warden",
	  "hint": "F shoots. F again loads it, and again shoots.", "keys": [KEY_F, KEY_F, KEY_F] },
	{ "id": "sling", "title": "Ranger with a sling against stone warden",
	  "hint": "F slings a stone. 3 goes for the head.", "keys": [KEY_F, KEY_3] },
	{ "id": "pike", "title": "Warrior with a pike against two walkers",
	  "hint": "4 runs both through from where you stand.", "keys": [KEY_4, KEY_F] },
]

func _init() -> void:
	kind = "combat"
	cases = CASES

func _is_shot(label: String) -> bool:
	return label.begins_with("bow") or label.begins_with("crossbow") or label.begins_with("sling")

# Sample the frame Godot actually drew. Do not guess the frame rate or
# spend another turn waiting for the animation.
func _exchange(label: String) -> void:
	var contacts := 0
	var flight := false
	var fallen := false
	var state: String = game.qa_combat_state()
	var deadline := Time.get_ticks_msec() + 15000
	while Time.get_ticks_msec() < deadline:
		await RenderingServer.frame_post_draw
		var frame: String = game.qa_combat_frame()
		if frame.is_empty():
			if contacts != game.qa_combat_rolls() or state != game.qa_combat_state():
				return _fail("Playback lost an attack or changed the world in " + label)
			return
		var parts := frame.split(" ")
		var n := int(parts[0])
		if parts[1] == "flight" and not flight and _is_shot(label):
			flight = true
			_save_frame(label + "_flight")
		if parts[1] == "contact" and n != contacts:
			if n != contacts + 1:
				return _fail("Out of order in " + label + " at " + frame)
			contacts = n
			print("Contact ", frame)
			_save_frame(label + "_contact_%02d" % n)
		if parts[1] == "settle" and "Fell" in frame and not fallen:
			fallen = true
			_save_frame(label + "_fall")
	_fail("Playback did not finish in " + label)

func _capture_all() -> void:
	for n in CASES.size():
		_start(n)
		if failed:
			return
		var fight: Dictionary = CASES[n]
		await _key(KEY_TAB)
		if game.in_view("") != { "flanks": 3, "strife": 5, "spear": 2, "pike": 2, "axe": 3 }.get(fight.id, 1):
			return _fail("Wrong opponents for " + fight.id)
		if fight.id in ["spear", "axe", "thrown", "crossbow", "sling", "pike"] and not ": ready" in game.moves_line():
			return _fail("No move is ready in " + fight.id + ": " + game.moves_line())
		var initial: String = game.qa_combat_state()
		await _snap(fight.id + "_00_target")
		if fight.id == "spear":
			# What the second move does, as if its line were pointed at.
			game.note_move(1)
			await get_tree().process_frame
			await _snap("spear_00_note")
			game.note_move(-1)
		if fight.id == "duel":
			# One complete idle cycle. Never send Wait, which spends a turn.
			for i in 4:
				await get_tree().create_timer(0.25).timeout
				await _snap("duel_00_idle_%d" % (i + 1))
				if game.qa_combat_state() != initial or game.qa_probe_events() != "" or game.qa_combat_frame() != "":
					return _fail("Time passed with no input")
		if fight.id in ["answer", "sweep"]:
			await _answer(fight.id)
			if failed:
				return
			continue
		if fight.id == "strife":
			await _watch()
			if failed:
				return
			continue
		var opening := ""
		for step in fight.keys.size():
			if not game.is_standing() or game.in_view("") == 0:
				break
			var code: Key = fight.keys[step]
			var before: String = game.qa_combat_state()
			await _key(code)
			var label := "%s_%02d_%s" % [fight.id, step + 1, OS.get_keycode_string(code)]
			await _snap(label + "_input")
			if fight.id == "crossbow" and step == 1:
				# Loading takes time and rolls nothing.
				if game.qa_combat_state() == before or not ": ready" in game.moves_line():
					return _fail("The crossbow was not loaded: " + game.moves_line())
				continue
			if game.qa_combat_state() == before or game.qa_combat_rolls() == 0:
				return _fail("Expected a roll for " + label)
			if step == 0:
				opening = game.qa_probe_events()
				# How many the first move has to have rolled against, and its line.
				var words: Array = {
					"spear": ["You drive your point through the", 2],
					"pike": ["You drive your point through the", 2],
					"axe": ["Your swing goes on into the", 3],
					"thrown": ["You throw at the", 1],
				}.get(fight.id, ["", 0])
				if words[1] > 0 and opening.count(words[0]) < words[1]:
					return _fail("The move missed somebody in " + label + ": " + opening)
				if fight.id == "thrown" and game.moves_line() != "":
					return _fail("The dagger should have left the hand: " + game.moves_line())
				if fight.id == "flanks" and game.qa_combat_rolls() < 3:
					return _fail("Guard should face all three attackers")
			await _exchange(label)
			if failed:
				return
			await _snap(label + "_after")
		if fight.id == "duel":
			var settled: String = game.qa_combat_state()
			_start(n)
			await _key(KEY_TAB)
			if game.qa_combat_state() != initial:
				return _fail("Restart changed the encounter")
			await _key(KEY_LEFT)
			await _snap("duel_01_bump_input")
			if opening != game.qa_probe_events():
				return _fail("Stepping into the foe and striking produced different events")
			await _exchange("duel_01_bump")
			# Send the same keys before the first swing has finished.
			_start(n)
			await _key(KEY_TAB)
			await _key(KEY_F)
			if game.qa_combat_frame().is_empty():
				return _fail("No swing to interrupt")
			if game.is_standing() and game.in_view("") > 0:
				await _key(KEY_F)
			if game.qa_combat_state() != settled:
				return _fail("Fast input skipped or repeated an action")

# Trade blows until a heavy move is shown, step off the marked tiles, and
# find the creature wide open.
func _answer(id: String) -> void:
	for turn in 6:
		if "shows" in game.melee_line():
			break
		await _key(KEY_G)
		await _exchange("%s_%02d_G" % [id, turn + 1])
		if failed:
			return
	var line: String = game.melee_line()
	if not "shows" in line:
		return _fail("No heavy move in six turns of " + id + ": " + line)
	await _snap(id + "_shown")
	var wounds: String = game.qa_combat_state().get_slice("alive", 0)
	# A chop takes one tile, a sweep the whole side.
	await _key(KEY_UP if id == "answer" else KEY_LEFT)
	await _snap(id + "_stepped")
	line = game.melee_line()
	if not "open" in line or game.qa_combat_rolls() != 0:
		return _fail("The move should have missed in " + id + ": " + line)
	if wounds.get_slice("wounds", 1) != game.qa_combat_state().get_slice("alive", 0).get_slice("wounds", 1):
		return _fail("Stepping off the tile should cost nothing in " + id)
	if id == "answer":
		await _key(KEY_F)
		if not "reeling" in game.qa_probe_events():
			return _fail("The blow should have found it open: " + game.qa_probe_events())
		await _exchange(id + "_open_F")
	else:
		await _key(KEY_RIGHT)
	await _snap(id + "_after")

# Stand by while the dead and the living settle it between them.
func _watch() -> void:
	if not "ghoul" in game.strife_line():
		return _fail("The ghouls should be after the gang: " + game.strife_line())
	var shown := false
	for turn in 12:
		await _key(KEY_PERIOD)
		if game.qa_combat_frame() != "":
			shown = true
			await _snap("strife_%02d_blow" % (turn + 1))
		if game.strife_line() == "":
			break
	await _snap("strife_after")
	if not shown:
		return _fail("Nobody struck a blow in twelve turns")
