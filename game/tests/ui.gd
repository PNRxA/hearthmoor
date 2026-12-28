extends SceneTree
## Walks through the real interface, from the title screen into a world, and opens every window on the way.
## Fails on any script error, which Godot itself only prints.
## Run: godot --headless --path game --script res://tests/ui.gd
## With `-- --language=en-XA` everything is said in the made-up language with accents and longer words. Then what counts is that every
## window opens, nothing is cut off, and no plain English is left. Checks of the wording itself are for English. A real language
## works as well, and then only its layout is looked at.

const SAVE := "Interface Test"
const LESSON := "Interface Lesson"
const TRIAL := "Interface Trial"
## A Lilypad server at a port of this computer where there is none.
const NOWHERE := "127.0.0.1:1/nz5bzxjjwc3y7uj26tcvtd7p6txsvfywny6kn4xe7p6m3acqlpyq"
const TIMEOUT_MS := 60_000
## These are called so everywhere.
const BRANDS := "Hearthmoor Perpetua Quill English Rust Tokio godot gdext Jersey Jacquard Xbox PlayStation Nintendo Steam Deck Ruler rust play example org Search Fusion Pixel Hills Something happens"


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
## What these files of the player held before, which the tests write to.
var notes: Dictionary = {}
## Why the server refused orders.
var refusals: PackedStringArray = []
## The language of this run, or empty for English.
var strange := ""
## The names that whoever runs this has given: to themselves, to worlds and to servers.
var own: PackedStringArray = []
## What has been looked at for plain English already.
var read: Dictionary = {}
## Lines without any accent, and where they were seen.
var plain: Dictionary = {}
var latin := RegEx.create_from_string("\\[[^\\]]*\\]|[A-Za-z]{3,}")
var accents := RegEx.create_from_string("[\u00c0-\u024f]")
var far_east := RegEx.create_from_string("[\u3000-\u30ff\u4e00-\u9fff]")
var names: Dictionary = {}
var tests := ""


func _initialize() -> void:
	OS.add_logger(errors)
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--language="):
			strange = arg.trim_prefix("--language=")
	await process_frame
	game = root.get_node_or_null("Game")
	if game == null or not game.has_method("start_solo"):
		_fail("GameClient is missing: run scripts/build.sh, then godot --headless --path game --import")
		_finish()
		return
	for path: String in ["user://records.cfg", "user://learn.cfg", "user://recovery.cfg"]:
		notes[path] = FileAccess.get_file_as_bytes(path) if FileAccess.file_exists(path) else PackedByteArray()
	# The workshop would ask about it.
	DirAccess.remove_absolute("user://recovery.cfg")
	_forget()
	# Never the real server, whatever the library was built with.
	OS.set_environment("LILYPAD_SERVER", NOWHERE)
	main = (load("res://scenes/main.tscn") as PackedScene).instantiate()
	# Whoever presses that by mistake would end this test, and it would look as if all was well.
	main._quit = func() -> void: _fail("something quits the game")
	var spoken: String = root.get_node("Settings").text("language")
	root.get_node("Settings").put("language", strange if not strange.is_empty() else "en")
	var template := "res://lang/hearthmoor.pot"
	if FileAccess.file_exists(template):
		_check(ClassDB.class_call_static("Words", "watch", FileAccess.get_file_as_string(template)), "the list of all texts can be read")
	root.add_child(main)
	await _title()
	await _joining()
	await _made_by_players()
	await _world()
	await _lesson()
	await _scenario()
	if main != null:
		main.queue_free()
	game.leave()
	await _frames(3)
	root.get_node("Settings").put("language", spoken)
	# It would do so in a moment, but there will be none.
	root.get_node("Settings")._save()
	for line: String in plain.keys():
		if _made_here(line):
			plain.erase(line)
	_layout(plain.is_empty(), "%d texts are plain English: %s" % [plain.size(), plain])
	var unknown := PackedStringArray()
	for text: String in ClassDB.class_call_static("Words", "strangers"):
		# What this test makes up is nobody's work.
		if not _made_here(text.get_slice(": ", text.get_slice_count(": ") - 1)):
			unknown.append(text)
	_layout(unknown.is_empty(), "%d texts are shown that translators never see: %s" % [unknown.size(), " | ".join(unknown.slice(0, 20))])
	_forget()
	for path: String in notes:
		if (notes[path] as PackedByteArray).is_empty():
			DirAccess.remove_absolute(path)
		else:
			FileAccess.open(path, FileAccess.WRITE).store_buffer(notes[path] as PackedByteArray)
	_finish()


func _title() -> void:
	await _frames(3)
	var menu: Node = main._menu
	if menu == null:
		_fail("there is no title screen")
		return
	for b: Button in menu._column.get_children():
		if b.text in [_said("Continue"), _said("Quit")]:
			continue
		b.pressed.emit()
		await _frames(3)
		_check(menu._win != null, "%s opens a window" % b.text)
		menu.close_window()


## The Workshop and its editors at every size of the letters, on a wide screen and a small one.
func _made_by_players() -> void:
	var settings: Node = root.get_node("Settings")
	var was := root.size
	var mine: Array = [settings.num("ui_scale"), settings.num("text_size")]
	for screen: Vector2i in [Vector2i(1280, 720), Vector2i(1024, 768), Vector2i(960, 540)]:
		root.size = screen
		for sizes: Array in [[1.0, 1.0], [1.0, 1.25], [1.0, 1.5], [1.5, 1.0], [1.5, 1.5]] if screen.x > 1000 else [[1.25, 1.0], [1.5, 1.0]]:
			settings.put("ui_scale", sizes[0])
			settings.put("text_size", sizes[1])
			await _frames(5)
			var at := " on %s at %d%%, letters %d%%" % [screen, roundi(float(sizes[0]) * 100.0), roundi(float(sizes[1]) * 100.0)]
			await _workshop(at)
			await _map_editor(at)
			await _joining(at)
	settings.put("ui_scale", mine[0])
	settings.put("text_size", mine[1])
	root.size = was
	await _frames(5)
	await _contests()
	await _strangers()


## What is counted decides which numbers make sense, and what it is called.
func _contests() -> void:
	var trials: GDScript = load("res://ui/trial/trials.gd")
	main._menu.open_workshop("scenario")
	main._menu._win.write("")
	await _frames(3)
	var win: Control = root.get_node("Pad").nav.scope()
	var table: GDScript = win.get_script()
	for kind: String in ["race", "at_the_bell"]:
		table.form.contest = {"counts": "people", "kind": kind, "goal": 60, "minutes": [60, 45, 30]}
		if kind != "race":
			table.form.contest = {"counts": "people", "kind": kind, "marks": [30, 50, 80], "minutes": 30}
		for c: Array in table.COUNTS:
			if c[0] == "rank" and kind == "race":
				continue
			win._tabs.select("goal")
			win._turn("goal")
			await _frames(1)
			var list: OptionButton = win._sheet.find_children("*", "OptionButton", true, false)[0]
			for i in list.item_count:
				if list.get_item_text(i) == c[1]:
					list.select(i)
					list.item_selected.emit(i)
			await _frames(2)
			_check(table.form.contest.counts == c[0] and table._too_easy() == 0, "%s, %s: not won on the first day: %s" % [kind, c[0], table.form.contest])
			win._check()
			_check(win._problems.is_empty(), "%s, %s can be played: %s" % [kind, c[0], win._problems])
	table.form.contest = {"counts": "stock", "of": "gold", "kind": "race", "goal": 60, "minutes": [60, 45, 30]}
	_check(table._too_easy() == 80, "a goal that is met on the first day is pointed out")
	win._turn("goal")
	await _frames(2)
	_whole(win, "scenario editor, a goal too low")
	table.form.contest = {"counts": "rank", "kind": "at_the_bell", "minutes": 30, "marks": [20, 10, 5]}
	win._turn("goal")
	await _frames(2)
	win._check()
	_check(win._problems.size() == 1 and str(trials.mark(trials.from_file(table.form), 0)).contains("20"), "there is no twentieth place: %s" % [win._problems])
	table.saved = true
	main._menu.close_window()
	# The best result with a building of a mod is found again, so the file and the world have to agree on its name.
	var f := {"format": 1, "name": "Bakers", "mods": ["ferry_tales"], "contest": {"counts": "buildings", "of": "ferry_tales.ferry_bakery", "kind": "race",
		"goal": 3, "minutes": [60, 45, 30]}}
	var card: Dictionary = trials.from_file(f)
	_check(str(ClassDB.class_call_static("Workshop", "lay_out_scenario", f)).is_empty(), "the bakers can be tried out")
	main._start_solo("", {"draft": true, "draft_scenario": true, "new": true})
	if await _until(func() -> bool: return main._hud != null and root.get_node("Db").own().get("trial") is Dictionary):
		var world: Dictionary = trials.def(trials.ADDED)
		_check(world.of == card.of and trials._slot(world) == trials._slot(card), "a building of a mod has one name: %s and %s" % [world.of, card.of])
	else:
		_fail("the bakers never began")
	main._bench = ""
	main._leave()
	await _frames(5)


## One file that makes no sense costs nobody the others, and nothing disappears without a word.
func _strangers() -> void:
	var trials: GDScript = load("res://ui/trial/trials.gd")
	var cards: GDScript = load("res://ui/trial/scenario_win.gd")
	var shop_of := func(what: String, args: Array) -> Variant:
		return ClassDB.class_call_static.callv(["Workshop", what] + args)
	var dir := "user://workshop/scenarios"
	DirAccess.make_dir_recursive_absolute(dir)
	var head := "format = 1\nname = \"%s\"\n"
	var bad: Array[String] = ["contest = \"people\"\n", "endings = 4\nworld = []\n", "[contest]\nmarks = [\"a\", {}, 3]\nminutes = \"x\"\n", "[contest]\ncounts = \"rank\"\nmarks = [90, 0, -4]\n"]
	for i in bad.size():
		var file := FileAccess.open("%s/bad_%d.toml" % [dir, i], FileAccess.WRITE)
		file.store_string(head % "Bad" + bad[i])
		file.close()
		var card: Dictionary = trials.from_file(shop_of.call("scenario", ["bad_%d" % i]))
		_check(card.name == "Bad" and (card.marks as PackedInt32Array).size() == 3, "a file that makes no sense can be looked at: %s" % bad[i].left(20))
		for medal in 3:
			trials.mark(card, medal)
	var bay: String = shop_of.call("duplicate", ["map", "four_rivers"]).id
	var good := FileAccess.open("%s/regatta.toml" % dir, FileAccess.WRITE)
	good.store_string(head % "Regatta" + "map = \"%s\"\n" % bay)
	good.close()
	main._menu._open(cards.new(main._menu))
	await _frames(3)
	var made: Array = main._menu._win._cards.keys().filter(func(k: String) -> bool: return k.begins_with(cards.MADE))
	_check(made.has(cards.MADE + "regatta") and made.has(cards.MADE + "lamplighters") and not made.any(func(k: String) -> bool: return k.contains("bad")),
		"only what can be played has a card: %s" % [made])
	main._menu.close_window()
	# Deleting its map says which scenario would be left without one.
	main._menu.open_workshop("map")
	var shop: Control = main._menu._win
	shop._choose(bay)
	shop._delete()
	await _frames(3)
	var ask: Control = root.get_node("Pad").nav.scope()
	var said := " ".join(ask.find_children("*", "Label", true, false).map(func(l: Label) -> String: return l.text))
	_check(ask != shop and said.contains("The scenario \"Regatta\" is played on it"), "deleting a map names who needs it: %s" % said)
	_whole(ask, "deleting a map that is needed")
	ask.close()
	main._menu.close_window()
	# What was shared before is not replaced by something else.
	var one: Dictionary = shop_of.call("export", ["map", bay, ""])
	var before := FileAccess.get_file_as_bytes(one.path)
	_check(shop_of.call("export", ["map", bay, ""]).path == one.path, "the same thing is shared under the same name")
	shop_of.call("rename", ["map", bay, "[Other] Bay"])
	var two: Dictionary = shop_of.call("export", ["map", bay, ""])
	_check(two.error == "" and two.path != one.path and FileAccess.get_file_as_bytes(one.path) == before, "something else gets another name: %s" % two)
	_check(shop_of.call("entry", ["map", bay]).name == "(Other) Bay", "a name with brackets does not spoil the file")
	for path: String in [one.path, two.path]:
		DirAccess.remove_absolute(path)
	shop_of.call("delete", ["map", bay])
	for id: String in ["regatta", "bad_0", "bad_1", "bad_2", "bad_3"]:
		shop_of.call("delete", ["scenario", id])


