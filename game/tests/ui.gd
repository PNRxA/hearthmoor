extends SceneTree
## Walks through the real interface, from the title screen into a world, and opens every window on the way.
## Fails on any script error, which Godot itself only prints.
## Run: godot --headless --path game --script res://tests/ui.gd

const SAVE := "Interface Test"
const TIMEOUT_MS := 60_000


## Collects script errors, from any thread.
class Errors extends Logger:
	var _lock := Mutex.new()
	var _found: PackedStringArray = []

	func _log_error(_function: String, file: String, line: int, code: String, rationale: String, _notify: bool,
			type: int, _backtraces: Array[ScriptBacktrace]) -> void:
		if type != ERROR_TYPE_SCRIPT:
			return
		_lock.lock()
		_found.append("%s:%d %s" % [file, line, rationale if not rationale.is_empty() else code])
		_lock.unlock()

	func found() -> PackedStringArray:
		_lock.lock()
		var all := _found.duplicate()
		_lock.unlock()
		return all


# The interface is untyped here: its classes use autoloads, which do not exist yet when this script is compiled.
var game: Node
var main: Node
var errors := Errors.new()
var failures: PackedStringArray = []
var checks := 0
## Why the server refused orders.
var refusals: PackedStringArray = []


func _initialize() -> void:
	OS.add_logger(errors)
	await process_frame
	game = root.get_node_or_null("Game")
	if game == null or not game.has_method("start_solo"):
		_fail("GameClient is missing: run scripts/build.sh, then godot --headless --path game --import")
		_finish()
		return
	_forget()
	main = (load("res://scenes/main.tscn") as PackedScene).instantiate()
	root.add_child(main)
	await _title()
	await _world()
	if main != null:
		main.queue_free()
	game.leave()
	await _frames(3)
	_forget()
	_finish()


func _title() -> void:
	await _frames(3)
	var menu: Node = main._menu
	if menu == null:
		_fail("there is no title screen")
		return
	for b: Button in menu._column.get_children():
		if b.text in ["Continue", "Quit"]:
			continue
		b.pressed.emit()
		await _frames(3)
		_check(menu._win != null, "%s opens a window" % b.text)
		menu.close_window()


func _world() -> void:
	main._start_solo(SAVE, {"seed": 7, "size": 128, "ai_civs": 2, "raiders": false, "open": false})
	if not await _until(func() -> bool: return main._hud != null and not game.my_buildings("town_center").is_empty()):
		_fail("the interface of the game never appeared")
		return
	await _frames(10)
	var hud: Node = main._hud
	for id: String in hud.PANELS:
		hud.toggle_panel(id)
		await _frames(5)
		_check(hud._panel_id == id and hud._windows.size() == 1, "the %s panel opens" % id)
		hud.toggle_panel(id)
		await _frames(2)
		_check(hud._windows.is_empty(), "the %s panel closes" % id)
	for id: String in hud._build.CATEGORIES:
		hud._build.open(id)
		await _frames(3)
		_check(hud._build.open_category == id and not hud._build._cards.is_empty(), "the build bar shows %s" % id)
	hud._build.open("")
	for what: Array in [
		["buildings", hud.view.select_building, game.my_buildings("town_center")[0]],
		["units", hud.view.select_units, game.my_units("")],
	]:
		(what[1] as Callable).call(what[2])
		await _frames(5)
		_check(hud._selection.has_selection(), "%s can be selected" % what[0])
	hud.view.clear_selection()
	await _habits(hud)
	await _research(hud)
	await _laws(hud)
	hud._players.open()
	hud._overlays.visible = true
	await _frames(3)
	hud.open_menu()
	await _frames(3)
	_check(not hud._windows.is_empty(), "the pause menu opens")
	hud._close_all()
	await _frames(2)
	main._leave()
	await _frames(3)
	_check(main._hud == null and main._menu != null, "leaving goes back to the title screen")


	var latest: Dictionary = main._menu._saves[0]
	_check(latest.name == SAVE, "the world just left can be continued")
	main._menu._open(load("res://ui/menu/load_game.gd").new(main._menu))
	game.delete_save(SAVE)
	main._menu.close_window()
	_check(not main._menu._saves.has(latest), "a deleted world cannot be continued")


