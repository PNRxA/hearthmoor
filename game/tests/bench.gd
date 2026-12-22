extends SceneTree
## Measures the client in a late, crowded world: what a frame costs and where, for every zoom and every window.
## Needs a library with the made-up world inside, so run it through scripts/bench.sh.
## Options after `--`: size=512 out=<directory for pictures and results> buildings= squads= ships= draw=0

const FRAMES := 240
## Server updates come five times a second, and --fixed-fps makes every frame a sixtieth.
const UPDATE_EVERY := 12

var opts := {"size": "256", "out": ".", "buildings": "1500", "squads": "300", "ships": "60", "draw": "1", "cpu": "1", "layers": "1", "reveal": "1", "soak": "0", "quality": "high",
	"season": "autumn", "weather": "rain", "time": "0.0"}
var game: Node
var main: Node
var view: Node2D
var results := {}
var _step := 0
var _frame_ms: PackedFloat64Array = []
var _last := 0


func _initialize() -> void:
	for a in OS.get_cmdline_user_args():
		var pair := a.split("=", true, 1)
		opts[pair[0]] = pair[1]
	var booted := Time.get_ticks_msec()
	await process_frame
	game = root.get_node_or_null("Game")
	if game == null or not game.has_method("bench_enter"):
		printerr("FAILED: this needs scripts/bench.sh")
		quit(1)
		return
	main = (load("res://scenes/main.tscn") as PackedScene).instantiate()
	root.add_child(main)
	_last = Time.get_ticks_usec()
	process_frame.connect(_tick)
	await _frames(10)
	_note("start", {"engine and scripts ms": booted, "title slowest frame ms": _worst(), "until title drawn ms": Time.get_ticks_msec()})
	# The game gets ready behind the title screen.
	_frame_ms.clear()
	await _frames(60)
	_note("title", {"slowest frame ms": _worst(), "parts": game.bench_take(), "slowest parts ms": game.bench_worst()})

	game.bench_take()
	_frame_ms.clear()
	RenderingServer.render_loop_enabled = false
	game.bench_enter({"size": int(opts["size"]), "buildings": int(opts["buildings"]), "squads": int(opts["squads"]),
		"ships": int(opts["ships"]), "season": opts["season"], "weather": opts["weather"], "time": float(opts["time"]),
		"reveal": opts["reveal"] == "1"})
	_last = Time.get_ticks_usec()
	_frame_ms.clear()
	while main._hud == null:
		await process_frame
	view = main._hud.view
	view.set_option("edge_scroll", false)
	view.set_option("quality", opts["quality"])
	await _frames(30)
	var entering := _frame_ms.duplicate()
	entering.sort()
	entering.reverse()
	_note("enter", {"slowest frames ms": entering.slice(0, 4), "parts": _pick(game.bench_take(), "start")})
	if opts["cpu"] == "1":
		await _processor()
	if int(opts["soak"]) > 0:
		await _soak(int(opts["soak"]))
	RenderingServer.render_loop_enabled = true

	if opts["draw"] == "1":
		main._hud.process_mode = Node.PROCESS_MODE_DISABLED
		for i in 90:
			view.bench_pose()
			await process_frame
		for zoom in range(1, 6):
			view.set_zoom_level(zoom)
			await _frames(60)
			view.bench_pose()
			await process_frame
			await _picture("zoom%d" % zoom)
			var cost := await _drawing(12)
			var calls := Performance.get_monitor(Performance.RENDER_TOTAL_DRAW_CALLS_IN_FRAME)
			var numbers := {"work ms": cost, "draw calls": calls}
			if zoom % 2 == 1 and opts["layers"] == "1":
				numbers.merge(await _layers(cost))
			_note("draw zoom %d" % zoom, numbers)
	_note("memory", {
		"textures MB": Performance.get_monitor(Performance.RENDER_TEXTURE_MEM_USED) / 1048576.0,
		"buffers MB": Performance.get_monitor(Performance.RENDER_BUFFER_MEM_USED) / 1048576.0,
		"resident MB": game.bench_process().y,
		"objects": Performance.get_monitor(Performance.OBJECT_COUNT),
	})
	var file := FileAccess.open(str(opts["out"]).path_join("bench.json"), FileAccess.WRITE)
	file.store_string(JSON.stringify(results, "\t"))
	file.close()
	main.queue_free()
	await process_frame
	quit()