func _workshop(at: String) -> void:
	var menu: Node = main._menu
	menu.open_workshop("map")
	await _frames(4)
	var shop: Control = menu._win
	for kind: String in ["map", "scenario", "mod"]:
		shop._tabs.select(kind)
		shop._turn(kind)
		await _frames(4)
		_whole(shop, "workshop, " + kind + at)
	var over := func(what: String) -> void:
		await _frames(4)
		var win: Control = root.get_node("Pad").nav.scope()
		_check(win != shop, what + " opens" + at)
		_whole(win, what + at)
		win.close()
		await _frames(2)
	shop._new_map()
	await _frames(4)
	var fresh: Control = root.get_node("Pad").nav.scope()
	fresh._land.select("")
	fresh._w = 64
	fresh._h = 96
	fresh._refresh()
	fresh._land.select("continent")
	fresh._land.picked.emit("continent")
	_check(fresh._w == 128 and fresh._h == 128 and fresh._wide.minus.disabled, "land made by chance is as large as the window says" + at)
	await over.call("new map")
	shop._open_offers()
	await over.call("take in a file")
	shop._rename()
	await over.call("rename")
	shop._delete()
	await over.call("delete")
	shop.write("lamplighters")
	await _frames(4)
	var win: Control = root.get_node("Pad").nav.scope()
	var table: GDScript = win.get_script()
	# Everything there is a word for, all at once.
	var words: GDScript = load("res://ui/workshop/vocab.gd")
	var full := {"when": {}, "then": {}, "text": "Something happens. ".repeat(12).strip_edges(), "bad_news": true}
	for w: Array in words.TRIGGERS:
		full.when[w[0]] = words.fresh(w)
	for w: Array in words.OUTCOMES:
		if words.fresh(w) != null:
			full.then[w[0]] = words.fresh(w)
	full.then.chance.otherwise = {"gives": {"gold": 10}, "raiders": 1}
	table.form.happening.push_front(full)
	table.form.erase("name")
	win._check()
	for page: Array in table.PAGES:
		win._tabs.select(page[0])
		win._turn(page[0])
		await _frames(4)
		_whole(win, "scenario editor, " + str(page[0]) + at)
	_check(win._problems.size() == 1 and str(win._problems[0].field) == "name", "every word makes sense, only the name is missing: %s" % [win._problems])
	win._tabs.select("goal")
	table.form.contest = {"counts": "buildings", "of": "watchtower", "kind": "race", "goal": 5, "minutes": [60, 45, 30]}
	win._turn("goal")
	await _frames(4)
	_whole(win, "scenario editor, a race" + at)
	win._open_event(0)
	await over.call("an event")
	win._open_realm(0)
	await over.call("a realm")
	table.saved = true
	menu.close_window()
	await _frames(3)


func _map_editor(at: String) -> void:
	_check(str(ClassDB.class_call_static("Workshop", "open_map", "lantern_isles")).is_empty(), "the map opens")
	main._menu.edit_map.emit()
	await _frames(12)
	var ed: Node = main._editor
	_check(ed != null, "the map editor opens" + at)
	if ed == null:
		return
	ed._checks_open = true
	ed.layout()
	for tool: Array in ed.tools.TOOLS:
		ed.tools.choose(tool[0])
		await _frames(3)
		_whole(ed.tools, "tools, " + str(tool[0]) + at)
	for part: Control in [ed._bar, ed._checks, ed._info, ed.small]:
		if part.visible:
			_whole(part, "map editor, %s" % part.name + at)
	for b: Button in ed._bar.find_children("*", "Button", true, false):
		_check(not b.text.is_empty() or not b.accessibility_name.is_empty(), "every button above the map has a name" + at)
	var tools: Rect2 = ed.tools.get_global_rect()
	_check(not tools.intersects(ed._checks.get_global_rect()) and not tools.intersects(ed._bar.get_global_rect()), "nothing lies over the tools" + at)
	for open: Callable in [ed.open_menu, ed.describe, ed.scramble, func() -> void: ed._open(load("res://ui/workshop/editor_help.gd").new())]:
		open.call()
		await _frames(4)
		var win: Control = ed._windows.back()
		_whole(win, "map editor, %s" % win.get_script().get_global_name() + at)
		win.close()
		await _frames(2)
	ed.leave_requested.emit()
	await _frames(5)
	main._menu.close_window()
	await _frames(2)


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
		var tray: ScrollContainer = hud._build._scroll
		_layout(tray.vertical_scroll_mode == ScrollContainer.SCROLL_MODE_AUTO or hud._build._flow.size.y <= tray.size.y + 1.0,
			"all of %s is in sight: %d of %d" % [id, tray.size.y, hud._build._flow.size.y])
		for kind: String in hud._build._cards:
			var card: Button = hud._build._cards[kind]
			var why: Label = card.get_meta("why")
			if not why.is_visible_in_tree():
				continue
			_check(not why.text.contains("Needs"), "the padlock says that something is needed: %s" % why.text)
			_check(card.accessibility_description.begins_with(game.building_locked_reason(kind)), "a voice says why: %s" % card.accessibility_description)
			await _frames(1)
			var wide := why.get_theme_font("font").get_string_size(why.text, HORIZONTAL_ALIGNMENT_LEFT, -1, why.get_theme_font_size("font_size")).x
			if not game.building_missing_tech(kind).is_empty():
				_layout(wide <= why.size.x + 1.0, "%s: %s has room on the card: %d of %d" % [kind, why.text, wide, why.size.x])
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
	await _music(hud)
	_surroundings(hud)
	_recordings(hud)
	await _research(hud)
	await _laws(hud)
	await _late(hud)
	await _folk(hud)
	# Most of what these show is made up. It stays until the end, so the large letters are tried on a faith and agents as well.
	await _hold(true)
	await _belief(hud)
	await _wild(hud)
	await _heroes(hud)
	await _another_language()
	await _letters()
	await _hold(false)
	await _hosting()
	hud = main._hud
	hud._players.open()
	hud._overlays.visible = true
	await _frames(3)
	hud.open_menu()
	await _frames(3)
	_check(not hud._windows.is_empty(), "the pause menu opens")
	hud._close_all()
	await _frames(2)
	await _afresh()
	main._leave()
	await _frames(3)
	_check(main._hud == null and main._menu != null, "leaving goes back to the title screen")


	var latest: Dictionary = main._menu._saves[0]
	_check(latest.name == SAVE, "the world just left can be continued")
	main._menu._open(load("res://ui/menu/load_game.gd").new(main._menu))
	game.delete_save(SAVE)
	main._menu.close_window()
	_check(not main._menu._saves.has(latest), "a deleted world cannot be continued")


## The windows for joining and for opening a world, with online play and without. Every text fits.
func _joining(at := "") -> void:
	var settings: Node = root.get_node("Settings")
	settings.put("reduced_motion", true)
	# Not like the last time.
	settings.recent_servers.clear()
	settings.put("join_by", "")
	main._menu._open(load("res://ui/trial/scenario_win.gd").new(main._menu))
	await _frames(4)
	_whole(main._menu._win, "scenarios" + at)
	for server: String in [NOWHERE, "off", "not an address"]:
		OS.set_environment("LILYPAD_SERVER", server)
		var ready := server == NOWHERE
		_check(str(game.online_trouble()).is_empty() == ready, "online play is %s with '%s'" % ["ready" if ready else "not set up", server])
		main._menu.open_join()
		await _frames(4)
		var win: Control = main._menu._win
		_check(win._tabs.selected == ("code" if ready else "address") and win._tabs.button("code").disabled != ready, "joining with a code" + at)
		_whole(win, "join game" + at)
		if ready:
			# As it is behind the news about connecting, with a host who hides everybody.
			win.set_process(false)
			win._hidden.text = _said("This host hides everyone's IP address.")
			win._hidden.visible = true
			await _frames(2)
			_whole(win, "join game, hidden" + at)
			win.set_process(true)
			await _frames(2)
			_check(not win._hidden.visible and not win._hide.disabled, "without such a host the choice is ours" + at)
		if ready:
			win._tabs._pick("address")
			await _frames(3)
			_whole(win, "join game by address" + at)
		for path: String in ["new_game", "load_game"]:
			main._menu._open(load("res://ui/menu/%s.gd" % path).new(main._menu))
			await _frames(3)
			win = main._menu._win
			var online: Control = win._online
			_check(online._box.disabled != ready, "hosting from %s" % path + at)
			_whole(win, path + at)
			_check(_says(win, "IP address").is_empty(), "nothing about addresses before anybody wants to host" + at)
			if ready:
				online._box.button_pressed = true
				await _frames(4)
				_check(_says(win, "IP address").size() == 2 and _says(win, "UPnP").size() == 1, "%s tells what hosting gives away, with a way out" % path + at)
				_whole(win, "%s, online" % path + at)
				var hide: CheckBox = online.find_children("*", "CheckBox", true, false).back()
				_check(_says(win, _said("Your friends' addresses are hidden too.")).is_empty(), "nobody is hidden unasked" + at)
				hide.button_pressed = true
				await _frames(4)
				_check(_says(win, _said("Your friends' addresses are hidden too.")).size() == 1, "%s says whom the choice hides" % path + at)
				_whole(win, "%s, hidden" % path + at)
				hide.button_pressed = false
	OS.set_environment("LILYPAD_SERVER", NOWHERE)
	if at.is_empty():
		await _codes()
	main._menu.close_window()
	settings.put("reduced_motion", false)
	await _frames(2)


## Labels and boxes in this window that can be seen and say something about this.
func _says(win: Control, what: String) -> Array:
	return win.find_children("*", "", true, false).filter(func(c: Node) -> bool:
		return (c is Label or c is CheckBox) and c.is_visible_in_tree() and str(c.text).contains(what))


## What ends up in the fields for joining, and how the window remembers what it was used for.
func _codes() -> void:
	var settings: Node = root.get_node("Settings")
	settings.remember_server("7K3M-QX9D", "Rivers", true)
	settings.remember_server("play.example.org", "Hills")
	var asked: Array = []
	var by_code := func(code: String, _p: String) -> void: asked.append("code " + code)
	var by_address := func(address: String, _p: String) -> void: asked.append("address " + address)
	main._menu.join_code.disconnect(main._join_code)
	main._menu.join_server.disconnect(main._join_server)
	main._menu.join_code.connect(by_code)
	main._menu.join_server.connect(by_address)
	settings.put("join_by", "code")
	main._menu.open_join()
	await _frames(3)
	var win: Control = main._menu._win
	_check(win._tabs.selected == "code", "the window is as it was left, whatever was joined last")
	_check(win._code.text.is_empty() and _button(win, "Rivers  (7K3M-QX9D)") != null, "the field is empty, and the list has the old code")
	DisplayServer.clipboard_set("Come and play! The code is 7K3M-QX9E, see you.")
	win._code.insert_text_at_caret("Come and play! The code is 7K3M-QX9E, see you.")
	win._code.text_changed.emit(win._code.text)
	_check(win._code.text == "7K3M-QX9E", "a code is found in the message it came in: %s" % win._code.text)
	win._join()
	win._tabs._pick("address")
	for text: String in ["7k3m-qx9d", "Code: 7K3M-QX9D", "play.example.org", "game-host", "play.example.org:7777"]:
		win._address.text = text
		win._join()
	_check(asked == ["code 7K3M-QX9E", "code 7K3M-QX9D", "code 7K3M-QX9D", "address play.example.org", "address game-host", "address play.example.org:7777"],
		"a code is a code in either field: %s" % [asked])
	main._menu.open_join()
	await _frames(2)
	_check(main._menu._win._tabs.selected == "address", "and addresses come first after that")

	settings.put("hide_codes", true)
	settings.put("join_by", "code")
	main._menu.open_join("7K3M-QX9D", "moss")
	await _frames(3)
	win = main._menu._win
	_check(win._code.secret and win._code.text == "7K3M-QX9D" and win._password.text == "moss", "a code that is changed keeps its password")
	_check(_button(win, "Rivers") != null and _button(win, "Rivers  (7K3M-QX9D)") == null, "codes are covered for those who stream")
	settings.put("hide_codes", false)
	settings.put("join_by", "")
	settings.recent_servers.clear()
	main._menu.join_code.disconnect(by_code)
	main._menu.join_server.disconnect(by_address)
	main._menu.join_code.connect(main._join_code)
	main._menu.join_server.connect(main._join_server)

	# Nobody can have this code, so trying again is not offered.
	main._join_code("no code at all", "moss")
	await _frames(3)
	_check(main._notice != null and _button(main._notice, "Try again") == null and _button(main._notice, "Change the code") != null, "what cannot be a code can be changed")
	if main._notice != null:
		_button(main._notice, "Change the code").pressed.emit()
		await _frames(3)
		_check(main._menu._win._password.text == "moss", "and the password is still there")

	# Each has a choice of its own, and going back to a world does not ask again.
	main._menu.open_join()
	await _frames(3)
	win = main._menu._win
	_check(not win._hide.button_pressed, "nobody hides unasked")
	win._hide.button_pressed = true
	_check(settings.on("hide_ip_joining") and not settings.on("hide_ip_hosting"), "hiding from hosts says nothing about guests")
	main._join_code("no code at all", "")
	settings.put("hide_ip_joining", false)
	main._join_again()
	_check(main._hidden, "whoever has joined hidden comes back hidden")
	main._join_code("no code at all", "")
	_check(not main._hidden, "and the next world is another matter")
	await _frames(3)
	if main._notice != null:
		_button(main._notice, "Main menu").pressed.emit()
	await _frames(3)
	main._menu.open_join()
	await _frames(2)


