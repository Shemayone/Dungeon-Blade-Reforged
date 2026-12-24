extends RefCounted
## `--scenario=display`: every figure on the map is shown with dots of one
## size in windows of several sizes, at every step of the zoom, and the
## small map of the camp has its colours.

static func run(smoke: Node) -> void:
	var game: Node = smoke.game
	await smoke._key(KEY_ENTER)
	await smoke._shot("600_camp_small_map")
	# Ground, lanes and tents: a blank box had one colour and the dot.
	var picture: Image = smoke.get_viewport().get_texture().get_image()
	var scale := picture.get_width() / 1280.0
	var seen := {}
	for y in range(8, 160, 4):
		for x in range(1048, 1272, 4):
			var at := Vector2i((Vector2(x, y) * scale).round())
			seen[picture.get_pixelv(at).to_html(false)] = true
	print("small map: ", seen.keys())
	for colour in ["3a522c", "8e7a56", "966234"]:
		if not seen.has(colour):
			return smoke._fail("the small map of the camp shows " + colour)
	var window := smoke.get_window()
	for size in [Vector2i(1280, 720), Vector2i(1366, 768), Vector2i(1600, 900), Vector2i(1920, 1080)]:
		window.size = size
		for i in 10:
			await smoke.get_tree().process_frame
		for step in [KEY_MINUS, KEY_EQUAL, KEY_EQUAL, KEY_MINUS]:
			await smoke._key(step)
			for i in 40:
				await smoke.get_tree().process_frame
			var camera: Camera2D = smoke.get_viewport().get_camera_2d()
			var stretch: Vector2 = smoke.get_viewport().get_stretch_transform().get_scale()
			var dots: Vector2 = camera.zoom * stretch
			print(window.size, " zoom ", camera.zoom, " screen pixels to a dot of the ground ", dots)
			for n in [dots.x, dots.y]:
				if absf(n - roundf(n)) > 0.001 or (roundi(n) != 1 and roundi(n) % 2 != 0):
					return smoke._fail("figures have even dots at %s: %s" % [window.size, dots])
			# And the map lies on whole pixels once the view is at rest.
			var origin: Vector2 = smoke.get_viewport().get_screen_transform() * (game.get_canvas_transform() * Vector2.ZERO)
			if (origin - origin.round()).abs().x > 0.05 or (origin - origin.round()).abs().y > 0.05:
				return smoke._fail("the map rests on whole pixels at %s: %s" % [window.size, origin])
		await smoke._shot("601_figures_%dx%d" % [size.x, size.y])
	# The biggest window once more, a step closer.
	await smoke._key(KEY_EQUAL)
	await smoke._shot("602_a_step_closer")
