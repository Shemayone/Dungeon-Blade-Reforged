extends Node
## Audio check: loads every sound listed in res://audio/sounds.json and
## verifies that it imports, has a sensible length, loops when it should, is
## mono when it is positional, and has a bus to play on. Then plays one of
## each through a player to make sure playback starts.
##
## Run from the repository root:
##   godot --headless --path godot res://tests/audio_check.tscn
## Exits with code 0 when every sound passes, 1 otherwise.

var failures: Array[String] = []

func _fail(msg: String) -> void:
	failures.append(msg)
	printerr("FAIL ", msg)

func _ready() -> void:
	var text := FileAccess.get_file_as_string("res://audio/sounds.json")
	var data = JSON.parse_string(text)
	if data == null or not data.has("sounds"):
		_fail("sounds.json missing or unreadable")
		_finish(0, 0)
		return
	for bus in data["buses"]:
		if AudioServer.get_bus_index(bus) < 0:
			_fail("bus %s is not in default_bus_layout.tres" % bus)
	var ids := {}
	var files := 0
	for s in data["sounds"]:
		if ids.has(s["id"]):
			_fail("duplicate id %s" % s["id"])
		ids[s["id"]] = true
		if s["bus"] == "Music" or s["kind"] == "music":
			_fail("%s bypasses the MIDI player" % s["id"])
		if AudioServer.get_bus_index(s["bus"]) < 0:
			_fail("%s uses unknown bus %s" % [s["id"], s["bus"]])
		if s["files"].is_empty():
			_fail("%s has no files" % s["id"])
		for path in s["files"]:
			files += 1
			_check_stream(s, path)
	await _play_some(data["sounds"])
	_finish(ids.size(), files)

func _check_stream(s: Dictionary, path: String) -> void:
	if not ResourceLoader.exists(path):
		_fail("%s: %s does not exist" % [s["id"], path])
		return
	var stream = load(path)
	if not stream is AudioStream:
		_fail("%s: %s is not an AudioStream" % [s["id"], path])
		return
	var length: float = stream.get_length()
	if length <= 0.02 or length > 120.0:
		_fail("%s: %s has length %.2f s" % [s["id"], path, length])
	var loops := false
	if stream is AudioStreamOggVorbis:
		loops = stream.loop
	elif stream is AudioStreamWAV:
		loops = stream.loop_mode != AudioStreamWAV.LOOP_DISABLED
		if s["positional"] and stream.stereo:
			_fail("%s: positional sound %s should be mono" % [s["id"], path])
	if loops != bool(s["loop"]):
		_fail("%s: %s loop is %s, manifest says %s" % [s["id"], path, loops, s["loop"]])

func _play_some(sounds: Array) -> void:
	var player := AudioStreamPlayer.new()
	add_child(player)
	for s in sounds:
		player.stream = load(s["files"][0])
		player.bus = s["bus"]
		player.volume_db = s["volume_db"]
		player.play()
		# A 40 ms click can finish before the next frame on a busy machine.
		var started := player.playing
		await get_tree().process_frame
		if not started or (s["loop"] and not player.playing):
			_fail("%s did not start playing" % s["id"])
		player.stop()
	player.stream = null
	player.queue_free()
	# The mixer lets go of stopped playbacks a moment later.
	await get_tree().create_timer(0.3).timeout

func _finish(sounds: int, files: int) -> void:
	if failures.is_empty():
		print("audio check: %d sounds, %d files, all good" % [sounds, files])
		get_tree().quit(0)
	else:
		print("audio check: %d failure(s)" % failures.size())
		get_tree().quit(1)
