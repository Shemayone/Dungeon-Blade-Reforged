extends "res://tests/probe.gd"
## Real Z / Enter actions in prepared situations. The offsets choose
## natural rolls, including both doubles. No retries or forced results.

const CASES := [
	{ "id": "fire", "title": "Black fire", "hint": "Watch the wight four tiles east.",
	  "check": "Witchcraft 16/13 success", "expect": ["tick 100 ", "Body, severity: Light", "Wight at 39,16 hits_taken 1"] },
	{ "id": "miss", "title": "Black fire again", "hint": "Same foe. Compare its bar and your wound.",
	  "offset": 14, "check": "Witchcraft 11/13 failure", "expect": ["tick 100 ", "Body, severity: Light", "Wight at 39,16 hits_taken 0"] },
	{ "id": "light", "title": "Corpse-light", "hint": "Look at the crypt, light bar and dread.",
	  "check": "Witchcraft 16/10 success", "expect": ["tick 500 ", "light 895 ", "dread 2 "] },
	{ "id": "critical", "title": "Corpse-light again", "hint": "Compare the light and its price.",
	  "offset": 85, "check": "Witchcraft 20/10 critical", "expect": ["tick 500 ", "light 895 ", "dread 1 "] },
	{ "id": "dark", "title": "Corpse-light by lamplight", "hint": "Watch what happens to the lamp's reach.",
	  "offset": 411, "check": "Witchcraft 10/10 fumble", "expect": ["tick 800 ", "light 0 dark true", "dread 2 "] },
	{ "id": "mend", "title": "Blood-mend", "hint": "Watch the legs on the body diagram.",
	  "check": "Witchcraft 16/10 success", "expect": ["tick 100 ", "Legs, severity: Light, treated: true", "marks 1 "] },
	{ "id": "still", "title": "Still the restless", "hint": "Watch the hunter two tiles east.",
	  "check": "Witchcraft 16/10 success", "expect": ["tick 500 ", "BoneWalker at 38,16 hits_taken 0 Dormant"] },
	{ "id": "bones", "title": "Call the bones", "hint": "Watch the remains beside you.",
	  "check": "Witchcraft 16/12 success", "expect": ["tick 1000 ", "marks 1 ", "called true", "bones_left 90"] },
	{ "id": "shroud", "title": "Shroud", "hint": "Watch the hunter's intent and your outline.",
	  "check": "Witchcraft 16/12 success", "expect": ["tick 500 ", "Investigating", "shroud_left 55", "dread 2 ", "Body, severity: Light"] },
	{ "id": "study", "title": "Study a scroll", "hint": "Read the first scroll. Open Z again.",
	  "check": "Lore 16/12 success", "expect": ["tick 10000 ", "rites black_fire ", "scrolls 1"] },
]

func _init() -> void:
	kind = "magic"
	cases = CASES

func _process(delta: float) -> void:
	super._process(delta)
	if not $Guide.visible:
		return
	var result: String = game.qa_magic_check()
	var action := "Z   Rites      Enter   First row" if result.is_empty() else result
	$Guide/Panel/Rows/Notes.text = "%s\n%s     Seed %d" % [CASES[index].hint, action, case_seed]

func _capture_all() -> void:
	for family in ["gravefire", "black_sun", "bloodthorn"]:
		var sheet := load("res://art/magic/%s.png" % family) as Texture2D
		if sheet == null or sheet.get_size() != Vector2(32 * 64, 64):
			return _fail("Missing or incomplete magic strip for " + family)
	for n in CASES.size():
		_start(n)
		if failed:
			return
		var entry: Dictionary = CASES[n]
		var label: String = entry.id
		await get_tree().create_timer(0.35).timeout
		var before := _state()
		await _snap(label + "_before")
		await _key(KEY_Z)
		if game.screen_line() != "rites" or _state() != before:
			return _fail("Opening the rites changed the world or failed in " + label)
		await _snap(label + "_menu")
		await get_tree().create_timer(0.50).timeout
		await _key(KEY_ENTER)
		await _snap(label + "_cast")
		var after := _state()
		var result: String = game.qa_magic_check()
		if result.is_empty() or after == before or game.screen_line() == "rites":
			return _fail("The first row did not resolve in " + label)
		if probe_seed == 7:
			if result != entry.check:
				return _fail("%s rolled %s, expected %s" % [label, result, entry.check])
			for fragment in entry.expect:
				if not after.contains(fragment):
					return _fail("%s missing %s in %s" % [label, fragment, after])
		await _playback(label, after)
		if failed:
			return
		await _snap(label + "_after")
		if _state() != after:
			return _fail("Time passed with no input in " + label)
		if label == "study":
			await _key(KEY_Z)
			await _snap("study_learned")
		await get_tree().create_timer(0.35).timeout

# Watch the real rendered stages. Slow display frames must not skip the
# projectile, or let a subsequent attack play over the cast.
func _playback(label: String, after: String) -> void:
	var stages := ["gather", "release", "flight", "impact", "beat", "settle"]
	var current := -1
	var deadline := Time.get_ticks_msec() + 15000
	while Time.get_ticks_msec() < deadline:
		await RenderingServer.frame_post_draw
		var phase: String = game.qa_magic_frame()
		if phase.is_empty():
			if current != stages.size() - 1:
				_fail("Incomplete cast in " + label)
			return
		if not game.qa_combat_frame().is_empty() or _state() != after:
			return _fail("Overlapping attack or extra turn during " + label)
		if stages.find(phase) == current:
			continue
		current += 1
		if current >= stages.size() or phase != stages[current]:
			return _fail("Unexpected phase in " + label + " at " + phase)
		if phase in ["flight", "beat"]:
			_save_frame(label + "_" + phase)
	_fail("Cast did not finish in " + label)