func _button(win: Control, text: String) -> Button:
	for b: Button in win.find_children("*", "Button", true, false):
		if b.text in [text, _said(text)] and not b.is_queued_for_deletion():
			return b
	return null


## A fallen ruler who starts afresh finds the world as open or closed as they had made it since.
func _afresh() -> void:
	OS.set_environment("LILYPAD_SERVER", NOWHERE)
	for online: bool in [true, false]:
		if online:
			_check(str(game.host_online(true)).is_empty(), "the world goes online from the menu")
		else:
			game.stop_online()
		main._start_afresh()
		var began := Time.get_ticks_msec()
		while (main._hud == null or game.connect_state() != "playing") and Time.get_ticks_msec() - began < 60_000:
			await process_frame
		await create_timer(1.0).timeout
		_check(main._hud != null and (game.online().status != "off") == online, "a new start keeps it %s: %s" % ["online" if online else "offline", game.online().status])
	if main._hud != null:
		main._hud._close_all()


## Everything that the window about hosting can say, at every size of the letters.
func _hosting() -> void:
	var settings: Node = root.get_node("Settings")
	var was := root.size
	var mine: Array = [settings.num("ui_scale"), settings.num("text_size")]
	var guest := func(id: String, names: Array, route: String, ping: int) -> Dictionary:
		var players := names.map(func(n: String) -> Dictionary: return {"name": n, "realm": "" if n == "Cuthbert" else "Saint Bartholomew under the Hill"})
		return {"id": id, "players": players, "route": route, "ping_ms": ping, "gone": id == "d"}
	var guests: Array = [guest.call("a", ["Agnes"], "direct", 23), guest.call("b", ["Bartholomew the Third", "Cuthbert"], "relayed", 1234), guest.call("c", [], "direct", 0), guest.call("d", ["Dorothea", "Cuthbert"], "direct", 9)]
	var old := "The online server is too old to give out a new code."
	var gone := "The online server can't be reached at the moment."
	var bare := "The online server needs an update before it can hide IP addresses, so nobody can join yet. It works without that: stop hosting, leave \"Hide my IP address (slower)\" out and host again."
	# Windows would still be on their way to their places.
	settings.put("reduced_motion", true)
	for screen: Vector2i in [Vector2i(1280, 720), Vector2i(1024, 768), Vector2i(960, 540)]:
		root.size = screen
		for sizes: Array in [[1.0, 1.0], [1.0, 1.25], [1.0, 1.5], [1.5, 1.0], [1.5, 1.5]] if screen.x > 1000 else [[1.25, 1.0], [1.5, 1.0]]:
			settings.put("ui_scale", sizes[0])
			settings.put("text_size", sizes[1])
			await _frames(5)
			var at := " on %s at %d%%, letters %d%%" % [screen, roundi(float(sizes[0]) * 100.0), roundi(float(sizes[1]) * 100.0)]
			for server: String in [NOWHERE, "off"]:
				OS.set_environment("LILYPAD_SERVER", server)
				main._hud.open_menu()
				await _frames(4)
				_whole(main._hud._windows.back(), "menu" + at)
				main._hud._close_all()
				await _frames(2)
			OS.set_environment("LILYPAD_SERVER", NOWHERE)
			var win: Control = load("res://ui/hud/online_win.gd").new()
			var state := {"status": "off", "code": "", "reason": "", "open": false, "hidden": false, "guests": []}
			win.ask = func() -> Dictionary: return state
			main._hud.open_window(win)
			for s: Array in [["off", "", "", []], ["starting", "", "", []], ["online", "7K3M-QX9D", "", []], ["online", "7K3M-QX9D", "", guests],
					["retrying", "7K3M-QX9D", gone, guests], ["retrying", "", gone, []], ["retrying", "", bare, []], ["failed", "", old, []]]:
				state.merge({"status": s[0], "code": s[1], "reason": s[2], "open": s[0] != "off", "hidden": s[3].is_empty(), "guests": s[3]}, true)
				win._say(old if s[3].size() > 0 else "", s[3].size() > 0)
				win._refresh()
				await _frames(4)
				_whole(win, "hosting, %s" % s[0] + at)
				for b: Button in win.find_children("*", "Button", true, false):
					_check(not b.text.is_empty() or not b.accessibility_name.is_empty(), "every button has a name" + at)
			win.close()
			await _frames(2)
	await _covered()
	settings.put("reduced_motion", false)
	settings.put("ui_scale", mine[0])
	settings.put("text_size", mine[1])
	root.size = was
	await _frames(5)


## A code that nobody else should see, and what the window says over time.
func _covered() -> void:
	var settings: Node = root.get_node("Settings")
	var bob := {"id": "b", "players": [{"name": "Bob", "realm": "Thornwick"}], "route": "direct", "ping_ms": 9, "gone": false}
	var eve := {"id": "e", "players": [{"name": "Bob 2", "realm": ""}], "route": "direct", "ping_ms": 9, "gone": false}
	var state := {"status": "online", "code": "7K3M-QX9D", "reason": "", "open": true, "hidden": false, "guests": []}
	var open := func() -> Control:
		var w: Control = load("res://ui/hud/online_win.gd").new()
		w.ask = func() -> Dictionary: return state
		main._hud.open_window(w)
		return w
	var win: Control = open.call()
	await _frames(3)
	_check(win._code.text == "7K3M-QX9D" and win._privacy.text.contains("can find out each other's IP address"), "the code is there to be read, and so is what guests learn")
	var row: Control = win._rows["nobody"][0]
	win._refresh()
	await _frames(2)
	_check(is_instance_valid(row) and win._rows["nobody"][0] == row and row.text.begins_with("Nobody has come in yet."), "the row about nobody stays as it is")
	state.guests = [bob, eve]
	win._refresh()
	await _frames(2)
	_check(win._rows["b"][1].text == "Bob, ruler of Thornwick" and win._rows["e"][1].text == "Bob 2, at the door", "two of the same name can be told apart")
	bob.gone = true
	eve.gone = true
	win._refresh()
	_check(win._rows["b"][1].text == "Bob, ruler of Thornwick" and win._rows["e"][1].text == "Bob 2" and win._rows["b"][2].text.begins_with("Has left") and not win._rows["b"][3].disabled, "whoever has left is still there to be removed")
	win._removed({"removed": false, "trouble": "Nobody was removed."})
	_check(win._message.text == "Nobody was removed." and not win._shut.visible, "it is said if nobody was removed")
	win._removed({"removed": true, "trouble": "The code stays."})
	_check(win._message.text.contains("The code stays.") and win._message.text.contains("still the same") and win._shut.visible, "and if the code is the old one")
	win._removed({"removed": true, "trouble": ""})
	_check(not win._message.visible, "and nothing if all is well")
	state.guests = []
	win._refresh()
	await _frames(2)
	_check(win._rows["nobody"][0].text == "Nobody is here at the moment." and win._guests.get_child_count() == 1, "after they have gone it says so")
	win._cover.pressed.emit()
	var hidden := func(w: Control) -> bool:
		return _says(w, "7K3M").is_empty() and not str(w._code.accessibility_name).contains("7") and w._code.text.length() == 9
	_check(hidden.call(win), "the code can be covered: %s" % win._code.text)
	state.code = "7K3M-QX9E"
	win._refresh()
	_check(hidden.call(win), "and a new one is covered as well")
	win.close()
	win = open.call()
	await _frames(3)
	_check(hidden.call(win), "it stays covered in the next window")
	win._cover.pressed.emit()
	_check(win._code.text == "7K3M-QX9E", "until it is shown")
	win.close()
	settings.put("hide_codes", true)
	win = open.call()
	await _frames(3)
	_check(hidden.call(win), "with the setting it is covered from the start")
	win._cover.pressed.emit()
	win.close()
	win = open.call()
	await _frames(3)
	_check(hidden.call(win), "every time")
	settings.put("hide_codes", false)
	win._cover.pressed.emit()
	win.close()
	await _frames(2)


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
	for name: String in ["{panel_realm}ton", "Oak<<ton|hearth>>", "a << b | c >> d"]:
		_check(ui.keyed(ui.plain(name)) == name, "a name that looks like a key stays a name: %s" % ui.keyed(ui.plain(name)))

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


