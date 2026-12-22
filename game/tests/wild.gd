extends SceneTree
## Pictures of the wild, from a world that the simulation really ran. Needs a library built with
## `scripts/build.sh --release --bench` and a screen.
## Run: godot --path game --script res://tests/wild.gd -- <directory> [only=flood,wildfire,...] [seeds=3,4,5]

const SHOTS: Array[Dictionary] = [
	{"name": "flood", "hazard": "flood", "season": "spring", "secs": 122, "minutes": 42, "seed": 4, "zoom": 3},
	{"name": "silt", "hazard": "flood", "season": "spring", "secs": 205, "minutes": 42, "seed": 4, "zoom": 3},
	{"name": "wildfire", "hazard": "wildfire", "season": "summer", "secs": 92, "minutes": 40, "seed": 8, "zoom": 3, "shift": Vector2i(4, -6)},
	{"name": "wildfire_night", "hazard": "wildfire", "season": "summer", "secs": 92, "minutes": 40, "seed": 8, "zoom": 3, "shift": Vector2i(4, -6), "time": 0.95},
	{"name": "ash", "hazard": "wildfire", "season": "summer", "secs": 190, "minutes": 40, "seed": 8, "zoom": 3, "shift": Vector2i(0, -4)},
	{"name": "drought", "hazard": "drought", "season": "summer", "secs": 150, "minutes": 42, "seed": 5, "zoom": 3},
	{"name": "blizzard", "hazard": "blizzard", "season": "winter", "secs": 140, "minutes": 46, "seed": 5, "zoom": 3},
	{"name": "gale", "hazard": "gale", "season": "autumn", "secs": 100, "minutes": 48, "seed": 10, "zoom": 3},
	{"name": "locusts", "hazard": "locusts", "season": "autumn", "secs": 110, "minutes": 40, "seed": 8, "zoom": 3},
	{"name": "quake", "hazard": "quake", "season": "summer", "secs": 58, "minutes": 40, "seed": 6, "zoom": 3},
	{"name": "stag", "legend": "lantern_stag", "season": "autumn", "secs": 30, "minutes": 30, "seed": 10, "zoom": 4, "time": 0.9},
	{"name": "moss", "legend": "grandmother_moss", "season": "summer", "secs": 40, "minutes": 30, "seed": 10, "zoom": 4},
	{"name": "winter", "legend": "pale_winter", "season": "winter", "secs": 40, "minutes": 30, "seed": 5, "zoom": 4},
	{"name": "alderman", "legend": "the_alderman", "season": "summer", "secs": 40, "minutes": 30, "seed": 10, "zoom": 4},
	{"name": "whale", "legend": "auntie_fathom", "season": "summer", "secs": 20, "minutes": 48, "seed": 3, "zoom": 3},
]

var game: Node
var dir := "."


func _initialize() -> void:
	var only: PackedStringArray = []
	var seeds: PackedStringArray = []
	for a in OS.get_cmdline_user_args():
		if a.begins_with("only="):
			only = a.trim_prefix("only=").split(",")
		elif a.begins_with("seeds="):
			seeds = a.trim_prefix("seeds=").split(",")
		else:
			dir = a
	await process_frame
	game = root.get_node("Game")
	for s: Dictionary in SHOTS:
		if only.is_empty() or only.has(str(s["name"])):
			if seeds.is_empty():
				await _shoot(s)
			# Other worlds, to look for a better place.
			for n in seeds:
				await _shoot(s.merged({"name": "%s_%s" % [s["name"], n], "seed": int(n)}, true))
	quit()


func _shoot(s: Dictionary) -> void:
	var main: Node = (load("res://scenes/main.tscn") as PackedScene).instantiate()
	root.add_child(main)
	await process_frame
	var home: Vector2i = game.wild_enter({"seed": s["seed"], "minutes": s["minutes"], "season": s["season"], "size": s.get("size", 160)})
	var at := home
	if s.has("hazard"):
		if not game.wild_provoke(str(s["hazard"]), float(s.get("bite", 1.2))):
			print("%s: no place for it" % s["name"])
			main.queue_free()
			return
	elif s.has("legend"):
		at = game.wild_summon(str(s["legend"]))
		if at.x < 0:
			print("%s: nowhere to be" % s["name"])
			main.queue_free()
			return
	for i in 120:
		await process_frame
		if main._hud != null:
			break
	game.wild_time(float(s.get("time", 0.45)))
	# The world runs in jumps of a second; the last stretch at its own pace, so that things are seen moving.
	for i in int(s["secs"]):
		game.wild_show(10)
		if i % 5 == 0:
			await process_frame
	for h: Dictionary in game.nature()["hazards"]:
		if str(h["kind"]) == str(s.get("hazard", "")):
			at = h["at"]
	if s.has("legend"):
		var now: Vector2i = game.wild_where(str(s["legend"]))
		if now.x >= 0:
			at = now
	var view: Node = main.find_child("World*", true, false)
	if view == null:
		view = main._world
	view.set_zoom_level(int(s["zoom"]))
	view.set_option("show_health", false)
	view.focus_tile(at + s.get("shift", Vector2i.ZERO))
	if not bool(s.get("hud", false)):
		for c: Node in main._hud.get_children():
			if c is CanvasLayer or c is CanvasItem:
				c.set("visible", false)
	for i in 90:
		if i % 12 == 0:
			game.wild_show(2)
			if s.has("legend") and game.wild_where(str(s["legend"])).x >= 0:
				view.focus_tile(game.wild_where(str(s["legend"])))
		await process_frame
	await RenderingServer.frame_post_draw
	root.get_texture().get_image().save_png(dir.path_join("wild_%s.png" % s["name"]))
	print("%s: %s" % [s["name"], str(game.nature()["hazards"]).left(300)])
	main.queue_free()
	await process_frame
	game.leave()
	await process_frame
