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
	await _late(hud)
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
	for q: String in ["low", "medium", "high"]:
		settings.put("quality", q)
		await _frames(3)
	settings.put("show_fps", true)
	settings.put("max_fps", 60)
	await _frames(2)
	_check(settings._meter != null and Engine.max_fps == 60, "the frame rate can be limited and shown")
	settings.put("show_fps", false)
	settings.put("max_fps", 0)
	_check(settings._meter == null and Engine.max_fps == 0, "and not")

	await _ships(hud)

	var panel: Control = load("res://ui/panels/diplomacy_panel.gd").new(hud)
	var partner := {"id": 1, "trade_pact": true}
	var flow: Control = panel._actions(partner, "neutral")
	var texts := flow.get_children().map(func(b: Button) -> String: return b.text)
	_check(texts.has("End trade pact") and texts.has("Declare war"), "a trade pact alone can be ended")
	flow.free()
	panel.free()


## Nobody owns a ship this early, so the parts that show them are given some.
func _ships(hud: Node) -> void:
	var orders: Control = load("res://ui/hud/ship_orders.gd").new(hud)
	hud._root.add_child(orders)
	var units: Array[Dictionary] = [
		{"id": 1, "kind": "transport_cog", "cargo": [{"id": 2, "kind": "spearman", "hp": 0.5}]},
		{"id": 3, "kind": "frigate", "cargo": []},
	]
	orders.show_units(units)
	_check(orders.visible and orders._land.visible and orders._list.get_child_count() == 1, "passengers are listed")
	_check(orders._aboard.text == "Aboard: 1 of 6 squads", "room aboard is counted: %s" % orders._aboard.text)
	orders._land.pressed.emit()
	_check(hud._mode == "target:disembark", "landing asks where")
	hud.view.cancel_mode()
	_check(hud.view.route_start(-5, -5) == -1, "nobody can trade with nothing")
	units = [{"id": 4, "kind": "militia", "cargo": []}]
	orders.show_units(units)
	_check(not orders._land.visible and orders._list.get_child_count() == 0, "squads ashore have nobody to land")
	orders.queue_free()

	hud.toggle_panel("market")
	await _frames(2)
	var own: Dictionary = root.get_node("Db").own().duplicate()
	own["routes"] = [{"id": 1, "caravan": 9, "from": 1, "to": 2, "label": "Here to There", "gold_per_minute": 7.0, "by_sea": true}]
	hud._windows[0]._refresh_routes(own)
	_check(hud._windows[0]._gains.has(1), "the market lists sea routes")
	hud.toggle_panel("market")
	await _frames(2)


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


## Everything that changes by itself leaves the cards where they are: a card replaced under the mouse swallows the click.
func _steady_towns(hud: Node, town: int) -> void:
	var page: Node = hud._windows[0]._page.get_child(0)
	var card: Button = page._projects[3].button
	var list: ScrollContainer = page._lists[1]
	list.scroll_vertical = 40
	var t: Dictionary = root.get_node("Db").own().life.towns[0]
	for i in 5:
		t.weight = i
		t.renown = 10.0 * i
		t.work = null if i % 2 == 0 else {"id": "new_ballad", "progress": 0.1 * i}
		page.refresh()
		await _frames(2)
	_check(is_instance_valid(card) and page._projects[3].button == card, "project cards outlive changes of stock and work")
	_check(list == page._lists[1] and list.scroll_vertical == 40, "the list of works stays where it was scrolled to")
	t.done = ["root_cellar"]
	page.refresh()
	await _frames(4)
	_check(page._lists[1].scroll_vertical == 40, "and also when a project is done")
	for p: Dictionary in page._projects + page._focuses:
		var b: Button = p.button
		var need: float = (b.get_child(0) as Control).get_combined_minimum_size().y
		_check(b.size.y >= need + 15.0, "%s fits on its card" % p.id)
	# Losing a name takes two clicks.
	t.renown = 30.0
	t.focus = "arts"
	page._pick_focus("trade")
	_check(page._armed == "trade" and root.get_node("Db").own().life.towns[0].town == town, "a town asks before it forgets its name")
	page._armed = ""