## What `Sound` plays when. Every piece is made up, so it does not matter which recordings there are.
func _music(hud: Node) -> void:
	var script := GDScript.new()
	script.source_code = """extends "res://ui/sound.gd"
var played: Array[String] = []
func _begin(track: Dictionary) -> void:
	played.append(_track)
	super(track)
"""
	script.reload()
	var usual := ["title", "spring", "night", "war", "naval"]
	var extra := ["people_aldermoor", "journey", "faith", "disaster"]
	var player := func(ids: Array) -> Node:
		var s: Node = script.new()
		root.add_child(s)
		s._music = {}
		for id: String in ids:
			s._music[id] = {"file": "res://assets/audio/music/spring.ogg", "mood": id, "volume_db": -80.0, "loop": true}
		return s
	var calm: Array[String] = ["spring"]
	var dusk: Array[String] = ["night", "spring"]
	var scape: GDScript = load("res://ui/hud/soundscape.gd")
	# How often each piece comes in a long time of peace.
	var share := func(asides: Dictionary, ids: Array, evenings := false) -> Dictionary:
		var s: Node = player.call(ids)
		s.set_mood(calm, asides)
		for i in 359:
			# Two pieces in five begin at night.
			s.set_mood(dusk if evenings and i % 5 < 2 else calm, asides)
			s._next()
		var beside := false
		var count := {}
		for id: String in s.played:
			count[id] = float(count.get(id, 0.0)) + 1.0 / s.played.size()
			var now: bool = id.begins_with("people_") or id in ["journey", "faith"]
			_check(not (now and beside), "pieces of our realm do not follow each other: %s" % id)
			beside = now
		s.free()
		return count
	var all: Array = usual + extra
	var people := "people_aldermoor"
	var got: Dictionary = share.call(scape.asides("aldermoor", false, false), all)
	_check(is_equal_approx(got[people], 1.0 / 3.0) and is_equal_approx(got.spring, 2.0 / 3.0), "one calm piece in three is that of our people: %s" % got)
	got = share.call(scape.asides("aldermoor", false, false), all, true)
	_check(is_equal_approx(got[people], 1.0 / 3.0) and got.night > 0.1 and got.spring > got.night, "the night keeps its turns: %s" % got)
	got = share.call(scape.asides("aldermoor", false, true), all)
	_check(got[people] > 0.25 and got.faith > 0.05 and got.faith < 0.13 and got.spring > 0.55, "faith is heard now and then: %s" % got)
	got = share.call(scape.asides("aldermoor", true, true), all)
	_check(got[people] > 0.2 and got.journey > 0.1 and got.journey <= 0.2 and got.faith > 0.05 and got.spring >= 0.5, "the season keeps most of the time: %s" % got)
	got = share.call(scape.asides("aldermoor", true, true), usual)
	_check(got.size() == 1 and got.has("spring"), "without recordings there is only the season: %s" % got)
	_check(scape.asides("", false, false).is_empty(), "a realm that nobody knows has no piece")

	# Danger, the worst first. What is less urgent never cuts in, and all of it is led out.
	var s: Node = player.call(all)
	var asides: Dictionary = scape.asides("aldermoor", true, true)
	s.set_mood(calm, asides)
	_check(s._track == "journey", "the first piece of a quiet day may be an aside")
	for step: Array in [["disaster", ["disaster", "spring"]], ["war", ["war", "disaster", "spring"]], ["naval", ["naval", "war", "disaster", "spring"]]]:
		s.set_mood(Array(step[1], TYPE_STRING, "", null), asides)
		_check(s._track == step[0] and s._urgent == step[0], "%s is heard at once: %s" % [step[0], s.played])
	var before: int = s.played.size()
	s.set_mood(["war", "disaster", "spring"] as Array[String], asides)
	_check(s.played.size() == before and not s._clock.is_stopped(), "after the battle comes quiet, and not at once the next alarm")
	s._next()
	_check(s._track == "war", "then what is still going on")
	s.set_mood(["disaster", "spring"] as Array[String], asides)
	s._next()
	_check(s._track == "disaster", "a danger that outlasts the war gets its turn")
	s._next()
	_check(s._track == "spring", "one piece about it is enough, and nothing of our realm comes in between: %s" % [s.played])
	s._next()
	s.set_mood(calm, asides)
	_check(s._track == "disaster" and s._clock.time_left >= s.REST.x - 1.0, "a danger that is over is led out")
	s.free()
	s = player.call(usual)
	s.set_mood(calm, asides)
	s.set_mood(["disaster", "spring"] as Array[String], asides)
	_check(s.played == ["spring"] and s._urgent.is_empty(), "without a recording no danger disturbs the season")
	s.set_ambience({"forest": 0.0, "harbour": -3.0})
	_check(s._layers.is_empty(), "nor is there a layer for what is missing")
	s.free()

	s = player.call(all)
	var ours: Dictionary = scape.asides("aldermoor", false, false)
	s.set_mood(calm, ours)
	s.set_mood(["title"] as Array[String])
	s.set_mood(calm, ours)
	_check(s.played == [people, "title", people], "every game begins with the piece of its people: %s" % [s.played])
	s.free()

	# When nature counts as a danger.
	var watch: RefCounted = load("res://ui/wild/wild_watch.gd").new()
	var flood := {"ours": true, "exposed": 3, "ready": 0, "stage": "omen", "ticks_left": 700}
	var quiet := watch.CALM_MS as int
	_check(not watch.notice([flood], 1000), "a warning is not a disaster yet")
	_check(not watch.notice([flood.merged({"ours": false, "stage": "raging"}, true)], 1000), "nor is the trouble of others")
	_check(not watch.notice([flood.merged({"exposed": 0, "stage": "raging"}, true)], 1000), "nor what passes us by")
	_check(watch.notice([flood.merged({"ticks_left": 100}, true)], 1000), "it is once it is about to begin")
	_check(watch.notice([flood.merged({"stage": "aftermath"}, true)], 1000 + quiet - 1), "it stays for a while, so that nothing flickers")
	_check(not watch.notice([flood.merged({"stage": "aftermath"}, true)], 1000 + quiet), "and then it is over")

	# What the interface really asks for.
	var sound: Node = root.get_node("Sound")
	var wild: GDScript = load("res://ui/wild/wild.gd")
	wild.pretend = {"wildness": "normal", "hazards": [flood.merged({"stage": "raging"}, true)]}
	hud._update_asides()
	hud._update_mood()
	_check(sound._wanted.has("disaster") and sound._asides.has("people_" + str(hud.civ(game.my_civ()).culture)), "a flood reaches the music: %s" % [sound._wanted])
	wild.pretend = {}
	hud._wild_watch = load("res://ui/wild/wild_watch.gd").new()
	hud._update_mood()
	_check(not sound._wanted.has("disaster"), "and leaves it again")
	_check(not scape.devout({"founded": null, "towns": [{"keeps": null}]}) and scape.devout({"founded": null, "towns": [{"keeps": "kept_flame"}]})
		and scape.devout({"founded": "kept_flame", "towns": []}) and not scape.devout({}), "a faith of ours, or one that a town of ours follows")
	await _frames(1)


## Which background sounds go with what the camera shows.
func _surroundings(hud: Node) -> void:
	var scape: GDScript = load("res://ui/hud/soundscape.gd")
	var every := func(_id: String) -> bool: return true
	var old := func(id: String) -> bool: return id not in ["forest", "desert", "snowfield", "market", "harbour"]
	var seen := func(more: Dictionary) -> Dictionary: return {"water": 0.0, "woods": 0.0, "sand": 0.0, "snow": 0.0, "places": {}}.merged(more, true)
	var day := {"time_of_day": 0.5, "season": "summer", "weather": "clear"}
	var night := day.merged({"time_of_day": 0.9}, true)
	var winter := day.merged({"season": "winter"}, true)
	var got: Dictionary = scape.layers(day, seen.call({}), false, every)
	_check(got == {"birds_day": 0.0}, "open grassland has only its birds: %s" % got)
	got = scape.layers(day, seen.call({"woods": 0.8}), false, every)
	var edge: Dictionary = scape.layers(day, seen.call({"woods": 0.35}), false, every)
	_check(got.forest > edge.forest and got.has("birds_day"), "woods are louder the more of them there are: %s, %s" % [got, edge])
	_check(not scape.layers(day, seen.call({"woods": 0.1}), false, every).has("forest"), "a few trees are no forest")
	got = scape.layers(night, seen.call({"sand": 0.6, "woods": 0.3}), false, every)
	_check(got.has("desert") and not got.has("forest") and got.crickets_night < -4.0, "there is one kind of land at a time: %s" % got)
	got = scape.layers(winter, seen.call({"snow": 0.9}), false, every)
	_check(got.has("snowfield") and got.wind_winter <= -10.0, "two winds do not blow at full strength: %s" % got)
	got = scape.layers(day, seen.call({"places": {"trading_post": 1.0}}), true, every)
	_check(got.market > got.town_bustle, "the market is louder than the street: %s" % got)
	_check(scape.layers(day, seen.call({"places": {"market": 0.1}}), false, every).market < got.market, "and quieter at the edge of the view")
	_check(not scape.layers(night, seen.call({"places": {"market": 1.0}}), true, every).has("market"), "markets close at night")
	got = scape.layers(night, seen.call({"water": 0.4, "places": {"dock": 1.0}}), false, every)
	_check(got.has("harbour") and got.waves < got.harbour, "a harbour is heard at night too: %s" % got)
	var full: Dictionary = seen.call({"water": 0.3, "woods": 0.5, "places": {"dock": 1.0, "market": 1.0}})
	got = scape.layers(day, full, true, every)
	_check(got.size() == scape.MOST and got.has("birds_day") and got.has("harbour") and got.has("market"), "never more than a few at once: %s" % got)
	got = scape.layers(day, full, true, old)
	_check(got == {"birds_day": 0.0, "waves": lerpf(-12.0, 0.0, 0.48), "town_bustle": -3.0}, "without recordings all is as it was: %s" % got)
	var here: Dictionary = hud.view.earshot()
	_check(here.has_all(["water", "woods", "sand", "snow", "places"]) and here.water + here.woods + here.sand + here.snow <= 1.001, "the view tells what it shows: %s" % here)
	hud._update_ambience()


## The studio recordings, as far as this copy of the game has them, heard in the running game.
func _recordings(hud: Node) -> void:
	var sound: Node = root.get_node("Sound")
	var studio: Dictionary = sound._manifest(sound.STUDIO)
	for id: String in studio.get("music", {}):
		_check(sound.has_music(id), "the game knows %s" % id)
		for track: Dictionary in (sound._music.get(id, {}) as Dictionary).get("tracks", []):
			_check(sound._stream(track.file, false, 0.0) != null and str(track.file).begins_with(sound.STUDIO), "%s can be played: %s" % [id, track.file])
	for id: String in studio.get("sfx", {}):
		for file: String in (studio.sfx[id] as Dictionary).files:
			_check(sound._load(sound.STUDIO + file, "sfx") != null, "%s can be played: %s" % [id, file])
	var people := "people_" + str(hud.civ(game.my_civ()).culture)
	if sound.has_music(people):
		hud._update_asides()
		hud._update_mood()
		sound._aside_at.clear()
		sound._next()
		_check(sound._track == people and sound._decks[sound._deck].playing and str(sound._file).begins_with(sound.STUDIO), "the piece of our people starts: %s" % sound._track)
	if sound.has_music("disaster"):
		sound.set_mood(["disaster", "spring"] as Array[String])
		_check(sound._track == "disaster" and sound._decks[sound._deck].playing, "so does the one about disasters")
	var scape: GDScript = load("res://ui/hud/soundscape.gd")
	var day := {"time_of_day": 0.5, "season": "summer", "weather": "clear"}
	var bare := {"water": 0.0, "woods": 0.0, "sand": 0.0, "snow": 0.0, "places": {}}
	for step: Array in [["forest", {"woods": 0.8}], ["desert", {"sand": 0.8}], ["snowfield", {"snow": 0.8}], ["market", {"places": {"market": 1.0}}], ["harbour", {"places": {"dock": 1.0}}]]:
		if sound.has_music(step[0]):
			sound.set_ambience(scape.layers(day, bare.merged(step[1], true), false, sound.has_music))
			var layer: AudioStreamPlayer = sound._layers.get(step[0])
			_check(layer != null and layer.playing, "the layer starts: %s" % step[0])
	hud._update_ambience()
	hud._update_mood()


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
	_check(orders._aboard.text == "Squads aboard: 1 of 6", "room aboard is counted: %s" % orders._aboard.text)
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
		func(b: Button) -> bool: return b.toggle_mode and b.get_parent().get_script() == load("res://ui/widgets/card_flow.gd"))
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
	# From here on some of the news is made up.
	await _hold(true)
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
		"loyalty": 60, "plea": {"plea": "roof", "ticks_left": 900}, "days_served": 4, "local": [{"text": "+8% culture", "good": true}], "realm": [{"text": "+4 happiness", "good": true}]}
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
	await _hold(false)


