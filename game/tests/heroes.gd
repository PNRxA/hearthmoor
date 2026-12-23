extends SceneTree
## Pictures of heroes and expeditions, from a world that the simulation really ran and with orders given through the interface.
## Needs a library built with `scripts/build.sh --release --bench` and a screen.
## Run: godot --path game --script res://tests/heroes.gd -- <directory> [seed=4] [minutes=60] [text=1.0] [scale=1.0]

var game: Node
var main: Node
var hud: Node
var dir := "."
var opts := {"seed": 4, "minutes": 60, "text": 1.0, "scale": 1.0}
var last := 0


func _initialize() -> void:
	for a in OS.get_cmdline_user_args():
		if a.contains("="):
			opts[a.get_slice("=", 0)] = float(a.get_slice("=", 1))
		else:
			dir = a
	await process_frame
	game = root.get_node("Game")
	var settings: Node = root.get_node("Settings")
	settings.put("text_size", opts.text)
	settings.put("ui_scale", opts.scale)
	main = (load("res://scenes/main.tscn") as PackedScene).instantiate()
	root.add_child(main)
	await process_frame
	var home: Vector2i = game.wild_enter({"seed": int(opts.seed), "minutes": int(opts.minutes), "size": 160})
	while main._hud == null:
		await process_frame
	hud = main._hud
	game.wild_time(0.45)
	var o: Dictionary = game.heroes()
	print("heroes %d, relics %d, sites %d, trips %d, pieces %d, done %d" % [o.heroes.size(), o.relics.size(), o.sites.size(), o.trips.size(), o.pieces, o.done])
	await _free(2)
	hud.open_heroes("band")
	await _shot("band")
	hud.open_heroes("relics")
	await _shot("relics")
	hud.open_heroes("roads")
	await _shot("roads")
	var place := await _place()
	if place.is_empty():
		print("no place to go to")
		quit()
		return
	hud._close_all()
	hud.view.set_zoom_level(4)
	hud.view.focus_tile(place.at)
	await _wait(30)
	for down: bool in [true, false]:
		var b := InputEventMouseButton.new()
		b.button_index = MOUSE_BUTTON_LEFT
		b.pressed = down
		b.position = Vector2(root.size) * 0.5
		b.global_position = b.position
		Input.parse_input_event(b)
		Input.flush_buffered_events()
		await _wait(3)
	await _shot("site")
	hud.open_heroes("roads")
	await _wait(5)
	_press("plan %s %s" % [place.quest, place.id])
	await _wait(5)
	var going := 0
	for h: Dictionary in game.heroes().heroes:
		if h.post == "home" and int(h.hurt_until) <= int(game.world().tick) and going < 2:
			_press("goes %d" % int(h.id))
			going += 1
	_press("kit ropes")
	_press("kit lamps")
	await _shot("plan")
	hud._windows[-1]._go.pressed.emit()
	await _wait(3)
	hud._close_all()
	for i in 40:
		await _step(10)
		var mine: Array = game.parties().filter(func(p: Dictionary) -> bool: return int(p.civ) == game.my_civ())
		if not mine.is_empty() and i > 4:
			hud.view.set_zoom_level(4)
			hud.view.focus_tile(Vector2i(mine[0].pos))
			await _wait(20)
			for k in 8:
				game.wild_show(1)
				await _wait(6)
			await _shot("walking")
			break
	var shown := 0
	while shown < 3:
		await _until(func() -> bool:
			var t: Dictionary = load("res://ui/heroes/heroes.gd").deciding()
			if not t.is_empty() and hud._road._scene == null:
				hud._close_all()
				hud._road.open_scene(int(t.id))
			return hud._road._scene != null or game.heroes().trips.is_empty())
		if hud._road._scene == null:
			# Somebody else was there first. Off to the next place.
			await _free(1)
			var next := await _place()
			var well: Array = game.heroes().heroes.filter(func(h: Dictionary) -> bool: return h.post == "home" and int(h.hurt_until) <= int(game.world().tick)).map(func(h: Dictionary) -> int: return int(h.id))
			if next.is_empty():
				break
			game.command("send_expedition", {"quest": next.quest, "site": next.id, "heroes": well.slice(0, 3), "kit": ["remedies"], "open": false})
			continue
		shown += 1
		await _shot("scene_%d" % shown)
		_press("choice %d" % (shown % 2))
		await _wait(4)
		await _shot("outcome_%d" % shown)
		hud._close_all()
	await _until(func() -> bool: return game.heroes().trips.is_empty())
	hud._close_all()
	hud.open_heroes("roads")
	await _wait(4)
	var past: Array = game.heroes().past
	if not past.is_empty():
		var tale: Control = load("res://ui/heroes/tale_win.gd").new(past[-1].quest, past[-1].pages, past[-1].haul, past[-1].lost)
		hud.open_window(tale)
		await _shot("tale")
	hud._close_all()
	await _captain(home)
	quit()


func _captain(home: Vector2i) -> void:
	hud.view.set_zoom_level(3)
	hud.view.focus_tile(home)
	for u: int in game.my_units(""):
		var unit: Dictionary = game.unit(u)
		if not root.get_node("Db").unit(str(unit.kind)).get("military", false):
			continue
		var free: Array = game.heroes().heroes.filter(func(h: Dictionary) -> bool: return h.post != "away" and int(h.hurt_until) <= int(game.world().tick))
		if free.is_empty():
			print("nobody free to lead")
			return
		game.command("lead_squad", {"hero": int(free[0].id), "unit": u})
		await _step(2)
		if game.heroes().heroes.any(func(h: Dictionary) -> bool: return h.post == "leading"):
			hud.view.select_units(PackedInt32Array([u]))
			hud.view.focus_tile(Vector2i(unit.pos))
			await _wait(20)
			await _shot("captain")
			return


## Until this many of them are at home.
func _free(n: int) -> void:
	await _until(func() -> bool:
		return game.heroes().heroes.filter(func(h: Dictionary) -> bool: return h.post == "home" and int(h.hurt_until) <= int(game.world().tick)).size() >= n)


func _place() -> Dictionary:
	for i in 60:
		for s: Dictionary in game.heroes().sites:
			if not s.spent and str(s.needs).is_empty() and s.quest != "wreck":
				return s
		await _step(50)
	return {}


func _press(nav: String) -> void:
	for b: Node in root.find_children("*", "Button", true, false):
		if b.has_meta("nav_id") and str(b.get_meta("nav_id")) == nav and (b as Button).is_visible_in_tree():
			if (b as Button).toggle_mode:
				(b as Button).button_pressed = not (b as Button).button_pressed
			(b as Button).pressed.emit()
			return
	print("nothing to press: ", nav)


func _step(ticks: int) -> void:
	game.wild_show(ticks)
	await process_frame


func _until(what: Callable) -> void:
	for i in 600:
		if what.call():
			return
		await _step(20)
	print("waited in vain")


func _wait(frames: int) -> void:
	for i in frames:
		await process_frame


func _shot(name: String) -> void:
	# News that came by the hundred has stretched the columns.
	hud.layout()
	await _wait(30)
	await RenderingServer.frame_post_draw
	root.get_texture().get_image().save_png(dir.path_join("heroes_%s.png" % name))
	print("shot ", name)