## Every zoom, every window and a big update, without drawing.
func _processor() -> void:
	for zoom in range(1, 6):
		view.set_zoom_level(zoom)
		await _frames(60)
		_note("cpu zoom %d" % zoom, await _measure(FRAMES))
	view.set_zoom_level(3)
	await _frames(60)
	for id: String in main._hud.PANELS:
		main._hud.toggle_panel(id)
		await _frames(30)
		_note("cpu panel %s" % id, await _measure(120))
		main._hud.toggle_panel(id)
		await _frames(5)
	game.bench_take()
	_frame_ms.clear()
	game.bench_resync()
	await _frames(3)
	var parts: Dictionary = game.bench_take()
	_note("resync", {"slowest frame ms": _worst(), "decode ms": parts.get("network", 0.0), "apply ms": parts.get("mirror", 0.0),
		"sync ms": parts.get("view.sync", 0.0), "bytes": parts.get("network.bytes", 0.0)})


## A long session in fast forward: the camera roams, windows come and go. Nothing may keep growing.
func _soak(minutes: int) -> void:
	var panels: Array = main._hud.PANELS.keys()
	for minute in minutes + 1:
		if minute % maxi(1, minutes / 8) == 0:
			_note("soak minute %d" % minute, {"resident MB": game.bench_process().y,
				"scripts MB": Performance.get_monitor(Performance.MEMORY_STATIC) / 1048576.0,
				"objects": Performance.get_monitor(Performance.OBJECT_COUNT), "nodes": Performance.get_monitor(Performance.OBJECT_NODE_COUNT)})
		if minute % 3 == 0:
			main._hud.toggle_panel(panels[(minute / 3) % panels.size()])
		view.set_zoom_level(1 + minute % 5)
		view.focus_tile(Vector2i(20 + minute * 37 % 200, 20 + minute * 53 % 200))
		for i in 3600:
			if i % UPDATE_EVERY == 0:
				_step += 1
				game.bench_update(_step * 0.2)
			if i % 600 == 0:
				view.fixture_fx(Vector2i(60, 60))
			await process_frame
		if minute % 3 == 0:
			main._hud._close_all()


## Averages over some frames, with server updates coming in.
func _measure(n: int) -> Dictionary:
	game.bench_take()
	game.bench_worst()
	_frame_ms.clear()
	for i in n:
		if i % UPDATE_EVERY == 0:
			_step += 1
			game.bench_update(_step * 0.2)
		await process_frame
	var parts: Dictionary = game.bench_take()
	var total := _mean()
	var out := {"frame ms": total, "slowest frame ms": _worst(), "slowest parts ms": game.bench_worst()}
	for key: String in parts:
		out[key] = float(parts[key]) / n
	# What is left is the engine and the interface: its scripts, layout and drawing orders.
	out["interface"] = total - float(out.get("view", 0.0)) - float(out.get("network", 0.0)) - float(out.get("mirror", 0.0))
	return out


## What each layer adds to the time to draw a frame.
func _layers(all: float) -> Dictionary:
	var out := {}
	var parts := {"interface": main._hud.get_children().filter(func(n: Node) -> bool: return n is CanvasLayer)}
	for i in view.get_child_count():
		parts["layer %d %s" % [i, view.get_child(i).get_class()]] = [view.get_child(i)]
	for name: String in parts:
		for n: Node in parts[name]:
			n.set("visible", false)
		await _frames(3)
		out[name] = all - await _drawing(8)
		for n: Node in parts[name]:
			n.set("visible", true)
	return out


## Processor time per drawn frame, over all threads.
func _drawing(n: int) -> float:
	var from: float = game.bench_process().x
	await _frames(n)
	return (float(game.bench_process().x) - from) / n


func _tick() -> void:
	var now := Time.get_ticks_usec()
	_frame_ms.append((now - _last) / 1000.0)
	_last = now


func _frames(n: int) -> void:
	for i in n:
		await process_frame


func _mean() -> float:
	var sum := 0.0
	for ms in _frame_ms:
		sum += ms
	return sum / maxi(1, _frame_ms.size())


func _worst() -> float:
	var worst := 0.0
	for ms in _frame_ms:
		worst = maxf(worst, ms)
	return worst


func _pick(d: Dictionary, prefix: String) -> Dictionary:
	var out := {}
	for key: String in d:
		if key.begins_with(prefix):
			out[key] = d[key]
	return out


func _picture(name: String) -> void:
	await RenderingServer.frame_post_draw
	root.get_texture().get_image().save_png(str(opts["out"]).path_join(name + ".png"))


func _note(what: String, numbers: Dictionary) -> void:
	results[what] = numbers
	var line: PackedStringArray = []
	for key: String in numbers:
		var v: Variant = numbers[key]
		line.append("%s %s" % [key, "%.2f" % v if v is float else str(v)])
	print("bench: %s: %s" % [what, ", ".join(line)])