## The people of a town: real ones from the server, and one with a longer story than the first minute can give.
func _folk(hud: Node) -> void:
	var db: Node = root.get_node("Db")
	var ui: Node = root.get_node("Ui")
	for n: Dictionary in db.list("natures"):
		_check(ui.has_icon("nature/" + n.id) and not str(n.desc).is_empty(), "%s has an icon" % n.name)
	for f: Dictionary in db.list("fame"):
		_check(ui.has_icon("fame/" + f.id) and (f.effects as Array).size() == 1, "%s has an icon" % f.name)
	for i in 60:
		_check(ui.sprite("ui", "portrait/folk_%d" % i) != null, "face %d is there" % i)
	var town: int = db.own().life.towns[0].town
	game.ask_people(town)
	_check(await _until(func() -> bool:
		if game.people_at(town).is_empty():
			game.ask_people(town)
		return not game.people_at(town).is_empty()), "somebody lives at the hall")
	hud.view.select_building(town)
	await _until(func() -> bool: return hud._selection._building._folk.visible)
	var row: Node = hud._selection._building._folk
	_check(row._faces.get_child_count() == game.people_at(town).size(), "everyone at the hall has a face")
	var first: Dictionary = game.people_at(town)[0]
	(row._faces.get_child(0) as Button).pressed.emit()
	var card: Node = hud._selection._person
	_check(await _until(func() -> bool: return card._name.text == str(first.name)), "a click on a face brings up %s" % first.name)
	_check(card._buttons.visible and not card._thought.get_parsed_text().is_empty() and card._facts.get_child_count() >= 2, "who has something on their mind")
	card._pin.pressed.emit()
	_check(await _until(func() -> bool: return (game.folk().pins as Array).size() == 1), "a life can be followed")
	hud.open_realm("folk")
	await _frames(4)
	var page: Node = hud._windows[0]._page.get_child(0)
	_check(page._pins.get_child_count() == 1 and page._pins.get_child(0) is Button, "and is on the page")
	var six: String = "The six who became known first"
	var known := {"fame": ["eldest", "peacemaker"], "helps": ["eldest"]}
	var folk: GDScript = load("res://ui/folk/folk.gd")
	_check(folk.fame_tips(known).count(six) == 1 and not folk.fame_tip("eldest").contains(six), "a title that does nothing says so")
	var pin: Dictionary = game.folk().pins[0]
	_check(pin.has("unit") and pin.has("helps"), "a page knows where to look for somebody")
	hud._close_all()
	await _frames(2)
	hud.view.select_person(int(first.id))
	await _until(func() -> bool: return bool(card._det().get("pinned", false)))
	card._pin.pressed.emit()
	_check(await _until(func() -> bool: return (game.folk().pins as Array).is_empty()), "and let go again")
	hud.view.select_person(999999)
	_check(await _until(func() -> bool: return card._job.text.contains("Nobody here")), "strangers cannot be found")

	# What it looks like after a few years.
	await _hold(true)
	var someone := {"id": 5, "name": "Agnes Marsh", "face": 4, "age": 44, "tie": "partner"}
	var p := {"id": 5, "gone": false, "civ": game.my_civ(), "name": "Agnes Marsh", "face": 4, "age": 44, "detail": {
		"nature": "curious", "job": "Smith", "work": town, "address": "Manor in Oakhearth", "home": town, "unit": null, "faith": "long_river",
		"thought": "I made a hammer today, with a hammer.", "kin": [], "pinned": true, "fame": ["hundredth_tool", "eldest"],
		"bonds": [{"feud": true, "families": ["Marsh", "Cobb"], "cause": "the height of a hedge", "heads": PackedInt32Array([5, 6]), "since": 0},
			{"feud": false, "families": ["Marsh", "Oakes"], "cause": "a lost dog, found", "heads": PackedInt32Array([5, 7]), "since": 0}],
		"tale": [{"tick": 100, "text": "Came for the market."}, {"tick": 9000, "text": "Married Tom Cobb, in borrowed shoes."}]}}
	for tie: String in ["partner", "parent", "child", "sibling", "housemate"]:
		for i in 5:
			p.detail.kin.append(someone.merged({"tie": tie}, true))
	card._id = 5
	card._fill(p)
	await _frames(2)
	_check(card._kin.get_child_count() == 14 and card._facts.get_child_count() == 6, "a large family fits: %d, %d" % [card._kin.get_child_count(), card._facts.get_child_count()])
	card._open_story()
	await _frames(3)
	_check(hud._windows.size() == 1 and hud._windows[0].title == "Agnes Marsh", "a whole life opens in a window")
	hud._close_all()
	p.detail = null
	card._fill(p)
	_check(card._job.text.contains("44 years old") and not card._buttons.visible, "a stranger nods politely")
	hud.view.clear_selection()

	hud.toggle_panel("chronicle")
	hud._windows[0].open_page("gazette")
	await _frames(3)
	var sheet: Node = hud._windows[0]._page.get_child(0)
	_check(sheet._sheet.get_child_count() == 1 and sheet._older.disabled and sheet._newer.disabled, "no news on the first day")
	sheet._print({"issue": 3, "tick": 9000, "name": "The Oakhearth Gazette", "motto": "Printed when dry.", "weather": "Weather: snow.",
		"stories": [{"head": "It Is Finished", "body": "Stands complete."}, {"head": "Bread Again", "body": "The carts are in."}, {"head": "Feud Over", "body": "All the plates survived."}],
		"small": ["The goose has been spoken to."], "register": ["Born this season: 2."], "letter": "Dear Editor, no.", "ads": ["EGGS. You know where."]})
	await _frames(3)
	_check(sheet._sheet.get_child_count() > 5, "a page is laid out")
	hud._close_all()
	await _frames(2)
	await _hold(false)


## Faiths and agents. Neither comes about in the first minute of a realm, so the pages are shown made-up news.
## The page and the strip about the wild, with something of everything going on.
func _wild(hud: Node) -> void:
	var wild: GDScript = load("res://ui/wild/wild.gd")
	_check(wild.awake(), "nature has a will of its own in an ordinary world")
	hud.open_realm("wild")
	await _frames(4)
	var page: Node = hud._windows[0]._page.get_child(0)
	_check(page._calm.get_child_count() > 0 and page._legends.get_child_count() == 1, "a quiet day says what may come")
	var other: int = game.civs().filter(func(c: Dictionary) -> bool: return int(c.id) != game.my_civ())[0].id
	var danger := func(id: int, kind: String, stage: String, ours: bool, aid: Array) -> Dictionary:
		return {"id": id, "kind": kind, "at": Vector2i(40, 40), "radius": 15.0, "stage": stage, "ticks_left": 500, "force": 2, "exposed": 4, "ready": 1,
			"ours": ours, "aid": aid}
	wild.pretend = {"wildness": "normal", "wind": 0.0, "weathered": 2, "helped": 1, "herds": {"deer": 7, "wolves": 4},
		"hazards": [danger.call(1, "flood", "omen", true, []), danger.call(2, "blizzard", "raging", true, []),
			danger.call(3, "wildfire", "aftermath", false, [{"to": other, "cost": {"wood": 60.0, "gold": 30.0}, "sent": false}])],
		"legends": [{"legend": "lantern_stag", "fate": "wild", "by": null, "seen": 2, "last": Vector2i(30, 30), "here": false},
			{"legend": "auntie_fathom", "fate": "tamed", "by": game.my_civ(), "seen": 3, "last": Vector2i(50, 30), "here": true}]}
	page.refresh()
	hud._wild.refresh()
	await _frames(4)
	_check(page._dangers.get_child_count() == 3 and page._parts[3].buttons.size() == 1, "every danger has a card, and a neighbour can be helped")
	_check(page._legends.get_child_count() == 2, "beasts we have heard of are listed")
	_check(hud._wild._strip.visible and hud._wild._strip._parts.size() == 2, "the strip shows the two that matter most")
	_check(str(wild.pressing()[0].kind) == "blizzard", "what rages comes first")
	for h: Dictionary in wild.pretend.hazards:
		_check(not wild.tip(h).is_empty(), "every danger is explained")
	# A danger that is over: ours, with a neighbour who has been helped and one who has not, and one without anybody.
	var mean: Dictionary = {"wood": 60.0}
	var late := [{"to": 9999, "cost": mean, "sent": true}, {"to": other, "cost": mean, "sent": false}]
	wild.pretend.hazards = [danger.call(4, "drought", "aftermath", true, late), danger.call(5, "flood", "aftermath", true, [])]
	page.refresh()
	hud._wild.refresh()
	await _frames(2)
	var strip: Node = hud._wild._strip
	_check(strip._parts.size() == 1 and strip._parts[0].note.text == "%s could use help" % hud.civ(other).name and not strip._parts[0].bar.visible,
		"what is over stays on the strip for the neighbour's sake, and says so")
	_check(page._parts[4].clock.text.contains("help") and page._parts[5].clock.text == "Over", "help is welcome only where somebody needs it")
	_check(not page._parts[5].note.visible, "nobody has to be ready for what is over")
	var gale: Dictionary = danger.call(6, "gale", "omen", true, [])
	_check(wild.readiness(gale) == "Ships safe in port: 1 of 4", "a storm is about ships")
	for l: Dictionary in wild.pretend.legends:
		_check(wild.legend_tip(l).contains("[i") or str(l.fate) != "wild", "every beast is explained")
	hud._close_all()
	wild.pretend = {}
	hud._wild.refresh()
	await _frames(2)


## Heroes, relics and expeditions, with something of everything, on every page and in every window.
func _heroes(hud: Node) -> void:
	var heroes: GDScript = load("res://ui/heroes/heroes.gd")
	_check(await _until(func() -> bool: return heroes.on()), "there are heroes in an ordinary world")
	hud.open_heroes("band")
	await _frames(3)
	_check(hud._windows[0]._pages["band"]._list.get_child_count() > 0, "a realm without heroes says how it gets one")
	hud._close_all()
	await _all_heroes(hud, "", func(_what: Control, _where: String) -> void: pass)
	var other: int = game.civs().filter(func(c: Dictionary) -> bool: return int(c.id) != game.my_civ())[0].id
	heroes.pretend = _made_up().world(game, other)
	_check(heroes.travelling(), "heroes of ours are on the road")
	hud._road.refresh()
	await _frames(2)
	_check(hud._windows.size() == 1 and hud._windows[0] == hud._road._scene, "a scene comes up by itself while nothing else is going on")
	hud._close_all()
	await _frames(2)
	_check(hud._road._button.visible and hud._road._button.text.contains("what do they do?"), "a party that waits comes first: %s" % hud._road._button.text)
	_check((hud._badges["heroes"] as Control).visible, "and the window has a dot")
	hud._road._button.pressed.emit()
	await _frames(3)
	var win: Control = hud._windows[-1]
	_check(win.trip() == 70 and win._all.get_child_count() == 4, "the button opens the scene with its three choices")
	_check(not str(heroes.find("trips", "id", 70).scene).is_empty() and not win._all.find_children("*", "Label", true, false).any(func(l: Label) -> bool: return l.text.contains("{")),
		"nothing is left to fill in")
	# It went well.
	heroes.pretend.trips[0].merge({"stage": "resting", "step": 2, "pages": [heroes.pretend.trips[0].pages[0], heroes.pretend.trips[0].pages[0]]}, true)
	win.refresh()
	await _frames(2)
	_check(win.told() and win._all.find_children("*", "Button", true, false).size() == 1, "the same page tells how it went")
	await _outcomes(hud, heroes, win, other)
	for s: Dictionary in heroes.pretend.sites:
		hud._selection._tile._show_site(s)
		_check(hud._selection._tile._plan.visible != bool(s.spent), "a place on the map can be visited until it is empty")
	hud.view.clear_selection()
	var offer: Control = load("res://ui/panels/diplomacy_panel.gd").new(hud)
	var row: Control = offer._offer({"id": 1, "from": other, "to": game.my_civ(), "ticks_left": 100, "deal": {"type": "relic", "relic": "%s" % heroes.pretend.relics[0].relic, "gold": 200}})
	_check(row != null, "a relic can be offered")
	row.free()
	offer.free()
	heroes.pretend = {}
	hud._road.refresh()
	await _frames(2)


## The page that tells how something went stays until it is put away, whatever happens to the party meanwhile.
func _outcomes(hud: Node, heroes: GDScript, win: Control, other: int) -> void:
	var trip: Dictionary = heroes.pretend.trips[0]
	var page: Dictionary = trip.pages[0]
	var says := func(w: Control, words: String) -> bool:
		return w._all.find_children("*", "Label", true, false).any(func(l: Label) -> bool: return l.is_visible_in_tree() and l.text.contains(words))
	_check(not says.call(win, "next decision"), "nobody is waiting yet")
	trip.stage = "deciding"
	hud._road.refresh()
	win.refresh()
	await _frames(2)
	_check(win.told() and hud._windows.has(win), "it stays when the next question comes up")
	_check(says.call(win, "next decision"), "and says that there is one")
	_fresh(win)
	win._go_on()
	await _pause(0.45)
	win._go_on()
	await _frames(3)
	var next: Control = hud._road._scene
	_check(next != null and next != win and not next.told() and next._step == 2, "the next question has a window of its own")
	if next == null:
		return
	# Advice closes the window at once, so an answer that slips through shows.
	trip.civ = other
	_fresh(next)
	next._say(0)
	await _frames(3)
	_check(hud._road._scene == next, "which does not take the second half of a double click for an answer")
	await _pause(0.65)
	next._say(0)
	await _frames(3)
	_check(hud._road._scene == null, "but a press after that")
	trip.civ = game.my_civ()
	# Without a camp the first question is about the place itself, and no page has been written before it.
	for step: int in [0, 1]:
		trip.merge({"stage": "deciding", "step": step, "pages": []}, true)
		hud._road.open_scene(70)
		win = hud._road._scene
		_check(not win.told(), "a way without a camp asks as well")
		trip.merge({"stage": "resting", "step": step + 1, "pages": [page]}, true)
		win.refresh()
		_check(win.told() and says.call(win, str(page.text)), "and tells how it went")
		hud._close_all()
		await _frames(2)
	# The last of them dies, and the expedition is over in the same moment.
	trip.merge({"stage": "deciding", "step": 1, "pages": [page]}, true)
	hud._road.open_scene(70)
	win = hud._road._scene
	heroes.pretend.trips.erase(trip)
	var end := page.duplicate()
	end.text = "This time it was too much."
	heroes.pretend.past.append({"id": 70, "lost": true, "quest": trip.quest, "tick": 9500, "names": "Bartholomew Featherstonehaugh", "haul": "", "pages": [page, end]})
	win.refresh()
	await _frames(2)
	_check(win.told() and says.call(win, str(end.text)) and says.call(win, "Nobody came home"), "even the end of a party is told")
	hud._close_all()
	heroes.pretend.trips.push_front(trip)
	# One friend is enough company on the way to the first fire. The others are going already.
	var join: Dictionary = heroes.pretend.invites[1]
	var plan: Control = load("res://ui/heroes/plan_win.gd").new({"quest": join.quest, "depth": join.depth, "join": join.id, "party": join.party})
	hud.open_window(plan)
	plan._heroes[1].pressed.emit()
	await _frames(1)
	_check(plan._party == [1] and plan._why.text in ["", "You cannot pay for that yet."], "a friend can join those who look for the first fire: %s" % plan._why.text)
	hud._close_all()
	var where := func(post: String) -> String: return heroes.state({"post": post, "hurt_until": heroes.now() + 100})
	_check(where.call("home").contains("resting") and not where.call("away").contains("resting") and where.call("away").contains("expedition") and where.call("leading").contains("squad"),
		"somebody hurt on the road is not said to rest at home")


