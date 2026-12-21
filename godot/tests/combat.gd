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
]

func _init() -> void:
	kind = "combat"
	cases = CASES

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
		if parts[1] == "flight" and not flight and label.begins_with("bow"):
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
		if game.in_view("") != (3 if fight.id == "flanks" else 1):
			return _fail("Wrong opponents for " + fight.id)
		var initial: String = game.qa_combat_state()
		await _snap(fight.id + "_00_target")
		if fight.id == "duel":
			# One complete idle cycle. Never send Wait, which spends a turn.
			for i in 4:
				await get_tree().create_timer(0.25).timeout
				await _snap("duel_00_idle_%d" % (i + 1))
				if game.qa_combat_state() != initial or game.qa_probe_events() != "" or game.qa_combat_frame() != "":
					return _fail("Time passed with no input")
		var opening := ""
		for step in fight.keys.size():
			if not game.is_standing() or game.in_view("") == 0:
				break
			var code: Key = fight.keys[step]
			var before: String = game.qa_combat_state()
			await _key(code)
			var label := "%s_%02d_%s" % [fight.id, step + 1, OS.get_keycode_string(code)]
			await _snap(label + "_input")
			if game.qa_combat_state() == before or game.qa_combat_rolls() == 0:
				return _fail("Expected a roll for " + label)
			if step == 0:
				opening = game.qa_probe_events()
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