func _steady_court(hud: Node, life: Dictionary) -> void:
	var popups: Node = hud._popups
	life.seats = 3
	life.governors[0].plea.ticks_left = 900
	popups.refresh()
	_check(popups._plea_first and popups._court.text.contains("Nan"), "the plea that runs out first is shown first")
	life.governors[0].plea.ticks_left = 1500
	popups.refresh()
	_check(popups._court.text.begins_with("Three"), "strangers at the gate who leave sooner come first")
	life.seats = 1
	popups.refresh()
	_check(popups._plea_first, "nobody is announced for whom there is no chair")
	hud.open_realm("court")
	await _frames(3)
	var page: Node = hud._windows[0]._page.get_child(0)
	var card: Dictionary = page._cards[0]
	card.post.show_popup()
	for i in 6:
		life.governors[0].progress = 0.15 * i
		life.governors[0].loyalty = 10 * i
		page.refresh()
	_check(page._cards[0].box == card.box and card.post.get_popup().visible, "a list of towns stays open while its governor learns")
	card.post.get_popup().hide()


## Towns, governors, the saga and the chronicle.
func _late(hud: Node) -> void:
	var own := func() -> Dictionary: return root.get_node("Db").own().life
	_check(await _until(func() -> bool: return not own.call().towns.is_empty()), "the town hall has a page of its own")
	var town: int = own.call().towns[0].town
	for tab: String in ["towns", "court"]:
		hud.open_realm(tab)
		await _frames(4)
		_check(hud._panel_id == "realm" and hud._windows[0]._first == tab, "the realm opens at its %s" % tab)
	game.command("set_focus", {"town": town, "focus": "arts"})
	_check(await _until(func() -> bool: return own.call().towns[0].focus == "arts"), "a town gets a focus")
	game.command("start_project", {"town": town, "project": "village_green"})
	_check(await _until(func() -> bool: return own.call().towns[0].work != null), "the hall gets to work")
	# From here on some of the news is made up. While the world stands still, none from the server replaces it.
	game.set_speed(0)
	await _until(func() -> bool: return int(game.world().speed) == 0)
	await create_timer(0.5).timeout
	hud.open_realm("towns")
	await _frames(4)
	await _steady_towns(hud, town)
	hud.toggle_panel("realm")
	hud.view.select_building(town)
	await _frames(4)
	_check(hud._selection._building._hall.visible, "the card of a town hall shows its focus")
	hud.view.clear_selection()
	hud.toggle_panel("chronicle")
	for page: String in ["realms", "legacy", "story"]:
		hud._windows[0].open_page(page)
		await _frames(4)
		_check(hud._windows[0]._tabs.selected == page, "the chronicle opens at its %s" % page)
	hud.toggle_panel("chronicle")

	# What takes hours to come about is shown with made-up news.
	var db: Node = root.get_node("Db")
	var face := {"id": 0, "name": "Nan Copperpot", "face": 3, "trait": "dandy", "quirk": "Bows to cats.", "level": 2, "progress": 0.5, "town": town,
		"loyalty": 60, "plea": {"plea": "roof", "ticks_left": 900}, "days_served": 4, "local": ["+8% culture"], "realm": ["+4 happiness"]}
	var life: Dictionary = own.call()
	life.governors = [face]
	life.candidates = [face, face, face]
	life.candidates_ticks = 1200
	var windows: Array[Control] = [load("res://ui/life/governor_win.gd").new()]
	for d: Dictionary in db.list("dilemmas"):
		windows.append(load("res://ui/hud/dilemma_win.gd").new(d.id))
		_check(root.get_node("Ui").sprite("ui", "dilemma/" + d.id) != null, "%s has a picture" % d.id)
	for w in windows:
		hud.open_window(w)
		_check(w.body.get_child_count() > 0, "%s has something to show" % w.title)
		w.close()
	await _steady_court(hud, life)
	hud._close_all()
	for i in 24:
		_check(root.get_node("Ui").sprite("ui", "portrait/governor_%d" % i) != null, "governor %d has a face" % i)
	await _frames(2)

	var me: int = game.my_civ()
	var curve := PackedFloat32Array([10, 40, 90, 200])
	var book := {"era": 2, "past": [{"era": 1, "winner": me, "winner_name": "Us", "ended": 4800}], "every": 1200,
		"lines": [{"civ": me, "skip": 0, "score": curve, "population": curve}],
		"events": [{"tick": 100, "civ": me, "kind": "founded", "text": "We began."}, {"tick": 3000, "civ": me, "kind": "age", "text": "Us entered the Bronze Age."},
			{"tick": 4800, "civ": me, "kind": "era", "text": "The first era closes."}]}
	var ending: Control = load("res://ui/life/ending_win.gd").new(hud)
	ending.book = book
	hud.open_window(ending)
	await _frames(4)
	_check(ending._graph != null and ending.body.get_child_count() == 3, "the end of an era is told")
	ending.close()
	await _frames(2)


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