## Big news stands in front of an open window, and beside the notices.
func _news(hud: Node, at: String) -> void:
	hud.open_heroes("roads")
	hud.banner._queue.clear()
	for c: Node in hud.banner.get_children():
		c.free()
	hud.banner._busy = false
	hud.banner.show_event("Bartholomew Featherstonehaugh of The Free Cities of Somewhere has stood at the first fire, and brought home an ember of it.", "")
	# It unrolls, and goes away again after some seconds.
	var strip: Control = hud.banner.get_child(0)
	await _until(func() -> bool: return strip.modulate.a >= 1.0 and strip.scale.y >= 1.0)
	_check(hud.banner.get_canvas_layer_node().layer > hud._windows[0].get_canvas_layer_node().layer, "big news is in front of the windows" + at)
	_check(not strip.get_global_rect().intersects(hud.notices.get_global_rect()), "and not over the notices" + at)
	_whole(strip, "big news" + at)
	hud.banner._queue.clear()
	strip.free()
	hud.banner._busy = false
	hud._close_all()
	# A stranger's server may send news without end. What there is no room for goes at once, not when the frame ends.
	for i in 200:
		hud.notices.push("info", "News from somewhere %d" % i, Vector2i(-1, -1))
	_check(hud.notices.get_child_count() <= hud.notices.limit, "a flood of news leaves only %d notices%s" % [hud.notices.limit, at])
	_check(str(hud.notices.get_child(0).get_meta("text")).ends_with("199"), "and the latest of them on top" + at)
	for c: Node in hud.notices.get_children():
		c.free()


## Opens all there is about heroes, and hands each to `look`.
func _all_heroes(hud: Node, at: String, look: Callable) -> void:
	var heroes: GDScript = load("res://ui/heroes/heroes.gd")
	var made_up: GDScript = _made_up()
	var other: int = game.civs().filter(func(c: Dictionary) -> bool: return int(c.id) != game.my_civ())[0].id
	heroes.pretend = made_up.world(game, other)
	for tab: String in ["band", "roads", "relics"]:
		hud.open_heroes(tab)
		await _frames(5)
		look.call(hud._windows[0], "heroes, " + tab + at)
		if tab == "band":
			var page: Control = hud._windows[0]._pages["band"]
			for h: Dictionary in heroes.pretend.heroes:
				page.chosen = int(h.id)
				page.refresh()
				await _frames(3)
				look.call(hud._windows[0], "hero %d%s" % [int(h.id), at])
		hud._close_all()
	for w: Array in made_up.windows(hud, heroes.pretend):
		hud.open_window(w[1])
		await _frames(5)
		look.call(w[1], str(w[0]) + at)
		(w[1] as Control).close()
		await _frames(1)
	heroes.pretend = {}
	hud._road.refresh()


## Whoever plays may change the language at any time, and all of the interface follows at once, in the middle of a game too.
func _another_language() -> void:
	if not strange.is_empty():
		return
	var say: GDScript = load("res://ui/core/say.gd")
	var settings: Node = root.get_node("Settings")
	# One nobody has translated the game into yet.
	var file := 'msgid ""\nmsgstr ""\n"Language: qt-AB\\n"\n"X-Name: Testish\\n"\n"Plural-Forms: nplurals=2; plural=(n != 1);\\n"\n"X-Decimal: ,\\n"\n"X-Thousands: .\\n"\n\n'
	for pair: Array in [["Settings", "Zettinks"], ["Back to the realm", "Pack to ze realm"], ["Language", "Lankwitch"]]:
		file += 'msgid "%s"\nmsgstr "%s"\n\n' % pair
	file += 'msgctxt "building"\nmsgid "House"\nmsgstr "Hauz"\n\n'
	var db: Node = root.get_node("Db")
	_check(db.label("buildings", "house") == "House", "a house is a house")
	_check(str(ClassDB.class_call_static("Words", "learn", file)).is_empty(), "a language is read from its file")
	_check((say.languages() as Dictionary).get("qt-AB") == "Testish" and (say.languages() as Dictionary).keys()[0] == "en", "it is among the languages")
	for pair: Array in [["qt_AB", "qt-AB"], ["qt_AB.UTF-8", "qt-AB"], ["qt", "qt-AB"], ["qt_Latn_CD", "qt-AB"], ["xx_YY", "en"], ["en_GB", "en"]]:
		_check(say.of_system(pair[0]) == pair[1], "a computer that speaks %s gets %s" % pair)
	main._hud.open_window(load("res://ui/menu/settings_win.gd").new())
	await _frames(3)
	var picker: Array = main._hud._windows[0].find_children("*", "GridContainer", true, false).filter(func(c: Node) -> bool: return c.get_script() == load("res://ui/menu/language_picker.gd"))
	_check(picker.size() == 1, "the settings begin with the languages")
	for b: Button in picker[0].get_children():
		if b.text == "Testish":
			b.pressed.emit()
	await _frames(5)
	_check(say.language() == "qt-AB" and main._hud._windows[0].title == "Zettinks", "the settings speak it at once")
	_check(db.label("buildings", "house") == "Hauz", "and so does everything that has a name: %s" % db.label("buildings", "house"))
	var remark := func(win: Node) -> bool:
		return win.find_children("*", "Label", true, false).any(func(l: Label) -> bool: return l.text.contains("github.com/PNRxA/hearthmoor"))
	_check(remark.call(main._hud._windows[0]), "they say that nobody has checked it")
	var choice: Control = load("res://ui/menu/language_win.gd").new()
	main._hud.open_window(choice)
	await _frames(3)
	_check(remark.call(choice), "and so does the window for the language")
	_whole(choice, "an unchecked language")
	ClassDB.class_call_static("Words", "learn", file.replace('"Language:', '"X-Checked: yes\\n"\n"Language:'))
	ClassDB.class_call_static("Words", "speak", "qt-AB")
	_check(say.checked() and load("res://ui/menu/language_picker.gd").remark() == null, "but not once somebody has")
	main._hud._close_all()
	await _frames(10)
	main._hud.open_menu()
	await _frames(3)
	var words: Array = main._hud._windows[0].find_children("*", "Button", true, false).map(func(b: Button) -> String: return b.text)
	_check("Pack to ze realm" in words and "How to play" in words, "the game goes on in it, and in English where a text is missing: %s" % [words])
	_check(say.num(1234567.5, 1) == "1.234.567,5", "numbers are written its way: %s" % say.num(1234567.5, 1))
	main._hud._close_all()
	settings.put("language", "en")
	await _frames(10)
	_check(say.t("Settings") == "Settings", "and back")
	_check(say.checked(), "English needs no such remark")
	_check(db.label("buildings", "house") == "House", "houses are called that again")


## Large letters: nothing may be cut, or lie where nobody can see or press it.
func _letters() -> void:
	var settings: Node = root.get_node("Settings")
	var db: Node = root.get_node("Db")
	var was := root.size
	var mine: Array = [settings.num("ui_scale"), settings.num("text_size")]
	for sizes: Array in [[1.0, 1.0], [1.0, 1.25], [1.0, 1.5], [1.5, 1.5], [1.25, 1.0, true], [1.5, 1.0, true]]:
		# The last ones are for a small screen, where the interface of a handheld is large.
		var small := sizes.size() > 2
		root.size = Vector2i(960, 540) if small else Vector2i(1280, 720)
		# The interface is made anew once the settings are closed.
		main._hud.open_window(load("res://ui/menu/settings_win.gd").new())
		await _frames(2)
		settings.put("ui_scale", sizes[0])
		settings.put("text_size", sizes[1])
		await _frames(2)
		main._hud._windows[0]._open("controls")
		await _frames(5)
		var at := " at %d%%, letters %d%%" % [roundi(float(sizes[0]) * 100.0), roundi(float(sizes[1]) * 100.0)] + (", 960 x 540" if small else "")
		_whole(main._hud._windows[0], "controls" + at)
		main._hud._close_all()
		await _frames(10)
		var hud: Node = main._hud
		_whole(hud._goals, "goals" + at)
		# The longest title there is.
		var title: Label = hud._research._name
		var before := title.text
		var longest := ""
		for t: Dictionary in db.list("techs"):
			longest = t.name if str(t.name).length() > longest.length() else longest
		title.text = longest
		await _frames(3)
		_whole(hud._research, "research" + at)
		title.text = before
		hud.open_realm("people")
		await _frames(3)
		var tabs: Node = load("res://ui/pad/navigator.gd").tabs_of(hud._windows[0])
		for id: String in tabs._buttons:
			tabs._pick(id)
			await _frames(5)
			_whole(hud._windows[0], "realm, " + id + at)
		hud._close_all()
		await _all_heroes(hud, at, _whole)
		await _eventful(hud, at)
		await _news(hud, at)
		if not small:
			root.size = Vector2i(1024, 768)
			await _frames(6)
			await _news(hud, at + ", 1024 x 768")
			await _all_heroes(hud, at + ", 1024 x 768", _whole)
			root.size = Vector2i(1280, 720)
			await _frames(6)
		db.own().life["about"] = "Agnes Marsh of Oakhearth"
		for d: Dictionary in db.list("dilemmas"):
			var win: Control = load("res://ui/hud/dilemma_win.gd").new(d.id)
			hud.open_window(win)
			await _frames(5)
			_whole(win, d.id + at)
			win.close()
			await _frames(1)
	# A window that stays open while the letters change.
	var stag: Control = load("res://ui/hud/dilemma_win.gd").new("meet_stag")
	main._hud.open_window(stag)
	for size: float in [1.0, 1.5]:
		settings.put("ui_scale", size)
		await _frames(5)
		_whole(stag, "a decision that stays open, at %s" % size)
	settings.put("ui_scale", mine[0])
	settings.put("text_size", mine[1])
	root.size = was
	await _frames(3)
	main._hud._close_all()
	await _frames(10)