## Things that players do by accident, or in an unusual order.
func _habits(hud: Node) -> void:
	hud._open_chat()
	_check(hud._chat.is_open, "chat opens")
	hud.toggle_panel("tech")
	await _frames(2)
	_check(not hud._chat.is_open, "a panel ends the chat, which would swallow every hotkey")
	hud._open_chat()
	await _frames(2)
	_check(hud._windows.is_empty() and hud._chat._input.has_focus(), "opening the chat closes the panel over it")
	hud._chat.close()

	for id: String in ["road", "wall", "demolish"]:
		hud._build.tool(id)
		_check(hud._mode == id, "the %s tool is taken up" % id)
		hud._build.tool(id)
		_check(hud._mode == "", "the %s tool is put away" % id)

	var end: Control = load("res://ui/menu/notice_win.gd").new("The end", "", [] as Array[Array])
	hud.open_window(end)
	hud._back()
	hud.toggle_panel("realm")
	hud.open_menu()
	_check(hud._windows == [end], "a notice stays until it is answered")
	end.close()

	hud._group_keys[1] = game.my_units("")
	_check(hud._group_lives(1), "a group with somebody in it keeps its key")
	hud._group_keys[1] = PackedInt32Array([-5])
	_check(not hud._group_lives(1), "a lost group gives its key back")

	# The key right of A pans, whatever is printed on it.
	var s := InputEventKey.new()
	s.physical_keycode = KEY_S
	s.keycode = KEY_O
	s.pressed = true
	hud._unhandled_key_input(s)
	_check(not hud._overlays.visible, "camera keys are not hotkeys on other layouts")
	var ui: Node = root.get_node("Ui")
	_check(ui.keyed("Realm ({panel_realm})") == "Realm (R)", "hotkeys are named")

	var settings: Node = root.get_node("Settings")
	var scale: float = settings._values["ui_scale"]
	settings._values["ui_scale"] = 1.5
	var bar: Control = load("res://ui/hud/top_bar.gd").new(hud)
	hud._root.add_child(bar)
	_check(bar._crest.visible == (ui.screen().x >= 1000.0), "the top bar fits from the start")
	bar.queue_free()
	settings._values["ui_scale"] = scale

	var panel: Control = load("res://ui/panels/diplomacy_panel.gd").new(hud)
	var partner := {"id": 1, "trade_pact": true}
	var flow: Control = panel._actions(partner, "neutral")
	var texts := flow.get_children().map(func(b: Button) -> String: return b.text)
	_check(texts.has("End trade pact") and texts.has("Declare war"), "a trade pact alone can be ended")
	flow.free()
	panel.free()


func _research(hud: Node) -> void:
	game.command_failed.connect(func(_seq: int, _name: String, reason: String) -> void: refusals.append(reason))
	hud.toggle_panel("tech")
	var panel: Node = hud._windows[0]
	panel._choose("agriculture")
	await _until(func() -> bool: return root.get_node("Db").own().researching == "agriculture")
	panel._choose("animal_husbandry")
	await _until(func() -> bool: return ",".join(root.get_node("Db").own().research_queue) == "animal_husbandry")
	panel._choose("archery")
	await _until(func() -> bool: return root.get_node("Db").own().researching == "archery")
	_check(await _until(func() -> bool: return ",".join(root.get_node("Db").own().research_queue) == "agriculture,animal_husbandry"),
		"what a planned technology needs stays in the plan")
	_check(refusals.is_empty(), "the server accepts the plan: %s" % ", ".join(refusals))
	_check(panel.without(["agriculture", "animal_husbandry", "pottery"], "agriculture") == ["pottery"],
		"taking a technology off the plan takes what builds on it too")
	hud.toggle_panel("tech")


func _laws(hud: Node) -> void:
	game.command("set_policy", {"slot": 0, "policy": "open_granaries"})
	await _until(func() -> bool: return Array(root.get_node("Db").own().policies).has("open_granaries"))
	hud.toggle_panel("realm")
	var panel: Node = hud._windows[0]
	panel._open("laws")
	await _frames(2)
	var cards := panel.find_children("*", "Button", true, false).filter(
		func(b: Button) -> bool: return b.toggle_mode and b.get_parent() is GridContainer)
	var passed := func(b: Button) -> bool: return b.button_pressed
	_check(cards.filter(passed).size() == 1, "the passed law is marked")
	var other: Button = cards.filter(func(b: Button) -> bool: return not b.button_pressed and not b.disabled)[0]
	other.button_pressed = true
	other.pressed.emit()
	await _frames(2)
	_check(cards.filter(passed).size() == 1, "a refused law is not marked")
	hud.toggle_panel("realm")


func _forget() -> void:
	if game.list_saves().any(func(s: Dictionary) -> bool: return s.name == SAVE):
		game.delete_save(SAVE)


func _frames(n: int) -> void:
	for i in n:
		await process_frame


## Checks about the realm read `Db.own()`, the copy the panels show, which lags `Game.own()` by up to one update.
func _until(done: Callable) -> bool:
	var deadline := Time.get_ticks_msec() + TIMEOUT_MS
	while not done.call():
		if Time.get_ticks_msec() > deadline:
			return false
		await process_frame
	return true


func _check(ok: bool, what: String) -> void:
	checks += 1
	if not ok:
		_fail(what)


func _fail(what: String) -> void:
	failures.append(what)
	printerr("FAILED: ", what)


func _finish() -> void:
	OS.remove_logger(errors)
	var broken := errors.found()
	print("ui: %d checks, %d failures, %d script errors" % [checks, failures.size(), broken.size()])
	for e in broken:
		printerr("  ", e)
	quit(0 if failures.is_empty() and broken.is_empty() else 1)
