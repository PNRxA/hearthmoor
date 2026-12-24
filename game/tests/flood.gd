extends SceneTree
## A guest of crates/server/examples/hostile.rs: enters its world, asks for a flood, and says how it was. scripts/flood.sh runs it.
## The arguments are an address, the name of the flood and how many seconds to stay.

var game: Node
var main: Node
## The longest time that one frame has taken, in milliseconds.
var slowest := 0.0
var frames := 0
var _last := 0
var _states := 0
var _failed := ""


func _initialize() -> void:
	await process_frame
	game = root.get_node("Game")
	var args := OS.get_cmdline_user_args()
	var settings: Node = root.get_node("Settings")
	settings.put("language", "en")
	settings.put("captions", true)
	settings.put("max_fps", 60)
	main = (load("res://scenes/main.tscn") as PackedScene).instantiate()
	root.add_child(main)
	await _wait(0.5)
	var early := args[1].begins_with("@")
	if early:
		settings.put("name", args[1])
	main._join_server(args[0], "")
	if not await _until(func() -> bool: return main._lobby != null or early and main._hud != null):
		return _end("no lobby")
	if not early:
		main._lobby.chosen.emit("new", -1)
		if not await _until(func() -> bool: return main._hud != null and not game.my_buildings("town_center").is_empty()):
			return _end("no realm")
		await _wait(3.0)
	game.state_changed.connect(func(_s: String) -> void: _states += 1)
	game.connection_failed.connect(func(why: String) -> void: _failed = why)
	print("flood: begins")
	if not early:
		game.chat("world", args[1])
	slowest = 0.0
	frames = 0
	var began := Time.get_ticks_msec()
	var panels: Array = load("res://ui/hud/hud.gd").PANELS.keys()
	var turn := 0
	while Time.get_ticks_msec() - began < int(args[2]) * 1000 and game.connect_state() != "offline":
		# Everything there is to look at has its turn.
		if main._hud != null:
			main._hud._close_all()
			if turn % 2 == 0:
				main._hud.toggle_panel(panels[turn / 2 % panels.size()])
		turn += 1
		await _wait(1.0)
	var secs := (Time.get_ticks_msec() - began) / 1000.0
	# Whatever it ended with is on screen now.
	await _wait(1.0)
	print("flood: slowest frame %.0f ms, %.0f frames a second over %.0f s, %d changes of state, %s" % [slowest, frames / secs, secs, _states, "played on" if _failed.is_empty() else "left: " + _failed.left(90)])
	var from := Time.get_ticks_usec()
	main._leave()
	await process_frame
	_end("leaving took %.0f ms" % ((Time.get_ticks_usec() - from) / 1000.0))


func _end(how: String) -> void:
	print("flood: ", how)
	quit()


func _process(_delta: float) -> bool:
	var now := Time.get_ticks_usec()
	if _last > 0:
		slowest = maxf(slowest, (now - _last) / 1000.0)
	_last = now
	frames += 1
	return false


func _wait(secs: float) -> void:
	await create_timer(secs).timeout


func _until(done: Callable) -> bool:
	var deadline := Time.get_ticks_msec() + 60_000
	while not done.call():
		if Time.get_ticks_msec() > deadline:
			return false
		await process_frame
	return true