## What is only there once something is going on: dangers, a governor who asks for something, a scenario, a town hall without work.
func _eventful(hud: Node, at: String) -> void:
	var wild: GDScript = load("res://ui/wild/wild.gd")
	var life: Dictionary = root.get_node("Db").own().life
	var before := life.duplicate()
	var nav: GDScript = load("res://ui/pad/navigator.gd")
	var hazards: Array = []
	for d: Dictionary in root.get_node("Db").list("hazards"):
		hazards.append({"id": hazards.size() + 1, "kind": d.id, "at": Vector2i(40, 40), "radius": 15.0, "stage": "raging", "ticks_left": 500, "force": 3,
			"exposed": 4, "ready": 1, "ours": true, "aid": []})
	_check(hazards.size() > 5, "all dangers are looked at")
	wild.pretend = {"wildness": "normal", "wind": 0.0, "weathered": 2, "helped": 1, "herds": {"deer": 7, "wolves": 4}, "hazards": hazards,
		"legends": ["lantern_stag", "auntie_fathom"].map(func(id: String) -> Dictionary:
			return {"legend": id, "fate": "wild", "by": null, "seen": 2, "last": Vector2i(30, 30), "here": false})}
	life.seats = 1
	life.governors = [{"id": 0, "name": "Nan Copperpot", "face": 3, "trait": "dandy", "quirk": "", "level": 2, "progress": 0.5, "town": life.towns[0].town,
		"loyalty": 60, "plea": {"plea": "roof", "ticks_left": 900}, "days_served": 4, "local": [], "realm": []}]
	life.towns[0].work = null
	hud.open_realm("wild")
	await _frames(5)
	_whole(hud._windows[0], "dangers" + at)
	nav.tabs_of(hud._windows[0])._pick("court")
	await _frames(5)
	_whole(hud._windows[0], "a governor asks" + at)
	hud._close_all()
	hud.toggle_panel("market")
	await _frames(5)
	_whole(hud._windows[0], "market" + at)
	hud._close_all()
	wild.pretend = {}
	hud._wild.refresh()
	hud.view.select_building(life.towns[0].town)
	await _frames(5)
	_whole(hud._selection._building._hall, "an idle town hall" + at)
	hud.view.clear_selection()
	hud._chat._on_chat("Agnes", 0, "allies", "Good evening.")
	hud._chat._on_chat("Agnes", 0, "civ", "Good evening.")
	# As in the world of a scenario, but nothing is written down about it.
	var desk: Node = load("res://ui/trial/trial_desk.gd").new(hud)
	var strip: Control = load("res://ui/trial/trial_strip.gd").new(hud)
	var here: Node = hud._desk
	desk._strip = strip
	hud._desk = desk
	hud._left.add_child(strip)
	hud._left.move_child(strip, 1)
	strip.minimum_size_changed.connect(hud.layout)
	hud._goals.hide()
	for d: Dictionary in root.get_node("Db").list("scenarios"):
		if d.lesson:
			continue
		strip.refresh({"scenario": d.id, "elapsed": 12345, "value": 3, "medal": "silver", "world": "test", "over": false, "waves": 5, "next_wave": 90,
			"other": {"name": "Sunhaven", "value": 12}, "beaten": false})
		await _frames(4)
		_whole(strip, "strip, %s" % d.id + at)
		var end: Control = load("res://ui/trial/result_win.gd").new(hud, {"scenario": d.id, "elapsed": 12345, "value": 3, "medal": "silver", "world": "test",
			"over": true, "waves": 5, "next_wave": 90, "other": {"name": "Sunhaven", "value": 12}, "beaten": false}, false, {})
		hud.open_window(end)
		await _frames(4)
		_whole(end, "result, %s" % d.id + at)
		end.close()
		await _frames(1)
	hud._desk = here
	strip.free()
	desk.free()
	hud._goals.show()
	hud.layout()
	life.merge(before, true)
	await _frames(2)


## Every text within a window can be read to its end: it is on the screen, within its window and its card, and not cut.
## Whatever is in a list may be scrolled to, so there only the width counts.
func _whole(what: Control, where: String) -> void:
	_made_up().arrive(what)
	var screen: Rect2 = Rect2(Vector2.ZERO, root.get_node("Ui").screen()).grow(1.5)
	# The ribbon stands out at the top.
	var frame := what.get_global_rect().grow_individual(4.0, 60.0, 4.0, 4.0)
	var bad: PackedStringArray = []
	if not screen.encloses(what.get_global_rect()):
		bad.append("the whole of it %s" % what.get_global_rect())
	# A page that needs more room than its window has grows over the frame.
	var body := what.get("body") as Control
	if body != null and not what.get_global_rect().grow(1.0).encloses(body.get_global_rect()):
		bad.append("the page %s is larger than its window %s" % [body.get_global_rect(), what.get_global_rect()])
	for c: Control in what.find_children("*", "Control", true, false):
		if not c.is_visible_in_tree() or not (c is Label or c is Button or c is RichTextLabel or c is ScrollContainer):
			continue
		var r := c.get_global_rect()
		var name := "%s '%s'" % [c.get_class(), str(c.get("text")).left(30)]
		var list: Control = load("res://ui/pad/navigator.gd").scroller_of(c)
		if list == null:
			if not screen.encloses(r) or not frame.encloses(r):
				bad.append(name + " outside")
		elif not list.is_ancestor_of(what) and (r.position.x < list.global_position.x - 2.0 or r.end.x > list.get_global_rect().end.x + 2.0):
			bad.append(name + " wider than its list")
		var l := c as Label
		if l == null or l.text.is_empty():
			continue
		if l.clip_text and l.get_theme_font("font").get_string_size(l.text, HORIZONTAL_ALIGNMENT_LEFT, -1, l.get_theme_font_size("font_size")).x > l.size.x + 1.0:
			bad.append(name + " cut")
		if l.autowrap_mode != TextServer.AUTOWRAP_OFF and l.get_visible_line_count() < l.get_line_count():
			bad.append(name + " has lines missing")
		if l.autowrap_mode == TextServer.AUTOWRAP_WORD_SMART:
			var broken := _broken(l)
			if not broken.is_empty():
				bad.append("%s breaks within '%s'" % [name, broken])
		var card := l.get_parent()
		while card != what and not card is Button:
			card = card.get_parent()
		if card is Button and not (card as Control).get_global_rect().grow(1.0).encloses(r):
			bad.append(name + " sticks out of its card")
	# Bars draw what they say themselves.
	for m: Control in what.find_children("*", "Meter", true, false):
		if m.is_visible_in_tree() and m.get_theme_default_font().get_string_size(m.caption, HORIZONTAL_ALIGNMENT_LEFT, -1, root.get_node("Ui").font_px(16)).x > m.size.x:
			bad.append("Meter '%s' cut" % m.caption)
	_layout(bad.is_empty(), "%s: %s" % [where, ", ".join(bad.slice(0, 4))])


## The first word that is wider than its label, and so goes on in the next line. Chinese and Japanese may break nearly everywhere.
## The made-up language stretches its words, so there it says nothing. Neither does it where both the interface and the letters are at their
## largest: long words of some languages have no room on such a screen, and can still be read.
func _broken(l: Label) -> String:
	var settings: Node = root.get_node("Settings")
	if strange == "en-XA" or settings.num("ui_scale") * settings.num("text_size") > 2.0:
		return ""
	var font := l.get_theme_font("font")
	var px := l.get_theme_font_size("font_size")
	for word in l.text.replace("\n", " ").replace("-", "- ").split(" ", false):
		var wide := font.get_string_size(word, HORIZONTAL_ALIGNMENT_LEFT, -1, px).x
		if wide > l.size.x + 1.0 and far_east.search(word) == null and not _repository(["game/tests/made_up.gd"]).contains(word):
			return word
	return ""


func _belief(hud: Node) -> void:
	var db: Node = root.get_node("Db")
	var ui: Node = root.get_node("Ui")
	hud.open_realm("faith")
	await _frames(4)
	var page: Node = hud._windows[0]._page.get_child(0)
	_check(page._found.visible and page._found.disabled and not page._why.text.is_empty(), "nobody founds a faith on the first day, and hears why")
	var town: int = db.own().life.towns[0].town
	var faith: Dictionary = db.own().faith
	faith.refusal = ""
	page.refresh()
	hud.open_window(load("res://ui/belief/faith_win.gd").new())
	await _frames(3)
	var win: Node = hud._windows[1]
	win._faith = "long_river"
	for t: String in ["open_table", "deep_roots", "clean_hands"]:
		win._pick(t)
	_check(",".join(win._picked) == "deep_roots,clean_hands", "a third tenet takes the place of the first")
	faith.creeds = [{"faith": "long_river", "tenets": ["open_table", "deep_roots"], "founder": 1, "keeper": 1, "cradle": "Somewhere", "towns": 1, "followers": 40}]
	win.refresh()
	_check(win._faith.is_empty() and win._faiths["long_river"].button.disabled, "a faith founded by somebody else is out of reach")
	win.close()
	faith.towns = [{"town": town, "keeps": "long_river", "shares": [{"faith": "long_river", "share": 44}], "voices": [{"faith": "long_river", "voice": 4.0}]}]
	faith.ours = "long_river"
	faith.abroad = 12
	page.refresh()
	var row: Control = page._rows[town].box
	for i in 4:
		faith.towns[0].shares[0].share = 40 + i
		faith.creeds[0].followers = 40 + i
		page.refresh()
		await _frames(1)
	_check(page._rows[town].box == row and page._letters.visible, "the rows of towns outlive what their people think")
	hud._close_all()
	await _frames(2)
	hud._overlays.choose("faith")
	await _frames(3)
	_check(hud._overlays.current == "faith" and hud._overlays._faith_tip().contains("Long River"), "the map can be coloured by faith")
	hud._overlays.choose("")

	hud.toggle_panel("diplomacy")
	hud._windows[0].show_tab("agents")
	await _frames(3)
	var agents: Dictionary = db.own().agents
	var agent := {"id": 5, "name": "Wren Nobody", "face": 1, "quirk": "Owns nine hats.", "level": 1, "done": 0, "lessons": 2, "state": "home", "by": null,
		"ransom": 0, "ticks_left": 0, "mission": null, "town": null, "place": ""}
	var odds: Dictionary = {}
	for m: Dictionary in db.list("missions"):
		odds[m.id] = PackedInt32Array([60, 70, 80])
		_check(ui.has_icon("mission/" + m.id), "%s has an icon" % m.name)
	agents.agents = [agent]
	agents.most = 2
	agents.targets = [{"town": 900, "name": "Elsewhere", "owner": 1, "odds": odds, "risk": odds, "factors": [{"text": "Watchtowers", "value": -5}], "refusal": "", "harm_refusal": "Not now", "fresh": true, "wait": 0}]
	agents.captives = [{"agent": 9, "name": "Mild Tamsin", "face": 2, "from": 1, "ransom": 60, "ticks_left": 900}]
	var spies: Node = hud._windows[0]._agents
	spies.refresh()
	spies._places[900].pressed.emit()
	await _frames(3)
	_check(spies._town == 900 and spies._missions["borrow"].odds.text == "60%", "the odds are on the card")
	_check(not spies._missions["borrow"].button.disabled and spies._missions["purse"].button.disabled, "harm waits, and watching does not")
	var card: Control = spies._cards[5].box
	agent.state = "working"
	agent.mission = "borrow"
	agent.place = "Elsewhere"
	for i in 5:
		agent.ticks_left = 100 - i
		agents.captives[0].ticks_left = 900 - i
		agents.targets[0].odds["borrow"] = PackedInt32Array([55 + i, 70, 80])
		spies.refresh()
	_check(spies._cards[5].box == card and spies._missions["borrow"].button.disabled, "an agent at work keeps the card, and cannot be sent twice")
	_check(spies._cards[5].act.visible and spies._clocks[9].text.contains("1:30"), "clocks run on the cards: %s" % spies._clocks[9].text)
	spies._places[town].pressed.emit()
	_check(spies._missions["guard"].button.visible and not spies._missions["purse"].button.visible, "at home there is only guard duty")
	hud._close_all()
	for i in 8:
		_check(ui.sprite("ui", "portrait/agent_%d" % i) != null, "agent %d has a face, more or less" % i)
	await _frames(2)


## The guided first game: every step can be said and shown, and none of them needs the ones before it.
func _lesson() -> void:
	main._start_solo(LESSON, {"new": true, "scenario": "first_hearth"})
	if not await _until(func() -> bool: return main._hud != null and not root.get_node("Db").own().is_empty()):
		_fail("the guided game never began")
		return
	await _frames(10)
	var hud: Node = main._hud
	var found := hud.get_children().filter(func(c: Node) -> bool: return c.get_script() == load("res://ui/learn/guide.gd"))
	_check(found.size() == 1, "the adviser is there")
	if found.is_empty():
		return
	var guide: Node = found[0]
	_check(not hud._goals.visible, "one list of things to do is enough")
	var said: Dictionary = {}
	for i: int in guide.lesson.steps.size():
		var s: Dictionary = guide.lesson.steps[i]
		var id := str(s.id)
		var say: Variant = s.say
		var text := str((say as Callable).call()) if say is Callable else str(say)
		_check(text.length() > 20 and not said.has(id), "%s has something to say" % id)
		said[id] = true
		_check((s.done as Callable).is_valid() or not str(s.button).is_empty(), "%s can be finished" % id)
		if (s.done as Callable).is_valid():
			_check((s.done as Callable).call() is bool, "%s knows when it is done" % id)
		if (s.show as Callable).is_valid():
			var what: Variant = (s.show as Callable).call()
			_check(what == null or what is Control or what is Rect2i, "%s points at something: %s" % [id, what])
		guide._go(i)
		await _frames(3)
	# Out of order: a well before anything else.
	guide._go(4)
	_check(guide.lesson.steps[guide._step].id == "lumber", "wood comes first")
	hud._build.open("civic")
	hud.view.begin_placement("house")
	await _frames(2)
	_check(guide.lesson._build("lumber_camp") is Button, "with the wrong thing in hand, she points at the right drawer")
	hud.view.cancel_mode()
	hud._build.open("gathering")
	await _frames(2)
	_check(guide.lesson._build("lumber_camp") == hud._build._cards["lumber_camp"], "then at the card")
	hud.view.begin_placement("lumber_camp")
	await _frames(2)
	var spot: Variant = guide.lesson._build("lumber_camp")
	_check(spot is Rect2i, "then at the ground")
	if spot is Rect2i:
		game.command("build", {"kind": "lumber_camp", "at": (spot as Rect2i).position})
		_check(await _until(func() -> bool: return guide.lesson.steps[guide._step].id != "lumber"), "and goes on once it is built")
	hud.view.cancel_mode()
	# What cannot be done yet is explained, and she points at what comes first.
	_check(not guide.lesson._farm_text().contains("nearly done"), "nobody is studying Agriculture, and she knows")
	_check(guide.lesson._market_text().contains("neighbours"), "a market needs a teacher")
	_check(guide.lesson._market() != hud._build._cards.get("market"), "she does not point at a locked card")
	# Without a mouse, the pointer rests in the corner and pushes the view along.
	hud.view.set_option("edge_scroll", false)
	hud.view.focus_home()
	_check(await _until(func() -> bool: return hud.view.is_home()), "home is where the camera goes")
	hud.toggle_panel("tech")
	await _frames(2)
	_check(guide.lesson._build("well") is Button, "a window in the way is closed first")
	hud.toggle_panel("tech")
	guide.end()
	await _frames(3)
	_check(not is_instance_valid(guide) and hud._goals.visible, "she leaves when asked, and the goals are back")
	main._leave()
	await _frames(3)
	main._start_solo(LESSON, {})
	await _until(func() -> bool: return main._hud != null and not root.get_node("Db").own().is_empty())
	await _frames(5)
	_check(main._hud.get_children().all(func(c: Node) -> bool: return c.get_script() != load("res://ui/learn/guide.gd")), "and does not come back")
	main._leave()
	await _frames(3)


