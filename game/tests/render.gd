extends SceneTree
## Draws the title screen and a young town with the real graphics driver, and fails if a shader does not compile or the
## picture is empty. Needs a screen.
## Run: godot --path game --script res://tests/render.gd -- <directory for the pictures>

const SAVE := "Render Test"
const TIMEOUT_MS := 120_000


## Collects shader and script errors, from any thread.
class Errors extends Logger:
	var _lock := Mutex.new()
	var _found: PackedStringArray = []

	func _log_error(_function: String, file: String, line: int, code: String, rationale: String, _notify: bool,
			type: int, _backtraces: Array[ScriptBacktrace]) -> void:
		if type != ERROR_TYPE_SCRIPT and type != ERROR_TYPE_SHADER:
			return
		_lock.lock()
		_found.append("%s:%d %s" % [file, line, rationale if not rationale.is_empty() else code])
		_lock.unlock()

	func found() -> PackedStringArray:
		_lock.lock()
		var all := _found.duplicate()
		_lock.unlock()
		return all


var game: Node
var errors := Errors.new()
var failures: PackedStringArray = []
var dir := "."


func _initialize() -> void:
	OS.add_logger(errors)
	var args := OS.get_cmdline_user_args()
	if not args.is_empty():
		dir = args[0]
	await process_frame
	print("render: %s, %s, %s" % [RenderingServer.get_video_adapter_name(), RenderingServer.get_video_adapter_api_version(),
			RenderingServer.get_current_rendering_driver_name()])
	game = root.get_node_or_null("Game")
	if game == null or not game.has_method("start_solo"):
		_fail("GameClient is missing: run scripts/build.sh, then godot --headless --path game --import")
		_finish()
		return
	_forget()
	var main: Node = (load("res://scenes/main.tscn") as PackedScene).instantiate()
	root.add_child(main)
	await _picture("title", 30)
	main._start_solo(SAVE, {"seed": 7, "size": 128, "ai_civs": 2, "raiders": false, "open": false})
	var deadline := Time.get_ticks_msec() + TIMEOUT_MS
	while main._hud == null or game.my_buildings("town_center").is_empty():
		if Time.get_ticks_msec() > deadline:
			_fail("the game never appeared")
			break
		await process_frame
	if main._hud != null:
		await _picture("town", 60)
	main.queue_free()
	game.leave()
	await process_frame
	_forget()
	_finish()


func _picture(name: String, wait: int) -> void:
	for i in wait:
		await process_frame
	await RenderingServer.frame_post_draw
	var image := root.get_texture().get_image()
	if image == null or image.is_empty():
		_fail("%s cannot be read back" % name)
		return
	var error := image.save_png(dir.path_join(name + ".png"))
	if error != OK:
		_fail("%s cannot be saved: %s" % [name, error_string(error)])
	var colours := {}
	for y in range(0, image.get_height(), 8):
		for x in range(0, image.get_width(), 8):
			colours[image.get_pixel(x, y).to_rgba32()] = true
	print("render: %s is %s with %d colours" % [name, image.get_size(), colours.size()])
	if colours.size() < 30:
		_fail("%s is as good as empty: %d colours" % [name, colours.size()])


func _forget() -> void:
	if game.list_saves().any(func(s: Dictionary) -> bool: return s.name == SAVE):
		game.delete_save(SAVE)


func _fail(what: String) -> void:
	failures.append(what)
	printerr("FAILED: ", what)


func _finish() -> void:
	OS.remove_logger(errors)
	var broken := errors.found()
	print("render: %d failures, %d shader or script errors" % [failures.size(), broken.size()])
	for e in broken:
		printerr("  ", e)
	quit(0 if failures.is_empty() and broken.is_empty() else 1)