func _scenario() -> void:
	var trials: GDScript = load("res://ui/trial/trials.gd")
	var db: Node = root.get_node("Db")
	_check(trials.all().size() == 6, "there are six scenarios")
	for d: Dictionary in db.list("scenarios"):
		_check(root.get_node("Ui").sprite("ui", "scenario/" + d.id) != null, "%s has a picture" % d.id)
	for list: String in ["scenarios", "medals", "maps", "temperaments", "raider_mights", "paces"]:
		_check(db.list(list).size() >= 3, "the catalogue knows %s" % list)
	main._start_solo(TRIAL, {"new": true, "scenario": "ploughless"})
	if not await _until(func() -> bool: return main._hud != null and db.own().get("trial") is Dictionary):
		_fail("the scenario never began")
		return
	await _frames(5)
	var hud: Node = main._hud
	var strip: Control = hud._left.get_child(1)
	_check(strip.visible and strip._name.text == "The Ploughless", "the scenario is shown beside the map")
	_check(game.building_locked_reason("farm").contains("sworn"), "an oath locks the farm: %s" % game.building_locked_reason("farm"))
	_check(db.own().objectives.is_empty(), "there is one goal at a time")
	hud.open_window(load("res://ui/trial/trial_rules.gd").new(db.own().trial))
	await _frames(3)
	hud._close_all()
	# Every scenario, with every way it can end, and how it looks on the way there.
	await _hold(true)
	for d: Dictionary in trials.all():
		for medal: Variant in [null, "bronze", "silver", "gold"]:
			var t := {"scenario": d.id, "elapsed": 12345, "value": 3, "medal": medal, "world": "test", "over": true, "waves": 5, "next_wave": 90,
				"other": {"name": "Sunhaven", "value": 12}, "beaten": medal == "silver"}
			strip.refresh(t)
			_check(not strip._tip().is_empty() and not trials.tally(d, 3).is_empty(), "%s can be told" % d.id)
			var end: Control = load("res://ui/trial/result_win.gd").new(hud, t, medal == "gold", {} if medal == null else {"medal": 0, "value": 2, "ticks": 9000, "runs": 1})
			hud.open_window(end)
			await _frames(1)
			_check(end.body.get_child_count() == 2, "%s has an ending" % d.id)
			end.close()
	# Best results.
	var before: Dictionary = trials.best("two_hearths")
	var won := {"world": "test %d" % Time.get_ticks_msec(), "scenario": "two_hearths", "elapsed": 21000, "value": 999, "medal": "gold"}
	trials.record(won)
	_check(trials.counted(won) and not trials.record(won), "a finished game counts once")
	_check(int(trials.best("two_hearths").runs) == int(before.get("runs", 0)) + 1, "tries are counted")
	var race: Dictionary = trials.def("golden_isles")
	_check(trials.beats(race, {"medal": 1, "value": 1, "ticks": 5}, {"medal": 1, "value": 1, "ticks": 9}), "in a race, sooner is better")
	_check(trials.beats(trials.def("last_ember"), {"medal": 0, "value": 3, "ticks": 5}, {"medal": 0, "value": 4, "ticks": 5}), "third beats fourth")
	_check(not trials.counted(won.merged({"world": "another"}, true)), "the next game at the same address counts again")
	_check(not trials.played(won), "who was not there has not played")
	trials.play(won)
	_check(trials.played(won), "who was there has")
	_check(trials.played(db.own().trial) and not str(db.own().trial.world).is_empty(), "every world has a number of its own")
	strip.refresh({"scenario": "golden_isles", "elapsed": 9000, "value": 3, "medal": "silver", "world": "test", "over": false, "waves": 0,
		"next_wave": 0, "other": null, "beaten": true})
	_check(strip._tip().contains("[i medal/silver] Within 26") and strip._tip().contains("[i medal/bronze] Within 50"), "silver is still there after a rival: %s" % strip._tip())
	# The rules: one click opens them, the next puts them away.
	var click := InputEventMouseButton.new()
	click.pressed = true
	click.button_index = MOUSE_BUTTON_LEFT
	for n: int in [1, 0, 1, 0]:
		strip._gui_input(click)
		await _frames(1)
		_check(hud._windows.size() == n, "clicking the strip leaves %d windows" % n)
	# A realm that falls ends its scenario, and the result has the last word.
	hud._close_all()
	hud._fallen = true
	_check(hud._desk.ends_with_us(), "the desk will tell how it went")
	hud._desk.refresh.call_deferred()
	hud._desk._finish(db.own().trial.merged({"over": true}, true))
	await _until(func() -> bool: return not hud._windows.is_empty())
	var last: Control = hud._windows.back() if not hud._windows.is_empty() else null
	_check(last != null and last.get_script() == load("res://ui/trial/result_win.gd") and not last.closable, "the result is shown to the fallen")
	hud._fallen = false
	if last != null:
		last.close()
	# What the lobby says at every stage.
	for d: Dictionary in db.list("scenarios"):
		for stage: String in ["waiting", "open", "running", "over"]:
			var door: Control = load("res://ui/menu/lobby.gd").new({"server_name": "Test", "scenario": d.id, "stage": stage, "civs": [
				{"id": 0, "name": "Sunhaven", "culture": "aldermoor", "color": 1, "ruler": "ai", "rulers": [], "age": "bronze", "population": 9, "score": 8}]})
			hud.open_window(door)
			await _frames(1)
			_check(door._buttons.size() == (1 if stage == "waiting" else 2), "%s, %s: nobody takes a throne before it starts" % [d.id, stage])
			door.close()
	await _hold(false)
	main._leave()
	await _frames(3)


func _forget() -> void:
	for name: String in [LESSON, TRIAL]:
		if game.list_saves().any(func(s: Dictionary) -> bool: return s.name == name):
			game.delete_save(name)
	if game.list_saves().any(func(s: Dictionary) -> bool: return s.name == SAVE):
		game.delete_save(SAVE)


## See `made_up.gd`.
func _hold(on: bool) -> void:
	_check(await _made_up().hold(game, on), "the world %s" % ("waits for what is made up" if on else "goes on"))


## As if this page had come up just now, however long the frames since then were.
func _fresh(page: Control) -> void:
	_check(page._since > 0, "a page knows since when it is there")
	page._since = Time.get_ticks_msec()


## Waits by the clock that the interface reads. A timer of the scene tree also counts the frame before it, which may have been a long one.
func _pause(seconds: float) -> void:
	var end := Time.get_ticks_msec() + ceili(seconds * 1000.0)
	while Time.get_ticks_msec() < end:
		await process_frame


func _frames(n: int) -> void:
	for i in n:
		await process_frame
	if strange == "en-XA":
		_plain(root)


## Checks about the realm read `Db.own()`, the copy the panels show, which lags `Game.own()` by up to one update.
func _until(done: Callable) -> bool:
	var deadline := Time.get_ticks_msec() + TIMEOUT_MS
	while not done.call():
		if Time.get_ticks_msec() > deadline:
			return false
		await process_frame
	return true


## In another language most of these are about words that are not there, so they do not count.
func _check(ok: bool, what: String) -> void:
	if strange.is_empty():
		_layout(ok, what)


## Counts in every language.
func _layout(ok: bool, what: String) -> void:
	checks += 1
	if not ok:
		_fail(what)


## Whether a text comes from this test, or is a name, which is the same in every language.
func _made_here(text: String) -> bool:
	if tests.is_empty():
		tests = _repository(["game/tests/ui.gd", "game/tests/made_up.gd"])
		# What the examples say, too: an editor shows a file as it is.
		for file: String in ["mods/ferry_tales/buildings", "mods/ferry_tales/units", "mods/ferry_tales/stories", "scenarios/lamplighters",
				"maps/four_rivers", "maps/lantern_isles"]:
			tests += _repository(["crates/mods/samples/%s.toml" % file])
		tests = tests.to_lower()
		var all := RegEx.create_from_string("[A-Za-z]{3,}")
		for m in all.search_all(_repository(["crates/content/src/folk/names.rs", "crates/content/src/civ.rs"]) + BRANDS):
			names[m.get_string()] = true
		# Languages are listed by the names they have for themselves.
		for language: String in ((load("res://ui/core/say.gd") as GDScript).languages() as Dictionary).values():
			tests += "\n" + language.to_lower()
		# Whoever runs this is called something, and has worlds and servers with names. A new player is called like their computer account.
		var settings: Node = root.get_node("Settings")
		own.append(settings.text("name"))
		for s: Dictionary in game.list_saves() + settings.recent_servers:
			own.append(str(s.name))
	for name in own:
		if name.length() > 2:
			text = text.replace(name, "")
	text = text.trim_prefix("“").trim_suffix("”")
	if tests.contains(text.to_lower().replace("\"", "\\\"")) or tests.contains(text.to_lower()):
		return true
	for who: String in ["Katzenellenbogen", "Winterbottom", "Drosselmeyer", "Featherstonehaugh", "Zuckerkandl", "Oberstaller", "Bramblethorpe"]:
		if text.contains(who):
			return true
	for m in latin.search_all(text):
		if not m.get_string().begins_with("[") and not names.has(m.get_string()):
			return false
	return true


## What this English text is called now.
func _said(text: String) -> String:
	if strange.is_empty() or not _repository(["game/lang/hearthmoor.pot"]).contains("msgid \"%s\"\n" % text):
		return text
	return (load("res://ui/core/say.gd") as GDScript).known(text)


## Looks for plain English among everything on the screen. In the made-up language every word of the game has an accent somewhere.
func _plain(from: Node) -> void:
	for c: Node in from.find_children("*", "Control", true, false):
		for property: String in ["text", "placeholder_text", "tooltip_text", "caption", "accessibility_name"]:
			var text: Variant = c.get(property)
			if not text is String or (text as String).is_empty() or read.has(text) or c is LineEdit and property == "text" or c is TextEdit and property == "text":
				continue
			read[text] = true
			for line in (text as String).split("\n"):
				if accents.search(line) != null:
					continue
				var left := PackedStringArray()
				for m in latin.search_all(line):
					if not m.get_string().begins_with("["):
						left.append(m.get_string())
				if not left.is_empty():
					plain[line] = str(c.get_path()).right(70)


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


## Files of the repository, in one piece. Not there when an exported game is tested far away from it.
func _repository(files: PackedStringArray) -> String:
	var root_dir := ProjectSettings.globalize_path((get_script() as Script).resource_path.get_base_dir().path_join("../.."))
	var out := ""
	for file in files:
		out += FileAccess.get_file_as_string(root_dir.simplify_path().path_join(file))
	return out


## From beside this script and not from res://, because the exported game that this also runs against has no tests in it.
func _made_up() -> GDScript:
	return load((get_script() as Script).resource_path.get_base_dir().path_join("made_up.gd"))
