extends SceneTree
## Plays the opening minutes with nothing but a gamepad, then goes through every window by focus alone. Fails if anything that
## can be pressed cannot be reached with the D-pad, or if the focus gets lost, also when a window rebuilds itself.
## Run: godot --headless --path game --script res://tests/pad.gd

const SAVE := "Gamepad Test"
## The world of somebody else, which we join.
const HOST := "Gamepad Test Host"
const ROAD := "Gamepad Test Road"
## Unsaved work of whoever runs this, which the workshop would ask about.
const LOST := "user://recovery.cfg"
## A Lilypad server at a port of this computer where there is none.
const NOWHERE := "127.0.0.1:%d/nz5bzxjjwc3y7uj26tcvtd7p6txsvfywny6kn4xe7p6m3acqlpyq"
const TIMEOUT_MS := 60_000
const WILD_CHOICES: Array[String] = ["mud_bill", "green_shoots", "cold_hearths", "dam_across_the_stream", "meet_stag", "meet_moss",
	"meet_winter", "meet_alderman", "meet_fathom"]
const WAYS: Array[Vector2] = [Vector2.UP, Vector2.DOWN, Vector2.LEFT, Vector2.RIGHT]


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


## A line to a server that can be cut.
class Relay extends Node:
	var goal := 0
	var cut := false
	var _door := TCPServer.new()
	var _lines: Array[Array] = []

	func open(to: int) -> int:
		goal = to
		return _door.get_local_port() if _door.listen(0, "127.0.0.1") == OK else 0

	func hang_up() -> void:
		for l in _lines:
			(l[0] as StreamPeerTCP).disconnect_from_host()
			(l[1] as StreamPeerTCP).disconnect_from_host()
		_lines.clear()

	func _process(_delta: float) -> void:
		while _door.is_connection_available():
			var here := _door.take_connection()
			if cut:
				here.disconnect_from_host()
				continue
			var there := StreamPeerTCP.new()
			there.connect_to_host("127.0.0.1", goal)
			_lines.append([here, there])
		for l in _lines:
			var a: StreamPeerTCP = l[0]
			var b: StreamPeerTCP = l[1]
			a.poll()
			b.poll()
			if a.get_status() == StreamPeerTCP.STATUS_CONNECTED and b.get_status() == StreamPeerTCP.STATUS_CONNECTED:
				_pass(a, b)
				_pass(b, a)

	static func _pass(from: StreamPeerTCP, to: StreamPeerTCP) -> void:
		var n := from.get_available_bytes()
		if n > 0 and to.get_status() == StreamPeerTCP.STATUS_CONNECTED:
			to.put_data(from.get_data(n)[1])


# Untyped, like in ui.gd: the interface uses autoloads, which do not exist yet when this script is compiled.
var game: Node
var pad: Node
var nav: Node
var settings: Node
var main: Node
var bindings: GDScript
var errors := Errors.new()
var failures: PackedStringArray = []
var checks := 0
var stops := 0
## The player's own settings, which the tests change.
var before: Dictionary = {}


func _initialize() -> void:
	OS.add_logger(errors)
	await process_frame
	game = root.get_node_or_null("Game")
	pad = root.get_node_or_null("Pad")
	if game == null or not game.has_method("start_solo") or pad == null:
		_fail("GameClient is missing: run scripts/build.sh, then godot --headless --path game --import")
		_finish()
		return
	nav = pad.nav
	settings = root.get_node("Settings")
	before = settings._values.duplicate(true)
	for key: String in settings.DEFAULTS:
		settings._values[key] = settings.DEFAULTS[key]
	# Whatever this computer speaks.
	settings.put("language", "en")
	bindings = load("res://ui/pad/bindings.gd")
	bindings.apply()
	var lost := FileAccess.get_file_as_bytes(LOST) if FileAccess.file_exists(LOST) else PackedByteArray()
	DirAccess.remove_absolute(LOST)
	_forget()
	# Never the real server, whatever the library was built with.
	OS.set_environment("LILYPAD_SERVER", NOWHERE % 1)
	main = (load("res://scenes/main.tscn") as PackedScene).instantiate()
	main._quit = _stay
	root.add_child(main)
	await _frames(3)
	_bindings()
	await _title()
	await _rebinding()
	await _workshop()
	await _unsaved()
	await _long_words()
	await _network()
	await _opening()
	await _errands()
	# Much of what these show is made up.
	await _hold(true)
	await _windows()
	await _hosting()
	await _wild()
	await _heroes()
	await _refreshing()
	await _hold(false)
	await _comfort()
	main._leave()
	await _frames(3)
	await _road()
	main.queue_free()
	game.leave()
	await _frames(3)
	_forget()
	if not lost.is_empty():
		FileAccess.open(LOST, FileAccess.WRITE).store_buffer(lost)
	settings._values = before
	settings._save()
	_finish()


# --- A gamepad ------------------------------------------------------------------

func _button(name: String, down: bool) -> void:
	if name in ["l2", "r2"]:
		var m := InputEventJoypadMotion.new()
		m.axis = JOY_AXIS_TRIGGER_LEFT if name == "l2" else JOY_AXIS_TRIGGER_RIGHT
		m.axis_value = 1.0 if down else 0.0
		Input.parse_input_event(m)
	else:
		var b := InputEventJoypadButton.new()
		b.button_index = bindings.BUTTONS.find(name)
		b.pressed = down
		Input.parse_input_event(b)
	Input.flush_buffered_events()


func _press(name: String) -> void:
	_button(name, true)
	await _frames(2)
	_button(name, false)
	await _frames(3)


func _stick(x: float, y: float, right := false) -> void:
	for p: Array in [[JOY_AXIS_RIGHT_X if right else JOY_AXIS_LEFT_X, x], [JOY_AXIS_RIGHT_Y if right else JOY_AXIS_LEFT_Y, y]]:
		var m := InputEventJoypadMotion.new()
		m.axis = p[0]
		m.axis_value = p[1]
		Input.parse_input_event(m)
	Input.flush_buffered_events()


## Points a wheel at one of its entries and lets go.
func _wheel(button: String, entry: String) -> void:
	_button(button, true)
	await _frames(3)
	var wheel: Control = pad.map.wheel
	_check(wheel != null, "%s opens a wheel" % button)
	if wheel == null:
		_button(button, false)
		return
	var texts: Array = wheel.entries.map(func(e: Dictionary) -> String: return str(e.text))
	var i: int = texts.find(entry)
	_check(i >= 0, "%s is on the wheel: %s" % [entry, ", ".join(texts)])
	var way := Vector2.from_angle(TAU * i / texts.size() - PI * 0.5)
	_stick(way.x, way.y)
	await _frames(3)
	_check(wheel.picked == i, "the stick points at %s" % entry)
	_button(button, false)
	_stick(0.0, 0.0)
	await _frames(5)
	_check(pad.map.wheel == null, "the wheel closes")


## Walks the cursor over a tile with the stick, then by single tiles.
func _go_to(tile: Vector2i) -> void:
	var view: Node = main._hud.view if main._hud != null else main._editor.view
	var there := func() -> bool:
		var d := Vector2(tile) + Vector2(0.5, 0.5) - (view.pad_tile() as Vector2)
		var v := d.limit_length(1.0) if d.length() > 1.0 else d * 0.6
		_stick(v.x, v.y)
		return d.length() < 1.2
	_check(await _until(there), "the cursor gets to %s" % tile)
	_stick(0.0, 0.0)
	await _frames(12)


# --- Focus ----------------------------------------------------------------------

func _held(where: String) -> void:
	var c: Variant = nav.current
	_check(is_instance_valid(c) and (c as Control).is_visible_in_tree() and (c as Control).has_focus(), "%s: something has the focus" % where)


## Follows the D-pad from where the focus is to everywhere it leads, and compares that with everything there is.
func _all_reachable(where: String) -> void:
	await _frames(3)
	nav.look_again()
	# A page may have been made anew in this very frame.
	nav.keep()
	var scope: Control = nav.scope()
	_check(scope != null, "%s is a window" % where)
	if scope == null:
		return
	_held(where)
	# Lists scroll along with the focus, so this has to be walked and cannot be computed.
	var all: Array[Control] = nav.stops()
	var seen: Dictionary = {}
	var todo: Array[Control] = [nav.current]
	while not todo.is_empty():
		var c: Control = todo.pop_back()
		if c == null or seen.has(c):
			continue
		seen[c] = true
		for way in WAYS:
			nav.focus(c, true)
			var to: Control = nav.next(c, way, all)
			if to != null and not seen.has(to):
				todo.append(to)
	var lost := all.filter(func(c: Control) -> bool: return is_instance_valid(c) and not seen.has(c))
	stops += all.size()
	_check(lost.is_empty(), "%s: %d of %d cannot be reached: %s" % [where, lost.size(), all.size(),
		", ".join(lost.slice(0, 5).map(func(c: Control) -> String: return "%s '%s' at %s" % [c.get_class(), c.get("text"), c.get_global_rect()]))])
	if todo.is_empty() and not all.is_empty():
		nav.focus(all[0], true)


## Walks to a control with the D-pad alone, as a player would.
func _walk_to(goal: Control, where: String) -> bool:
	for i in 80:
		if not is_instance_valid(goal):
			break
		if nav.current == goal:
			return true
		var way := _way_to(goal)
		if way == Vector2.ZERO:
			break
		await _press("up" if way == Vector2.UP else ("down" if way == Vector2.DOWN else ("left" if way == Vector2.LEFT else "right")))
	_fail("%s: the D-pad does not get there from %s" % [where, nav.current])
	return false


## The first push on the shortest way, or roughly in the right direction as long as the goal is out of sight.
func _way_to(goal: Control) -> Vector2:
	var from: Control = nav.current
	if from == null:
		return Vector2.ZERO
	var all: Array[Control] = nav.stops()
	var first: Dictionary = {from: Vector2.ZERO}
	var todo: Array[Control] = [from]
	while not todo.is_empty():
		var c: Control = todo.pop_front()
		for way in WAYS:
			var to: Control = nav.next(c, way, all)
			if to != null and not first.has(to):
				first[to] = way if c == from else first[c]
				if to == goal:
					return first[to]
				todo.append(to)
	return Vector2.DOWN if goal.get_global_rect().position.y > from.get_global_rect().position.y else Vector2.UP


## Writes with the on-screen keyboard, letter by letter.
func _write(text: String) -> void:
	var keys: Control = nav.scope()
	if keys == null or keys.get_script() != load("res://ui/pad/on_screen_keyboard.gd"):
		_fail("there are no letters to write '%s' with" % text)
		return
	for ch in text:
		if ch == " ":
			await _press("north")
			continue
		var to := Vector2i(-1, -1)
		for y in keys._keys.size():
			for x in keys._keys[y].size():
				if keys._keys[y][x].text.to_lower() == ch.to_lower():
					to = Vector2i(x, y)
		if to.x < 0:
			_fail("there is no key for '%s'" % ch)
			return
		while keys._at.y != to.y:
			await _press("down")
		while keys._at.x != to.x:
			await _press("right")
		await _press("south")


# --- The run ----------------------------------------------------------------------

func _bindings() -> void:
	for group: Array in bindings.ACTIONS:
		for a: Array in group[1]:
			_check(InputMap.has_action(a[0]), "%s is an action" % a[0])
			_check(bindings.conflicts(a[0]).is_empty(), "%s clashes with %s" % [a[0], bindings.conflicts(a[0])])
	_check(root.get_node("Ui").key("panel_realm") == "R" and root.get_node("Ui").key("back") == "Escape", "the keys are the usual ones")
	bindings.set_key("tool_road", 0, bindings.keys_of("home")[0])
	_check(bindings.conflicts("tool_road") == ["home"], "two actions on one key are noticed")
	bindings.set_button("pad_build", "west")
	_check(bindings.conflicts("pad_build") == ["pad_order"] and bindings.is_own("pad_build"), "and on one button")
	bindings.reset()
	_check(bindings.conflicts("tool_road").is_empty() and settings.value("bindings").is_empty(), "everything can be put back")
	for b: String in pad.BRANDS:
		for button: String in bindings.BUTTONS + ["l2", "r2", "dpad", "lstick", "rstick"]:
			_check(root.get_node("Ui").has_icon("pad/%s/%s" % [b, button]), "%s has a picture for %s" % [b, button])
	for n: Array in [["Xbox Wireless Controller", 0, "xbox"], ["DualSense Wireless Controller", 0, "playstation"], ["Nintendo Switch Pro Controller", 0, "nintendo"],
			["Something", 0x28de, "deck"], ["Unknown", 0, "xbox"]]:
		_check(pad.brand_of(n[0], n[1]) == n[2], "%s has the buttons of %s" % [n[0], n[2]])


func _title() -> void:
	_check(not pad.on and nav.current == null, "nothing has the focus while the mouse is in use")
	await _press("down")
	_check(pad.on, "a button is enough to switch to the gamepad")
	_check(root.get_node("Ui").keyed("<<Click|Press {nav_accept}>>") == "Press [i pad/xbox/south]", "prompts show buttons now")
	_held("title")
	await _all_reachable("title")
	for b: Button in main._menu._column.get_children():
		if b.text in ["Continue", "Quit"]:
			continue
		var name := b.text
		nav.focus(b)
		await _press("south")
		_check(main._menu._win != null, "%s opens" % name)
		await _all_reachable(name)
		if main._menu._win != null and nav.tabs_of(main._menu._win) != null:
			await _press("r1")
			await _all_reachable(name + ", next page")
			await _press("r1")
			await _all_reachable(name + ", page after that")
		await _press("east")
		_check(main._menu._win == null, "%s closes" % name)
		_held("title after " + name)
	# Text without a keyboard.
	nav.focus(main._menu._column.get_children().filter(func(b: Button) -> bool: return b.text == "New Solo Game")[0])
	await _press("south")
	var line: LineEdit = main._menu._win._world
	line.text = ""
	nav.focus(line)
	await _press("south")
	var keys: Control = nav.scope()
	_check(keys.get_script() == load("res://ui/pad/on_screen_keyboard.gd"), "a field opens the on-screen keyboard")
	await _press("south")
	await _press("right")
	await _press("south")
	await _press("north")
	await _press("south")
	await _press("west")
	_check(line.text == "Qw ", "it writes: '%s'" % line.text)
	await _press("start")
	_check(nav.scope() == main._menu._win and nav.current == line, "and gives the focus back")
	await _other_letters(line)
	await _press("east")
	# The mouse comes back.
	var move := InputEventMouseButton.new()
	move.pressed = true
	move.button_index = MOUSE_BUTTON_RIGHT
	move.position = Vector2(3, 3)
	Input.parse_input_event(move)
	Input.flush_buffered_events()
	await _frames(2)
	_check(not pad.on and nav.current == null, "a click ends the time of the gamepad")
	_check(root.get_node("Ui").keyed("<<Click|Press>> {panel_realm}") == "Click R", "and prompts show keys again")
	_check(root.gui_get_focus_owner() == null, "nothing keeps the focus")


## The letters of other languages, on the smallest screen too.
func _other_letters(line: LineEdit) -> void:
	var board: GDScript = load("res://ui/pad/on_screen_keyboard.gd")
	var say: GDScript = load("res://ui/core/say.gd")
	_check(board.letters_of("pt-BR") == "pt" and board.letters_of("en") == "" and board.letters_of("ja") == "", "a layout belongs to a language")
	var was := root.size
	for pair: Array in [["de", "größe über äcker"], ["fr", "ça gêne où l'œuvre naît"], ["es", "¿qué año, pingüino?"], ["pt", "ação, avó e pão"], ["pl", "zażółć gęślą jaźń"], ["ru", "съешь ещё этих булок"]]:
		var code: String = pair[0]
		if not (say.languages() as Dictionary).has(code):
			ClassDB.class_call_static("Words", "learn", 'msgid ""\nmsgstr ""\n"Language: %s\\n"\n"X-Name: Test\\n"\n"Plural-Forms: nplurals=1; plural=0;\\n"\n' % code)
		ClassDB.class_call_static("Words", "speak", code)
		_check(say.language() == code, "%s is spoken" % code)
		for r: String in board.LAYOUTS[code]:
			_check(r.length() <= 12, "a row for %s is not too wide" % code)
		line.text = ""
		nav.focus(line)
		await _press("south")
		await _write(pair[1])
		_check(line.text.to_lower() == pair[1], "%s is written on the screen: '%s'" % [code, line.text])
		var keys: Control = nav.scope()
		root.size = Vector2i(960, 540)
		await _frames(3)
		_check(Rect2(Vector2.ZERO, root.get_node("Ui").screen()).encloses(keys.get_global_rect()), "all letters for %s are on a small screen: %s" % [code, keys.get_global_rect()])
		root.size = was
		await _frames(3)
		if code == "ru":
			_check(keys._keys[1][0].text == "й", "Russian begins with its own letters")
			keys._keys[-1][1].pressed.emit()
			await _frames(3)
			_check(keys._keys[1][0].text == "q" and keys._keys[-1][1].text == "АБВ", "and can change to Latin ones")
			await _write("q7")
			_check(line.text.ends_with("q7"), "which write too")
			await _press("down")
			await _press("up")
			keys._keys[-1][1].pressed.emit()
			await _frames(3)
			_check(keys._keys[1][0].text == "й", "and back")
		await _press("east")
		_check(nav.scope() == main._menu._win, "the letters for %s go away" % code)
	ClassDB.class_call_static("Words", "speak", "ru")
	var code_line := LineEdit.new()
	code_line.set_meta("latin", true)
	var for_code: Control = board.new(code_line)
	_check(for_code._letters == "", "codes are typed with Latin letters")
	for_code.free()
	code_line.free()
	ClassDB.class_call_static("Words", "speak", "en")


## Changing what the buttons do, with the buttons themselves. Nobody may end up without a way to undo it.
func _rebinding() -> void:
	await _press("down")
	var gear: Button = main._menu._column.get_children().filter(func(b: Button) -> bool: return b.text == "Settings")[0]
	await _walk_to(gear, "title")
	await _press("south")
	var tabs: Control = nav.tabs_of(main._menu._win)
	for i in tabs.get_child_count():
		if tabs.selected == "controls":
			break
		await _press("r1")
	_check(tabs.selected == "controls", "the shoulder buttons get to the controls")
	await _frames(3)
	var page: Control = main._menu._win.find_children("*", "", true, false).filter(func(n: Node) -> bool:
		return n.get_script() == load("res://ui/menu/controls_page.gd"))[0]
	var cell: Button = page._rows["nav_accept"].cells[2]
	if not await _walk_to(cell, "controls"):
		return
	# A change of mind.
	var ask := func() -> void:
		await _press("south")
		_check(await _until(pad.catching), "a row waits for its new button")
	await ask.call()
	await _press("east")
	_check(not pad.catching() and bindings.button_of("nav_accept") == "south" and not bindings.is_own("nav_accept"), "back leaves the button as it was")
	_check(main._menu._win != null and nav.current == cell, "and does nothing else")
	await ask.call()
	pad._catch_until = 0
	await _frames(3)
	_check(not pad.catching() and not bindings.is_own("nav_accept"), "so does waiting")
	# What every window needs cannot be taken away.
	await _press("west")
	_check(bindings.button_of("nav_accept") == "south", "the button that presses cannot be cleared")
	await ask.call()
	await _press("west")
	_check(bindings.button_of("nav_accept") == "west" and bindings.button_of("nav_second") == "south", "two actions change places")
	_check(bindings.conflicts("nav_accept").is_empty(), "so that each keeps a button of its own")
	if await _walk_to(page._rows["nav_accept"].undo, "undo"):
		await _press("west")
	_check(bindings.button_of("nav_accept") == "south" and bindings.button_of("nav_second") == "west", "the new button undoes it all")
	_check(settings.value("bindings").is_empty(), "with nothing left over")
	await _press("east")
	_check(main._menu._win == null, "back still closes the settings")
	# Settings from before all this was looked after.
	settings._values["bindings"] = {"nav_accept": {"pad": ""}, "back": {"pad": "north"}, "nav_second": {"pad": "south"}}
	bindings._repair()
	bindings.apply()
	_check(bindings.button_of("nav_accept") == "south" and bindings.button_of("back") == "east" and bindings.conflicts("nav_accept").is_empty(),
		"a layout nobody could use is repaired")
	bindings.reset()


## The way to a friend, whose code is typed with the on-screen keyboard. Nobody answers: first for a long time, then at once.
func _with_a_code(win: Control) -> void:
	_check(win._tabs.selected == "code", "friends come first")
	await _walk_to(win._code, "join")
	await _press("south")
	await _write("7k3m-qx9d")
	_check(win._code.text == "7K3M-QX9D", "the code is written in capitals: %s" % win._code.text)
	var silent := TCPServer.new()
	silent.listen(0, "127.0.0.1")
	OS.set_environment("LILYPAD_SERVER", NOWHERE % silent.get_local_port())
	await _press("start")
	_check(await _until(func() -> bool: return main._overlay.visible), "the search for a friend can be seen")
	_check(main._overlay._title.text == "Looking for your friend's world", "and says what it is: %s" % main._overlay._title.text)
	await _frames(30)
	_held("looking for a friend")
	await _press("east")
	_check(not main._overlay.visible and game.connect_state() == "offline" and main._menu._win != null, "back gives up on it")
	silent.stop()
	OS.set_environment("LILYPAD_SERVER", NOWHERE % 1)
	await _walk_to(main._menu._win._code, "join")
	await _press("south")
	await _press("start")
	_check(await _until(func() -> bool: return main._notice != null), "that nobody answers is said")
	await _all_reachable("no such friend")
	_check(not main._notice._text.contains("127.0.0.1"), "without an address: %s" % main._notice._text)
	await create_timer(1.2).timeout
	await _choose_button(main._notice, "Change the code")
	_check(main._menu._win._code.text == "7K3M-QX9D" and nav.scope() == main._menu._win, "the code can be changed")
	await _all_reachable("join, code")
	await _press("r1")
	_check(main._menu._win._tabs.selected == "address" and main._menu._win._address.is_visible_in_tree(), "a shoulder button turns to addresses")


## Whoever wants to host a new world at once learns what that gives away, and can hide it.
func _before_hosting() -> void:
	OS.set_environment("LILYPAD_SERVER", NOWHERE % 1)
	main._menu._open(load("res://ui/menu/new_game.gd").new(main._menu))
	await _frames(5)
	var win: Control = main._menu._win
	await _walk_to(win._online._box, "new game")
	await _press("south")
	await _frames(3)
	var hide: Array = win.find_children("*", "CheckBox", true, false).filter(func(c: CheckBox) -> bool: return c.text == "Hide my IP address (slower)")
	_check(win._online.is_on() and hide.size() == 1 and hide[0].is_visible_in_tree(), "hosting comes with a choice")
	await _walk_to(hide[0], "new game")
	await _press("south")
	_check(bool(root.get_node("Settings").on("hide_ip_hosting")), "the address can be hidden")
	_check(not bool(root.get_node("Settings").on("hide_ip_joining")), "which means nothing for joining")
	await _press("south")
	await _all_reachable("new game, online")
	main._menu.close_window()
	await _frames(3)


## Hosting, with guests who are only made up. The real thing is in online.gd.
func _hosting() -> void:
	var hud: Node = main._hud
	OS.set_environment("LILYPAD_SERVER", "off")
	await _press("start")
	var off: Array = nav.scope().find_children("*", "Button", true, false).filter(func(b: Button) -> bool: return b.text == "Host online")
	_check(off.size() == 1 and off[0].disabled, "without a server nobody can host")
	_check(not hud.get_node("/root/Ui").tip_of(off[0]).is_empty(), "and is told why")
	await _all_reachable("menu, offline")
	await _press("start")
	OS.set_environment("LILYPAD_SERVER", NOWHERE % 1)
	await _press("start")
	await _choose_button(nav.scope(), "Host online")
	var win: Control = nav.scope()
	_check(win.get_script() == load("res://ui/hud/online_win.gd"), "hosting has a window")
	if win.get_script() != load("res://ui/hud/online_win.gd"):
		return
	await _all_reachable("hosting, not yet")
	await _walk_to(win._go, "hosting")
	await _press("south")
	_check(await _until(func() -> bool: return game.online().status == "retrying"), "nobody answers, and it goes on trying: %s" % [game.online()])
	_check(await _until(func() -> bool: return str(win._state.text).begins_with(game.online().reason) and str(win._state.text).contains("keeps trying by itself")), "which the window says: %s" % win._state.text)
	_held("hosting, once it has begun")
	var guests := [{"id": "a", "players": [{"name": "Agnes", "realm": "Oakhearth"}], "route": "direct", "ping_ms": 23, "gone": false}, {"id": "b", "players": [], "route": "relayed", "ping_ms": 140, "gone": false}]
	win.ask = func() -> Dictionary: return {"status": "online", "code": "7K3M-QX9D", "reason": "", "open": true, "hidden": false, "guests": guests}
	win._refresh()
	await _all_reachable("hosting")
	_check(win._rows.size() == 2 and win._rows["a"][1].text == "Agnes, ruler of Oakhearth" and win._rows["a"][2].text == "Connected directly, 23 ms", "guests are listed")
	_check(win._code.accessibility_name == "The code is 7, K, 3, M, Q, X, 9, D", "the code can be heard: %s" % win._code.accessibility_name)
	await _walk_to(win._cover, "hosting")
	await _press("south")
	_check(not win._code.text.contains("7") and win._code.accessibility_name == "The code is covered", "the code can be covered")
	await _press("south")
	_check(win._code.text == "7K3M-QX9D", "and shown again")
	await _walk_to(win._rows["b"][3], "hosting")
	await _press("south")
	_check(nav.current == win._rows["b"][3] and win._rows["b"][3].text == "Really remove?", "removing somebody takes two presses")
	guests.pop_front()
	win._refresh()
	await _frames(3)
	_check(nav.current == win._rows["b"][3], "whoever else leaves does not move the focus")
	win._say("The online server is too old to give out a new code.\nThe guest is gone.", true)
	await _all_reachable("hosting with an old server")
	win.ask = func() -> Dictionary: return game.online()
	win._say("")
	win._refresh()
	await _walk_to(win._stop, "hosting")
	await _press("south")
	_check(game.online().status == "off", "it can be stopped")
	_held("hosting no more")
	hud._close_all()
	await _frames(3)


## Walks to the button with this text and presses it.
func _choose_button(window: Control, text: String) -> void:
	var all: Array = window.find_children("*", "Button", true, false).filter(func(b: Button) -> bool: return b.text == text)
	if all.is_empty():
		_fail("there is no button '%s'" % text)
		return
	await _walk_to(all[0], text)
	await _press("south")
	await _frames(3)


## Somebody else's world: a server that does not answer, the lobby, and a line that breaks for a moment.
func _network() -> void:
	# The window looks the way it was used the last time.
	root.get_node("Settings").recent_servers.clear()
	root.get_node("Settings").put("join_by", "")
	await _before_hosting()
	var join: Button = main._menu._column.get_children().filter(func(b: Button) -> bool: return b.text == "Join Game")[0]
	await _walk_to(join, "title")
	await _press("south")
	var win: Control = main._menu._win
	await _with_a_code(win)
	if main._menu._win != win:
		win = main._menu._win
	# What was written comes back when writing is given up.
	await _walk_to(win._ruler, "join")
	await _press("south")
	var name: String = win._ruler.text
	await _write("ab")
	_check(win._ruler.text != name, "letters arrive in the field")
	await _press("east")
	_check(win._ruler.text == name and nav.scope() == win, "back takes them out again")
	await _walk_to(win._address, "join")
	await _press("south")
	while not win._address.text.is_empty():
		await _press("west")
	await _write("127.0.0.1:1")
	await _press("start")
	_check(await _until(func() -> bool: return main._notice != null), "nobody lives at that address, which is said")
	await _frames(2)
	_fresh()
	await _press("south")
	_check(main._notice != null and nav.scope() == main._notice, "a hasty press does not answer the message")
	await _pause(1.2)
	await _press("east")
	_check(main._notice != null and main._menu._win == win, "back does not close the window behind the message")
	await _all_reachable("no connection")
	var out: Button = main._notice.find_children("*", "Button", true, false).filter(func(b: Button) -> bool: return b.text == "Main menu")[0]
	await _walk_to(out, "no connection")
	await _press("south")
	await _frames(3)
	_check(main._notice == null and nav.scope() != null, "the message can be left")
	main._menu.close_window()

	# A world with friends in it.
	var host: Node = ClassDB.instantiate("GameClient")
	root.add_child(host)
	host.set_profile("Host", "aldermoor")
	host.start_solo(HOST, {"new": true, "seed": 7, "size": 128, "ai_civs": 0, "raiders": false, "open": true})
	var relay := Relay.new()
	root.add_child(relay)
	if not await _until(func() -> bool: return host.connect_state() == "playing" and not str(host.host_address()).is_empty()):
		_fail("nobody could be found to visit")
		return
	var port: int = relay.open(int(str(host.host_address()).get_slice(":", 1)))
	for visit in 2:
		main._join_server("127.0.0.1:%d" % port, "")
		if not await _until(func() -> bool: return main._lobby != null):
			_fail("the lobby never appeared")
			return
		await _frames(3)
		_fresh()
		await _press("south")
		_check(main._lobby != null and main._hud == null and game.connect_state() == "lobby", "a hasty press founds no realm")
		await _pause(1.2)
		await _all_reachable("lobby")
		if visit == 0:
			await _press("east")
			_check(main._lobby == null and main._menu != null and game.connect_state() == "offline", "back leaves the lobby")
	var found: Button = main._lobby._buttons[0]
	await _walk_to(found, "lobby")
	await _press("south")
	if not await _until(func() -> bool: return main._hud != null and not game.my_buildings("town_center").is_empty()):
		_fail("the realm next door never appeared")
		return
	await _pause(0.8)
	var hud: Node = main._hud
	# The line breaks while the player is busy.
	relay.cut = true
	await _press("south")
	relay.hang_up()
	_check(await _until(func() -> bool: return main._overlay.visible), "a break is noticed")
	var began := Time.get_ticks_msec()
	while Time.get_ticks_msec() - began < 1500:
		_fresh(200)
		await _press("south")
		await _press("east")
	_check(main._hud == hud and game.connect_state() != "offline", "whoever goes on pressing does not leave the game")
	relay.cut = false
	_check(await _until(func() -> bool: return game.connect_state() == "playing"), "the line is mended")
	await _frames(5)
	_check(main._hud == hud and not main._overlay.visible and nav.scope() == null, "and the buttons belong to the map again")
	main._leave()
	await _frames(3)
	host.leave()
	host.queue_free()
	relay.queue_free()
	await _frames(3)


func _opening() -> void:
	main._start_solo(SAVE, {"seed": 7, "size": 128, "ai_civs": 2, "raiders": false, "open": false})
	if not await _until(func() -> bool: return main._hud != null and not game.my_buildings("town_center").is_empty()):
		_fail("the game never appeared")
		return
	await _frames(10)
	var hud: Node = main._hud
	var view: Node = hud.view
	_check(pad.on, "the gamepad is still in use")
	_check(view.is_home(), "a game begins at the capital, not in a corner of the map: %s" % view.pad_tile())
	await _press("l3")
	await _until(func() -> bool: return view.is_home())
	await _frames(30)
	_check(pad.on and nav.scope() == null, "on the map the buttons belong to the map")
	_check(hud._research._bar.caption == "Pick one", "nobody is told to press keys: %s" % hud._research._bar.caption)
	var town: Dictionary = game.building(game.my_buildings("town_center")[0])
	var from: Vector2 = view.pad_tile()
	_stick(1.0, 0.0)
	await _frames(20)
	_stick(0.0, 0.0)
	_check(view.pad_tile().x > from.x + 0.5, "the stick moves the cursor")
	var level: int = view.zoom_level()
	_stick(0.0, 1.0, true)
	await _frames(3)
	_stick(0.0, 0.0, true)
	_check(view.zoom_level() == level - 1, "the other stick zooms")
	view.set_zoom_level(level)

	# A lumber camp from the shelf.
	await _press("north")
	_check(nav.scope() == hud._build, "the shelf opens")
	await _all_reachable("shelf")
	await _press("r1")
	_check(hud._build.open_category == "gathering", "shoulder buttons turn to the next drawer")
	_held("shelf")
	nav.focus(hud._build._cards["lumber_camp"])
	await _press("south")
	_check(hud._mode == "place:lumber_camp" and nav.scope() == null, "a card is taken in hand")
	var site: Vector2i = view.suggest_site("lumber_camp")
	await _go_to(site + Vector2i.ONE)
	var at: Vector2 = view.pad_tile()
	await _press("right")
	_check(Vector2i(view.pad_tile()) == Vector2i(at) + Vector2i.RIGHT, "the D-pad moves by one tile")
	await _press("left")
	for i in 30:
		if hud._spot_ok:
			break
		await _press(["left", "up", "right", "right", "down", "down", "left", "left"][i % 8])
	await _press("south")
	_check(await _until(func() -> bool: return not game.my_buildings("lumber_camp").is_empty()), "the lumber camp is built")
	_check(hud._mode == "place:lumber_camp", "and may be built again")
	await _press("r1")
	_check(hud._mode.begins_with("place:") and hud._mode != "place:lumber_camp", "shoulder buttons swap it for its neighbour")
	await _press("east")
	_check(hud._mode == "" and hud._build.open_category == "", "back puts everything away")

	# A road beside the hall, one press for each end.
	await _wheel("l2", "Roads")
	_check(hud._mode == "road", "the wheel hands out the road tool")
	var gate: Vector2i = (town.at as Vector2i) + Vector2i(-1, 4)
	await _go_to(gate)
	var start := Vector2i(view.pad_tile())
	await _press("south")
	_check(view.pad_drawing(), "one end is set")
	for i in 3:
		await _press("right")
	await _press("south")
	# What is under the cursor is only reported when it changes.
	var paved := func() -> bool:
		view.pad_nudge(Vector2i.LEFT if Vector2i(view.pad_tile()).x > start.x + 1 else Vector2i.RIGHT)
		return bool(hud._hover.get("road", false))
	_check(await _until(paved), "the road from %s is laid" % start)
	await _press("east")
	_check(not view.pad_drawing() and hud._mode == "road", "back lets go of the line first")
	await _press("east")
	_check(hud._mode == "", "and of the tool after that")

	# Squads.
	await _press("right")
	_check(hud._selection.has_units(), "the D-pad finds an idle squad")
	await _wheel("l2", "Explore")
	var scout: int = game.my_units("scout")[0]
	_check(await _until(func() -> bool: return game.unit(scout).activity == "exploring"), "the wheel gives orders")
	await _wheel("l2", "Stop")
	await _press("l3")
	await _frames(20)
	await _go_to((town.at as Vector2i) + Vector2i(6, 1))
	await _press("west")
	_check(await _until(func() -> bool: return game.unit(scout).activity == "moving"), "the order button sends them off")
	await _press("east")
	_check(not hud._selection.has_selection(), "back lets go of them")
	hud.view.focus_tile(Vector2i(game.unit(scout).pos))
	await _frames(5)
	await _press("r2")
	_check(hud._selection.has_units(), "a tap selects every squad in view")
	await _press("east")
	_check(hud._windows.is_empty(), "back does not open the menu")

	# The hall and its card.
	await _press("l1")
	await _frames(30)
	await _press("south")
	_check(hud._selection.has_selection(), "whatever is under the cursor can be selected")
	view.select_building(game.my_buildings("town_center")[0])
	await _frames(3)
	await _press("down")
	_check(nav.in_hud and hud._selection.is_ancestor_of(nav.current), "the D-pad goes into its card")
	await _all_reachable("screen")
	var train: Button = hud._selection._building._train_row.get_child(0)
	nav.focus(train)
	await _press("south")
	_check(await _until(func() -> bool: return not (game.building(game.my_buildings("town_center")[0]).detail.queue as Array).is_empty()), "a squad is trained")
	_held("card")
	# Renaming happens in a field that takes the place of the name.
	nav.focus(hud._selection._building._rename)
	await _press("south")
	await _frames(3)
	_check(nav.scope() != null and nav.scope().get_script() == load("res://ui/pad/on_screen_keyboard.gd"), "a town is renamed with the on-screen keyboard")
	await _press("east")
	_held("card after renaming")
	await _press("east")
	_check(nav.scope() == null and hud._selection.has_selection(), "back returns to the map, with the hall still selected")
	await _press("east")

	# Somebody who lives there, and their story.
	view.select_building(game.my_buildings("town_center")[0])
	await _frames(3)
	var faces := func() -> Array: return hud._selection._building.find_children("*", "Button", true, false).filter(func(b: Button) -> bool:
		return b.is_visible_in_tree() and b.get_parent().get_parent().get_script() == load("res://ui/folk/face_row.gd"))
	_check(await _until(func() -> bool: return not faces.call().is_empty()), "the hall shows who works there")
	await _press("down")
	nav.focus(faces.call()[0])
	await _press("south")
	await _frames(3)
	# The card has nothing to press before the server has told about them.
	_check(await _until(func() -> bool: return nav.current != null and hud._selection.is_ancestor_of(nav.current)), "the D-pad goes into the card of a citizen")
	await _all_reachable("citizen")
	nav.focus(hud._selection._person._buttons.get_child(1))
	await _press("south")
	_check(not hud._windows.is_empty(), "a life has a window")
	await _all_reachable("life")
	await _press("east")
	_held("citizen after reading")
	await _press("east")
	await _press("east")

	# Something to study, and something after that.
	await _wheel("back", "Technologies")
	_check(hud._panel_id == "tech", "the wheel opens windows")
	nav.focus(hud._windows[0]._nodes["agriculture"])
	await _press("south")
	var db: Node = root.get_node("Db")
	_check(await _until(func() -> bool: return db.own().researching == "agriculture"), "a technology is studied")
	nav.focus(hud._windows[0]._nodes["carpentry"])
	await _press("west")
	_check(await _until(func() -> bool: return (db.own().research_queue as Array).has("carpentry")), "the second button plans another")
	_check(db.own().researching == "agriculture", "without giving up the first")
	await _press("east")
	_check(hud._windows.is_empty() and nav.scope() == null, "and back to the map")


## What people do in windows, from the first press to the last.
func _errands() -> void:
	var hud: Node = main._hud
	var db: Node = root.get_node("Db")
	# Everybody can be talked to.
	var heard: Array[String] = []
	var listen := func(_from: String, _color: int, channel: String, text: String) -> void: heard.append("%s: %s" % [channel, text])
	game.connect("chat_received", listen)
	for i in 3:
		await _wheel("back", "Chat")
		_check(hud._chat.is_open, "the wheel opens the chat")
		await _pause(0.7)
		while hud._chat._channel != i:
			await _press("r2")
		await _write("hi")
		_check(hud._chat._input.text == "Hi", "letters arrive in the chat: '%s'" % hud._chat._input.text)
		await _press("start")
		var channel: String = hud._chat.CHANNELS[i]
		_check(await _until(func() -> bool: return heard.has(channel + ": Hi")), "%s can be talked to: %s" % [channel, heard])
		_check(not hud._chat.is_open and nav.scope() == null, "sending closes the chat")
	await _wheel("back", "Chat")
	await _press("east")
	_check(not hud._chat.is_open and nav.scope() == null and hud._windows.is_empty(), "back closes the chat, and nothing else")
	game.disconnect("chat_received", listen)
	await _wheel("back", "Players")
	_check(hud._players.visible, "the wheel shows who is here")
	await _press("east")
	_check(not hud._players.visible and hud._windows.is_empty(), "back puts the list away")

	await _hold(true)
	# Nobody has been met yet, so the window has to be told whom to show. The server's refusals prove that orders arrive.
	var refused: Array[String] = []
	var note := func(_seq: int, name: String, _why: String) -> void: refused.append(name)
	game.connect("command_failed", note)
	var other: int = game.civs().filter(func(c: Dictionary) -> bool: return int(c.id) != game.my_civ())[0].id
	await _wheel("back", "Diplomacy")
	var dip: Control = hud._windows[0]
	dip._selected = other
	dip._show()
	await _frames(4)
	var good: Control = nav.stops().filter(func(c: Control) -> bool: return str(c.get_meta("nav_id", "")) == "You give wood")[0]
	await _walk_to(good, "goods")
	for i in 3:
		await _press("south")
	_check(int(dip._give.get("wood", 0)) == 30, "three presses are thirty logs: %s" % dip._give)
	await _press("west")
	_check(int(dip._give.get("wood", 0)) == 20, "and one less with the other button")
	var send: Button = dip._detail.get_child(-1)
	await _walk_to(send, "goods")
	await _press("south")
	_check(dip._give.is_empty(), "the gift is on its way")
	while tabs_page(dip) != "agents":
		await _press("r1")
	var one := func(id: int, state: String) -> Dictionary: return {"id": id, "name": "Wren %d" % id, "face": 1, "quirk": "Hats.", "level": 1, "done": 0,
		"lessons": 2, "state": state, "by": other, "ransom": 5, "ticks_left": 500, "mission": "borrow", "town": 900, "place": "Elsewhere"}
	var agents: Dictionary = db.own().agents
	agents.most = 3
	agents.agents = [one.call(10, "working"), one.call(11, "captive"), one.call(12, "home")]
	dip._agents.refresh()
	await _frames(4)
	for a: Array in [[10, "recall_agent"], [11, "ransom_agent"]]:
		await _walk_to(dip._agents._cards[12].box, "agents")
		await _walk_to(dip._agents._cards[a[0]].act, "agents")
		_check(not nav.current.disabled, "%s can be pressed" % a[1])
		await _press("south")
	await _all_reachable("agents abroad")
	await _press("east")
	await _hold(false)
	for order: String in ["send_gift", "recall_agent", "ransom_agent"]:
		_check(await _until(func() -> bool: return refused.has(order)), "%s is asked for: %s" % [order, refused])
	game.disconnect("command_failed", note)

	# A decision that comes up in the middle of something else.
	await _hold(true)
	var id: String = db.list("dilemmas")[0].id
	hud.view.select_building(game.my_buildings("town_center")[0])
	await _frames(3)
	await _press("down")
	var lens: Button = hud._right.find_children("*", "Button", true, false).filter(func(b: Button) -> bool: return b.icon == root.get_node("Ui").icon("zoom_out"))[0]
	await _walk_to(lens, "screen")
	await _pause(0.7)
	await _press("south")
	db.own().dilemma = {"dilemma": id, "ticks_left": 900}
	hud._on_dilemma(id)
	await _frames(2)
	var win: Control = hud._dilemma
	_check(win != null, "a decision comes up")
	for i in 4:
		# Each press comes just before the window would listen.
		_fresh(200)
		var at := Time.get_ticks_msec()
		await _press("south")
		_check(nav._deaf_until >= at + nav.HASTE, "and makes it wait a little longer")
	_check(hud._dilemma == win and hud._windows.has(win), "going on pressing does not answer it")
	await _pause(1.0)
	await _press("south")
	_check(hud._dilemma == null, "a calm press does")
	db.own().dilemma = null
	hud._close_all()
	await _frames(3)
	while nav.scope() != null:
		await _press("east")
	await _press("east")
	await _hold(false)


func tabs_page(win: Control) -> String:
	return nav.tabs_of(win).selected


## Every window of the game, each of its pages, through focus alone.
func _windows() -> void:
	var hud: Node = main._hud
	await _wheel("back", "Technologies")
	for i in hud.PANELS.size():
		var id: String = hud._panel_id
		var tabs: Control = nav.tabs_of(hud._windows[0])
		var pages: int = tabs.get_child_count() if tabs != null else 1
		for n in pages:
			await _all_reachable("%s, page %d" % [id, n + 1])
			if pages > 1:
				await _press("r1")
				_held("%s after turning a page" % id)
		await _press("r2")
		_check(hud._panel_id != id, "the trigger turns from %s to the next window" % id)
	await _press("east")
	_check(hud._windows.is_empty(), "back closes the window")
	await _press("start")
	await _all_reachable("menu")
	await _press("start")
	_check(hud._windows.is_empty(), "the menu button closes the menu too")
	var db: Node = root.get_node("Db")
	var life: Dictionary = db.own().life
	var face := {"id": 0, "name": "Nan Copperpot", "face": 3, "trait": "dandy", "quirk": "Bows to cats.", "level": 2, "progress": 0.5, "town": life.towns[0].town,
		"loyalty": 60, "plea": null, "days_served": 4, "local": [{"text": "+8% culture", "good": true}], "realm": [{"text": "+4 happiness", "good": true}]}
	life.candidates = [face, face, face]
	life.candidates_ticks = 1200
	var trial := {"scenario": "ploughless", "elapsed": 12345, "value": 3, "medal": "silver", "world": "test", "over": true, "waves": 0, "next_wave": 0,
		"other": null, "beaten": false}
	var others: Dictionary = {
		"strangers": load("res://ui/life/governor_win.gd").new(), "faith": load("res://ui/belief/faith_win.gd").new(),
		"decision": load("res://ui/hud/dilemma_win.gd").new(db.list("dilemmas")[0].id), "result": load("res://ui/trial/result_win.gd").new(hud, trial, false, {}),
		"rules": load("res://ui/trial/trial_rules.gd").new(trial), "ending": load("res://ui/life/ending_win.gd").new(hud),
		"settings": load("res://ui/menu/settings_win.gd").new(),
		"life": load("res://ui/folk/life_win.gd").new(hud, {"id": 5, "name": "Agnes Marsh", "face": 4, "age": 44, "detail": {"nature": "curious", "job": "Smith",
			"fame": ["eldest"], "bonds": [], "tale": [{"tick": 9, "text": "Came for the market."}],
			"kin": [{"id": 6, "name": "Tom Cobb", "face": 31, "age": 45, "tie": "partner"}, {"id": 7, "name": "Joan Marsh", "face": 3, "age": 9, "tie": "child"}]}}),
		"notice": load("res://ui/menu/notice_win.gd").new("The end", "", [["Go on", func() -> void: pass, true], ["Leave", func() -> void: pass, false]] as Array[Array]),
	}
	for name: String in others:
		hud.open_window(others[name])
		await _all_reachable(name)
		others[name].close()
		await _frames(2)
	# Decisions come up by themselves, when a finger may be on its way to something else.
	await _pause(0.7)
	var surprise: Control = load("res://ui/hud/dilemma_win.gd").new(db.list("dilemmas")[0].id)
	hud.open_window(surprise)
	await _frames(2)
	_fresh()
	await _press("south")
	_check(hud._windows.has(surprise), "a decision is not taken by accident")
	surprise.close()
	await _frames(2)
	# Governors choose from a drop-down list, which gamepads cannot open.
	life.governors = [face]
	hud.open_realm("court")
	await _pause(0.7)
	var post: OptionButton = hud._windows[0]._page.get_child(0)._cards[0].post
	nav.focus(post)
	await _press("south")
	_check(nav.scope().get_script() == load("res://ui/pad/pick_list.gd"), "a drop-down list becomes a window")
	await _all_reachable("list")
	await _press("east")
	_check(nav.current == post, "and hands the focus back")
	hud._close_all()
	await _frames(2)
	nav.inspecting = true
	await _wheel("back", "Market")
	await _all_reachable("market, looking closer")
	nav.inspecting = false
	hud._close_all()
	await _frames(3)


## What nature is up to: the strip on the screen, the page behind it and the choices about its beasts, also in large letters.
func _wild() -> void:
	var wild: GDScript = load("res://ui/wild/wild.gd")
	_check(wild.awake(), "nature has a will of its own in this world")
	var other: int = game.civs().filter(func(c: Dictionary) -> bool: return int(c.id) != game.my_civ())[0].id
	var danger := func(id: int, kind: String, stage: String, ours: bool, aid: Array) -> Dictionary:
		return {"id": id, "kind": kind, "at": Vector2i(40, 40), "radius": 15.0, "stage": stage, "ticks_left": 500, "force": 3, "exposed": 14, "ready": 1,
			"ours": ours, "aid": aid}
	wild.pretend = {"wildness": "normal", "wind": 0.0, "weathered": 2, "helped": 1, "herds": {"deer": 7, "wolves": 4},
		"hazards": [danger.call(1, "flood", "omen", true, []), danger.call(2, "blizzard", "raging", true, []),
			danger.call(3, "wildfire", "aftermath", false, [{"to": other, "cost": {}, "sent": false}])],
		"legends": [{"legend": "lantern_stag", "fate": "wild", "by": null, "seen": 2, "last": Vector2i(30, 30), "here": false},
			{"legend": "auntie_fathom", "fate": "tamed", "by": game.my_civ(), "seen": 3, "last": Vector2i(50, 30), "here": true}]}
	for scale: float in [1.0, 1.25, 1.5]:
		await _letters(scale)
		var hud: Node = main._hud
		var at := " at %d%%" % roundi(scale * 100.0)
		hud._wild.refresh()
		await _frames(4)
		var strip: Control = hud._wild._strip
		_check(strip.visible and strip._rows.get_child_count() == 2, "the strip shows what is coming" + at)
		_fits(strip, "the strip" + at)
		await _press("down")
		_check(nav.in_hud, "the D-pad goes to what is on the screen" + at)
		nav.focus(strip._rows.get_child(0))
		_check(nav.current == strip._rows.get_child(0), "a danger on the strip can have the focus" + at)
		await _all_reachable("screen with dangers" + at)
		nav.focus(strip._rows.get_child(0))
		await _press("south")
		_check(hud._panel_id == "realm" and not hud._windows.is_empty(), "the strip opens its page" + at)
		if hud._windows.is_empty():
			continue
		await _all_reachable("the wild" + at)
		_fits(hud._windows[0], "the wild" + at)
		var page: Control = hud._windows[0]._page.get_child(0)
		var help: Button = page._parts[3].buttons[0][0]
		nav.focus(help, true)
		_check(nav.current == help, "help for a neighbour is within reach" + at)
		game.emit_signal("nature_updated")
		await _frames(3)
		_check(nav.current == help, "and stays there as the clocks run" + at)
		await _press("east")
		_check(hud._windows.is_empty(), "back closes the page" + at)
		for d: Dictionary in root.get_node("Db").list("dilemmas"):
			if not d.id in WILD_CHOICES:
				continue
			var choice: Control = load("res://ui/hud/dilemma_win.gd").new(d.id)
			hud.open_window(choice)
			await _all_reachable(d.id + at)
			_fits(choice, d.id + at)
			choice.close()
			await _frames(2)
	wild.pretend = {}
	await _letters(1.0)
	main._hud._wild.refresh()


## Everything about heroes with something of everything on it, by focus alone and in large letters. `_road` plays the real thing.
func _heroes() -> void:
	var heroes: GDScript = load("res://ui/heroes/heroes.gd")
	var made_up: GDScript = _made_up()
	var other: int = game.civs().filter(func(c: Dictionary) -> bool: return int(c.id) != game.my_civ())[0].id
	for scale: float in [1.0, 1.5]:
		await _letters(scale)
		var hud: Node = main._hud
		var at := " at %d%%" % roundi(scale * 100.0)
		heroes.pretend = made_up.world(game, other)
		await _wheel("back", "Heroes")
		var tabs: Control = nav.tabs_of(hud._windows[0])
		for n in 3:
			await _all_reachable("heroes, %s%s" % [tabs.selected, at])
			_fits(hud._windows[0], "heroes" + at)
			await _press("r1")
			_held("heroes after turning a page" + at)
		hud._close_all()
		await _frames(2)
		for w: Array in made_up.windows(hud, heroes.pretend):
			hud.open_window(w[1])
			await _all_reachable(str(w[0]) + at)
			_fits(w[1], str(w[0]) + at)
			(w[1] as Control).close()
			await _frames(2)
		await _on_the_road(hud, heroes, other, at)
		heroes.pretend = {}
		hud._road.refresh()
		hud._close_all()
	await _letters(1.0)


## From how it went to the next question, with somebody who presses too fast, and along with friends to the first fire.
func _on_the_road(hud: Node, heroes: GDScript, other: int, at: String) -> void:
	var trip: Dictionary = heroes.pretend.trips[0]
	hud._road.open_scene(int(trip.id))
	await _pause(0.7)
	trip.merge({"step": 2, "pages": [trip.pages[0], trip.pages[0]]}, true)
	hud._road._scene.refresh()
	await _pause(0.5)
	var told: Control = hud._road._scene
	_check(told.told(), "it tells how it went while the next question waits" + at)
	await _all_reachable("how it went" + at)
	await _press("south")
	var next: Control = hud._road._scene
	_check(next != null and next != told and not next.told(), "going on leads to the next question" + at)
	if next == null:
		return
	# Advice closes the window at once, so a press that slips through shows.
	trip.civ = other
	for i in 2:
		_fresh()
		await _press("south")
	_check(hud._road._scene == next, "which nobody answers by accident" + at)
	trip.civ = game.my_civ()
	await _pause(0.7)
	_held("the next question" + at)
	next.close()
	await _frames(2)
	var join: Dictionary = heroes.pretend.invites[1]
	var plan: Control = load("res://ui/heroes/plan_win.gd").new({"quest": join.quest, "depth": join.depth, "join": join.id, "party": join.party})
	hud.open_window(plan)
	await _all_reachable("joining friends" + at)
	# It opened without a press, and what is pressed at once is not meant for it.
	await _pause(0.7)
	await _choose("goes 1", "joining friends" + at)
	_check(plan._party == [1] and plan._why.text in ["", "You cannot pay for that yet."], "one friend may join those who look for the first fire%s: %s %s" % [at, plan._party, plan._why.text])
	plan.close()
	await _frames(2)


## A hero from the first word to the end of an expedition, with nothing but the gamepad. The world runs fast, and stands still
## while we walk through windows.
func _road() -> void:
	main._start_solo(ROAD, {"seed": 7, "size": 128, "ai_civs": 0, "raiders": false, "open": false, "wildness": "gentle", "lapse": 40})
	if not await _until(func() -> bool: return main._hud != null and not game.my_buildings("town_center").is_empty()):
		_fail("the road never began")
		return
	var hud: Node = main._hud
	var heroes: GDScript = load("res://ui/heroes/heroes.gd")
	var o := func() -> Dictionary: return heroes.own()
	# Places are found by looking around.
	await _frames(10)
	for i in 6:
		await _press("right")
		if hud._selection.has_units() and game.my_units("scout").has(hud._selection._units._ids[0]):
			break
	await _wheel("l2", "Explore")
	await _press("east")
	_check(await _until(func() -> bool: return not o.call().sites.is_empty()), "a scout finds an old place")
	_check(await _until(func() -> bool: return o.call().get("asking") != null), "somebody asks to be a hero")
	if o.call().get("asking") == null:
		return
	await _still(true)
	_check(hud._road._button.visible, "which can be seen at the top of the screen")
	await _clear_screen()
	await _wheel("back", "Heroes")
	var page: Control = hud._windows[0]._pages["band"]
	await _all_reachable("somebody at the door")
	_check(not page._hire.disabled, "the first hero is within our means")
	await _walk_to(page._hire, "heroes")
	await _press("south")
	_check(await _until(func() -> bool: return o.call().heroes.size() == 1), "they are welcome")
	_check(await _until(func() -> bool: return nav.stops().any(func(c: Control) -> bool: return str(c.get_meta("nav_id", "")).begins_with("hero "))), "and are on the list")
	_held("the list of heroes")
	while tabs_page(hud._windows[0]) != "roads":
		await _press("r1")
	var hero: Dictionary = o.call().heroes[0]
	var near: Array = o.call().sites.filter(func(s: Dictionary) -> bool: return not bool(s.spent) and str(s.needs).is_empty())
	near.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return int(a.way) < int(b.way))
	_check(not near.is_empty(), "there is an old place to go to")
	if near.is_empty():
		return
	await _choose("plan %s %d" % [near[0].quest, int(near[0].id)], "expeditions")
	var plan: Control = nav.scope()
	_check(plan.get_script() == load("res://ui/heroes/plan_win.gd"), "a place opens the plan")
	await _all_reachable("the plan")
	_check(plan._go.disabled, "nobody goes before somebody is chosen")
	await _choose("goes %d" % int(hero.id), "the plan")
	await _choose("kit ropes", "the plan")
	_check(plan._party == [int(hero.id)] and plan._kit == ["ropes"], "who goes and what they pack is ours to say")
	await _walk_to(plan._go, "the plan")
	await _press("south")
	_check(await _until(func() -> bool: return o.call().trips.size() == 1), "they set out")
	await _press("east")
	_check(hud._windows.is_empty(), "back closes the page")
	# Every scene is answered on the page that comes up by itself.
	var answered := 0
	while answered < 4:
		await _still(false)
		if not await _until(func() -> bool: return o.call().trips.is_empty() or not heroes.deciding().is_empty()):
			_fail("the road goes on for ever")
			return
		if o.call().trips.is_empty():
			break
		await _still(true)
		if hud._road._scene == null or nav.scope() != hud._road._scene:
			# Something else was open, or has come up since. The button at the top leads there.
			await _clear_screen()
			await _press("down")
			await _walk_to(hud._road._button, "screen")
			await _press("south")
		var scene: Control = hud._road._scene
		_check(scene != null, "a scene comes up")
		if scene == null:
			return
		_fresh()
		await _press("south")
		_check(scene._left != null, "and is not answered by accident")
		await _pause(0.8)
		await _all_reachable("a scene")
		await _choose("choice 0", "a scene")
		answered += 1
		_check(await _until(func() -> bool: return not is_instance_valid(scene) or scene._left == null), "and it tells how it went")
		if is_instance_valid(scene) and hud._windows.has(scene):
			await _pause(0.45)
			_held("how it went")
			await _press("south")
			_check(not is_instance_valid(scene) or not hud._windows.has(scene), "one press goes on")
	_check(answered > 0, "something happened on the way")
	_check(await _until(func() -> bool: return o.call().past.size() == 1), "the story is kept")
	await _still(true)
	await _clear_screen()
	await _wheel("back", "Heroes")
	while tabs_page(hud._windows[0]) != "roads":
		await _press("r1")
	await _choose("past %d" % int(o.call().past[0].tick), "expeditions")
	_check(nav.scope().get_script() == load("res://ui/heroes/tale_win.gd"), "and can be read again")
	await _all_reachable("the tale")
	hud._close_all()
	main._leave()
	await _frames(3)


## Stops the world or lets it go on.
func _still(on: bool) -> void:
	game.set_speed(0 if on else 1)
	await _until(func() -> bool: return (int(game.world().speed) == 0) == on)


## Puts away whatever came up by itself.
func _clear_screen() -> void:
	for i in 10:
		if nav.scope() == null:
			break
		await _pause(0.8)
		await _press("east" if main._hud._dilemma == null else "south")
	await _frames(3)
	_check(nav.scope() == null, "the screen is clear")


## Walks to what has this name and presses it.
func _choose(id: String, where: String) -> void:
	var there: Array = nav.stops().filter(func(c: Control) -> bool: return str(c.get_meta("nav_id", "")) == id)
	_check(not there.is_empty(), "%s: there is '%s' in %s" % [where, id, nav.scope().get_script().get_global_name() if nav.scope() != null else &"nothing"])
	if not there.is_empty() and await _walk_to(there[0], where):
		await _press("south")


## Another size of letters. The screen is made anew once the settings are closed.
func _letters(scale: float) -> void:
	main._hud.open_window(load("res://ui/menu/settings_win.gd").new())
	await _frames(2)
	settings.put("text_size", scale)
	await _frames(2)
	main._hud._close_all()
	await _frames(8)


## Nothing sticks out of the screen, and no line of text out of its window.
func _fits(what: Control, where: String) -> void:
	_made_up().arrive(what)
	var screen := root.get_visible_rect().grow(1.0)
	_check(screen.encloses(what.get_global_rect()), "%s fits on the screen: %s in %s" % [where, what.get_global_rect(), screen])


## Windows change under the fingers all the time. The focus must stay with what it was on, or as near as it gets.
func _refreshing() -> void:
	# A long story waits until somebody has read it.
	var story := "The ferry came back without a ferryman. ".repeat(17).strip_edges()
	game.notice.emit("good", story, Vector2i(-1, -1), "")
	game.notice.emit("info", "Something short.", Vector2i(-1, -1), "")
	await _frames(3)
	var news: Node = main._hud.notices
	var row: Control = news.get_children().filter(func(c: Node) -> bool: return c.get_meta("text") == story)[0]
	_check(not row.has_meta("fade") and news.get_child(0).has_meta("fade"), "only short news fades by itself")
	_check(row.size.y < 200.0, "it does not fill the screen: %s" % row.size)
	for i in 8:
		game.notice.emit("info", "More news, %d." % i, Vector2i(-1, -1), "")
	await _frames(3)
	_check(is_instance_valid(row) and not row.is_queued_for_deletion(), "other news does not push it out")
	_check(news.get_child(0).get_meta("text") == "More news, 7.", "and still comes through")
	pad.map.enter_hud(news)
	await _pause(0.8)
	if await _walk_to(row, "a long story"):
		await _press("south")
	var page: Control = nav.scope()
	_check(page != null and page.get_script() == load("res://ui/hud/read_win.gd") and page._text == story, "all of it is in a window of its own: %s, %s" % [page, main._hud._windows])
	await _all_reachable("a long story")
	await _press("east")
	_check(main._hud._windows.is_empty(), "which stays until it is closed")
	var hud: Node = main._hud
	for id: String in hud.PANELS:
		hud.toggle_panel(id)
		await _frames(4)
		var tabs: Control = nav.tabs_of(hud._windows[0])
		for n in (tabs.get_child_count() if tabs != null else 1):
			var some: Array[Control] = nav.stops()
			for c: Control in [some[some.size() / 2], some[-1]]:
				nav.focus(c, true)
				var where: Vector2 = c.get_global_rect().get_center()
				# As if everything had to be drawn anew.
				hud._windows[0].propagate_call("refresh")
				game.emit_signal("own_updated")
				game.emit_signal("civs_updated")
				await _frames(3)
				_held("%s after a refresh" % id)
				if is_instance_valid(nav.current):
					_check(nav.current.get_global_rect().get_center().distance_to(where) < 90.0, "%s: the focus stays where it was" % id)
				# And as if what had it were gone.
				if is_instance_valid(nav.current) and not nav.current is LineEdit:
					var gone: Control = nav.current
					gone.visible = false
					await _frames(3)
					_held("%s after losing a row" % id)
					gone.visible = true
			if tabs != null and is_instance_valid(tabs):
				tabs.step(1)
				await _frames(3)
				_held("%s on the next page" % id)
		hud._close_all()
		await _frames(2)


## The settings that are about comfort do what they say, and can be changed in the middle of a game.
func _comfort() -> void:
	var hud: Node = main._hud
	var ui: Node = root.get_node("Ui")
	settings.put("rest_in_windows", true)
	await _until(func() -> bool: return int(game.world().speed) > 0)
	hud.toggle_panel("realm")
	_check(await _until(func() -> bool: return int(game.world().speed) == 0), "the world can wait while a window is open")
	hud.toggle_panel("realm")
	_check(await _until(func() -> bool: return int(game.world().speed) == 1), "and goes on afterwards")
	# From one window to the next, and with the menu among them.
	await _press("start")
	_check(await _until(func() -> bool: return int(game.world().speed) == 0), "the menu stops the world")
	hud.open_window(load("res://ui/menu/settings_win.gd").new())
	await _pause(0.8)
	_check(int(game.world().speed) == 0, "which stays so in the settings")
	while not hud._windows.is_empty():
		await _press("east")
	_check(await _until(func() -> bool: return int(game.world().speed) == 1), "until the last of them closes")
	settings.put("rest_in_windows", false)
	settings.put("half_speed", true)
	hud.do_action("speed_down")
	_check(await _until(func() -> bool: return int(game.world().speed) == hud.HALF), "half speed is slower than the usual")
	var tick: int = game.world().tick
	_check(await _until(func() -> bool: return int(game.world().tick) > tick), "but not a pause")
	hud.do_action("speed_up")
	_check(await _until(func() -> bool: return int(game.world().speed) == 1), "faster is the usual speed again")
	settings.put("half_speed", false)
	settings.put("captions", true)
	hud._hear("sword_hit", Vector2(-50, 40))
	await _frames(1)
	_check(hud._captions.get_child_count() > 0 and hud._captions.get_child(-1).text.begins_with("[Blades clash, to the "), "sounds have captions")
	# The same sound again, once its line has gone.
	_check(await _until(func() -> bool: return hud._captions.get_child_count() == 0), "captions go away")
	hud._hear("sword_hit", Vector2(-50, 40))
	await _frames(1)
	_check(hud._captions.get_child_count() > 0, "and come back")
	hud._group_keys[3] = PackedInt32Array(game.my_units("scout"))
	hud._chat._on_chat("Agnes", 1, "world", "Remember this")
	for s: Array in [["text_size", 1.5], ["plain_font", true], ["high_contrast", true], ["palette", "red_green"], ["palette", "blue_yellow"], ["markers", true],
			["reduced_motion", true], ["reduced_flashing", true], ["tap_drag", true], ["ui_scale", 1.5]]:
		hud = main._hud
		hud.open_window(load("res://ui/menu/settings_win.gd").new())
		await _frames(2)
		settings.put(s[0], s[1])
		await _frames(2)
		_held("settings with %s" % s[0])
		hud._close_all()
		await _frames(4)
	_check(ui.theme.default_font_size > 16 and ui.GOOD != Color("b4d468"), "letters and colours are different now")
	hud = main._hud
	_check(hud._group_keys.has(3) and hud._chat._log.any(func(l: Dictionary) -> bool: return l.text == "Remember this"),
		"groups and what was said are still known in the new interface")
	for id: String in hud.PANELS:
		hud.toggle_panel(id)
		await _all_reachable("%s in large letters" % id)
		hud.toggle_panel(id)
		await _frames(1)
	for key: String in settings.DEFAULTS:
		settings.put(key, settings.DEFAULTS[key])
	await _frames(5)
	# With a mouse, lines and boxes can take two clicks instead of a drag.
	hud = main._hud
	var middle := Vector2(root.get_visible_rect().size * 0.5)
	await _click(middle)
	_check(not pad.on, "clicking puts the gamepad away")
	settings.put("tap_drag", true)
	hud.do_action("tool_wall")
	await _click(middle)
	_check(hud.view.pad_drawing(), "one click begins a wall")
	await _click(middle + Vector2(60, 0))
	_check(not hud.view.pad_drawing() and hud._mode == "wall", "the next one ends it")
	hud.view.cancel_mode()
	settings.put("tap_drag", false)
	hud.do_action("tool_wall")
	await _click(middle)
	_check(not hud.view.pad_drawing(), "without that, a click is a very short wall")
	hud.view.cancel_mode()
	hud.view.clear_selection()
	hud.do_action("home")
	await _frames(40)
	hud.view.set_zoom_level(1)
	await _frames(30)
	hud.do_action("box_select")
	await _click(Vector2(root.get_visible_rect().size) * Vector2(0.75, 0.6))
	_check(hud.view.pad_cancel() == false, "a click ends the selection box")
	# Without a gamepad, the arrow keys do the same for those who ask.
	settings.put("key_focus", true)
	pad.use_pad(false)
	main._hud.toggle_panel("help")
	await _frames(4)
	_check(nav.current == null, "nobody is walked through windows who has not begun to")
	for i in 2:
		var k := InputEventKey.new()
		k.keycode = KEY_DOWN
		k.physical_keycode = KEY_DOWN
		k.pressed = true
		Input.parse_input_event(k)
		Input.flush_buffered_events()
		await _frames(2)
	_held("help with arrow keys")
	_check(not pad.on, "and it is still a keyboard")
	settings.put("key_focus", false)
	main._hud._close_all()


func _click(at: Vector2) -> void:
	for down: bool in [true, false]:
		var b := InputEventMouseButton.new()
		b.button_index = MOUSE_BUTTON_LEFT
		b.pressed = down
		b.position = at
		b.global_position = at
		b.button_mask = MOUSE_BUTTON_MASK_LEFT if down else 0
		Input.parse_input_event(b)
		Input.flush_buffered_events()
		await _frames(2)


## A key of the keyboard, with the letter it writes.
func _key(code: Key, letter := "") -> void:
	for down: bool in [true, false]:
		var k := InputEventKey.new()
		k.keycode = code
		k.physical_keycode = code
		k.unicode = letter.unicode_at(0) if not letter.is_empty() else 0
		k.pressed = down
		Input.parse_input_event(k)
		Input.flush_buffered_events()
		await _frames(2)


# --- Helpers -----------------------------------------------------------------------

# --- Made by players ------------------------------------------------------------------

func _pick_in(box: Control, text: String) -> Button:
	for b: Button in box.find_children("*", "Button", true, false):
		if b.is_visible_in_tree() and (b.text == text or b.accessibility_name == text):
			return b
	_fail("there is no button '%s' in %s" % [text, box.get("title")])
	return null


## Walks to a button of the window on top and presses it.
func _do(text: String) -> void:
	await _frames(2)
	var b := _pick_in(nav.scope(), text)
	if b != null and await _walk_to(b, text):
		await _press("south")
		await _frames(3)


## Holds the brush down on the way from one tile to another.
func _stroke(from: Vector2i, to: Vector2i) -> void:
	await _go_to(from)
	_button("south", true)
	await _frames(2)
	await _go_to(to)
	_button("south", false)
	await _frames(3)


## Draws a map from nothing, plays on it, saves it, and then writes a scenario for it. All with the gamepad.
func _workshop() -> void:
	# The class is not known yet when this is compiled.
	var shop := func(what: String, args: Array = []) -> Variant: return ClassDB.class_call_static.callv(["Workshop", what] + args)
	for id: String in ["ab", "cd"]:
		shop.call("delete", ["map", id])
		shop.call("delete", ["scenario", id])
	await _press("down")
	await _do_title("Workshop")
	await _do("New map")
	await _all_reachable("a new map")
	var win: Control = nav.scope()
	nav.focus(win._name)
	await _press("south")
	await _write("ab")
	await _press("start")
	_check(win._name.text.to_lower() == "ab", "the map has a name: %s" % win._name.text)
	# Only bare land can be this small.
	if await _walk_to(win._land.button(""), "bare land"):
		await _press("south")
	for i in 4:
		if await _walk_to(win._wide.minus, "width"):
			await _press("south")
		if await _walk_to(win._high.minus, "height"):
			await _press("south")
	await _do("Begin")
	_check(await _until(func() -> bool: return main._editor != null), "the map editor opens")
	if main._editor == null:
		return
	var ed: Node = main._editor
	await _frames(10)
	var at := func(tile: Vector2i) -> Dictionary: return shop.call("look_at", [tile])
	var state := func() -> Dictionary: return shop.call("map_state")
	_check(state.call().w == 64 and state.call().h == 64, "a small one: %s" % state.call())
	_check(ed.findings.any(func(f: Dictionary) -> bool: return f.fatal), "without a starting place it cannot be played")
	# The cursor paints.
	await _wheel("l2", "Woods and deposits")
	_check(ed.tools.tool == "growth", "the wheel hands over a tool")
	await _wheel("r2", "3")
	_check(ed.tools.size_now == 3, "and a brush")
	await _stroke(Vector2i(26, 26), Vector2i(36, 26))
	var woods := 0
	for x in range(26, 37):
		woods += int(at.call(Vector2i(x, 26)).feature == "forest")
	_check(woods >= 4, "a stroke of the cursor plants woods: %d" % woods)
	_check(state.call().can_undo and not state.call().can_redo, "one that can be undone")
	await _press("l1")
	_check(at.call(Vector2i(30, 26)).feature == "none" and not state.call().can_undo, "all at once")
	await _press("r1")
	_check(state.call().can_undo and not state.call().can_redo, "and done again")
	# Everything around the map.
	await _press("north")
	_check(nav.in_hud, "north goes to the tools")
	await _all_reachable("the map editor")
	if await _walk_to(ed.tools._mirror.button("left_right"), "the mirror"):
		await _press("south")
	_check(state.call().symmetry == "left_right", "the mirror is on")
	await _press("east")
	_check(not nav.in_hud and main._editor == ed, "back leads to the map")
	# A map without a starting place is refused, and says why.
	await _wheel("back", "Try it out")
	_check(main._hud == null and main._editor == ed, "nobody can play on a map without a starting place")
	await _wheel("l2", "Starting places")
	await _go_to(Vector2i(16, 32))
	await _press("south")
	_check(state.call().starts == 2, "one press puts down a starting place, and the mirror another: %s" % state.call().starts)
	await _go_to(Vector2i(16, 32))
	await _press("west")
	_check(ed.tools.tool == "start", "west takes up what is there")
	await _wheel("l2", "Paint the ground")
	await _press("up")
	await _wheel("back", "How to draw a map")
	await _all_reachable("help for the map editor")
	await _press("east")
	await _wheel("back", "Name and description")
	await _all_reachable("about this map")
	await _press("east")
	await _wheel("back", "Make the land anew")
	await _all_reachable("make the land anew")
	await _press("east")
	_check(state.call().starts == 2 and not state.call().saved, "looking at windows changes nothing")
	await _press("start")
	await _all_reachable("the menu of the map editor")
	await _do("Save")
	_check(state.call().saved and state.call().id == "ab", "it is saved: %s" % state.call())
	# To play and back again.
	await _wheel("back", "Try it out")
	_check(await _until(func() -> bool: return main._hud != null and not game.my_buildings("town_center").is_empty()), "the map can be played at once")
	if main._hud == null:
		return
	_check(main._editor == null and game.lobby().get("map_size", 64) in [64, Vector2i(64, 64)], "on this very map")
	await _until(func() -> bool: return nav.scope() == null)
	await _press("start")
	await _do("Back to the workshop")
	_check(await _until(func() -> bool: return main._editor != null), "and back to the drawing board")
	if main._editor == null:
		return
	ed = main._editor
	await _frames(10)
	_check(state.call().saved and state.call().starts == 2, "where all is as it was")
	_check(game.list_saves().all(func(s: Dictionary) -> bool: return not str(s.name).contains("ab")), "nothing of it is kept")
	# Leaving with something unsaved asks first.
	await _wheel("l2", "Clear away")
	await _wheel("l2", "Woods and deposits")
	await _stroke(Vector2i(24, 40), Vector2i(28, 40))
	_check(not state.call().saved, "there is something new")
	await _press("start")
	await _do("Back to the Workshop")
	_check(main._editor == ed, "which would be lost")
	await _all_reachable("leave without saving")
	await _do("Save and leave")
	_check(await _until(func() -> bool: return main._editor == null and main._menu != null and main._menu._win != null), "back in the Workshop")
	await _frames(10)
	_check(main._menu._win._cards.has("ab"), "where the map is on the list")
	await _all_reachable("the workshop")
	await _write_scenario(shop)
	for id: String in ["ab", "cd"]:
		shop.call("delete", ["map", id])
		shop.call("delete", ["scenario", id])


## What is not saved survives whatever ends the program, and the hands of a painter who opens a wheel.
func _unsaved() -> void:
	var shop := func(what: String, args: Array = []) -> Variant: return ClassDB.class_call_static.callv(["Workshop", what] + args)
	var copies: GDScript = load("res://ui/workshop/recovery.gd")
	copies.drop_all()
	var quits: Array[int] = []
	main._quit = func() -> void: quits.append(1)
	var close := func() -> void: root.propagate_notification(Node.NOTIFICATION_WM_CLOSE_REQUEST)
	var asked := func() -> bool: return main._asking != null
	close.call()
	await _frames(2)
	_check(quits.size() == 1 and not asked.call(), "with nothing to lose the window simply closes")
	quits.clear()
	shop.call("new_map", [{"w": 64, "h": 64, "name": "ef"}])
	shop.call("describe_map", ["ef", "", "One\nTwo"])
	main._menu.edit_map.emit()
	_check(await _until(func() -> bool: return main._editor != null), "a new map lies on the desk")
	var ed: Node = main._editor
	await _frames(10)
	await _press("north")
	await _press("east")
	var at := func(tile: Vector2i) -> Dictionary: return shop.call("look_at", [tile])
	var state := func() -> Dictionary: return shop.call("map_state")
	# A wheel ends the stroke, and letting go of the brush afterwards goes nowhere.
	shop.call("take_tool", [{"tool": "ground", "what": "sand"}])
	await _go_to(Vector2i(30, 30))
	_button("south", true)
	await _frames(3)
	_check(at.call(Vector2i(30, 30)).terrain == "sand", "the brush paints")
	_button("l2", true)
	await _frames(3)
	_check(pad.map.wheel != null and not ed._pad._painting, "a wheel takes the brush off the map")
	_button("south", false)
	await _frames(2)
	# Let go of without a choice, the wheel stays until the back button.
	_button("l2", false)
	await _frames(3)
	await _press("east")
	_check(pad.map.wheel == null, "the wheel is gone")
	await _go_to(Vector2i(30, 38))
	_check(at.call(Vector2i(30, 38)).terrain != "sand", "it does not go on by itself")
	await _press("l1")
	_check(at.call(Vector2i(30, 30)).terrain != "sand", "and the stroke can be undone")
	# Lines stay lines in the window with the letters.
	await _wheel("back", "Name and description")
	# A window that opens by itself is deaf for a moment.
	await _pause(0.8)
	var about: Control = nav.scope()._about
	nav.focus(about)
	await _press("south")
	await _do("Save")
	_check(about.value() == "One\nTwo", "looking at a long text changes nothing: %s" % about.value().c_escape())
	nav.focus(about)
	await _press("south")
	nav.focus(nav.scope()._field)
	await _press("south")
	var keys: Control = nav.scope()
	while keys._at.y != keys._keys.size() - 1:
		await _press("down")
	while keys._keys[keys._at.y][keys._at.x].text != "New line":
		await _press("right")
	await _press("south")
	await _write("x")
	await _press("start")
	_check(about.value().to_lower() == "one\ntwo\nx", "the letters can begin a line: %s" % about.value().c_escape())
	await _press("east")
	_check(ed._windows.is_empty() and str(state.call().about).to_lower() == "one\ntwo\nx", "leaving the window keeps what was written: %s" % str(state.call().about).c_escape())
	# Every single click counts, also for those who draw lines with two of them.
	settings.put("tap_drag", true)
	shop.call("take_tool", [{"tool": "start"}])
	ed.view.focus_tile(Vector2i(32, 32))
	await _pause(1.0)
	for i in 4:
		var tile := Vector2(26 + (i % 2) * 12, 26 + (i / 2) * 12)
		var cam: Rect2 = ed.view.camera_rect()
		await _click(((tile + Vector2(0.5, 0.5) - cam.position) / cam.size * Vector2(root.size)).round())
		_check(state.call().starts == i + 1, "click %d puts down a starting place: %s" % [i + 1, state.call().starts])
	settings.put("tap_drag", false)
	# Four are too many for so small a map.
	await _press("north")
	await _press("east")
	for i in 3:
		await _press("l1")
	_check(state.call().starts == 1, "each click is undone by itself")
	# Closing the window.
	await _press("north")
	await _press("east")
	close.call()
	await _pause(0.8)
	_check(asked.call() and quits.is_empty(), "closing the window asks about a map that is not saved")
	await _all_reachable("close the window")
	close.call()
	await _do("Stay")
	_check(not asked.call() and quits.is_empty() and main._editor == ed, "and it can stay open")
	_check(FileAccess.file_exists(copies.PATH), "a copy is kept meanwhile")
	await _wheel("back", "Try it out")
	if await _until(func() -> bool: return main._hud != null and not game.my_buildings("town_center").is_empty()):
		await _until(func() -> bool: return nav.scope() == null)
		close.call()
		await _pause(0.8)
		_check(asked.call() and quits.is_empty(), "it asks while the map is tried out too")
		await _do("Stay")
		await _press("start")
		await _do("Back to the workshop")
		await _until(func() -> bool: return main._editor != null)
		await _frames(10)
	else:
		_fail("the map cannot be tried out: %s" % [main._editor.findings if main._editor != null else nav.scope()])
		return
	# As if the program had died and been started again.
	copies.keep()
	copies._ours = {}
	main._editor.leave_requested.emit()
	await _frames(10)
	_check(not shop.call("has_map"), "the desk is empty")
	await _pause(0.8)
	await _all_reachable("unsaved work")
	await _do("Go on with it")
	_check(await _until(func() -> bool: return main._editor != null), "the copy opens")
	await _frames(10)
	_check(state.call().starts == 1 and state.call().name == "ef" and not state.call().saved, "with all that was in it: %s" % state.call())
	close.call()
	await _pause(0.8)
	await _do("Leave it")
	_check(quits.size() == 1 and copies.found().is_empty() and not FileAccess.file_exists(copies.PATH), "who leaves it is not asked again")
	main._editor.leave_requested.emit()
	await _frames(10)
	_check(nav.scope() == main._menu._win, "nothing is offered now")
	# The same for a scenario.
	var table: GDScript = load("res://ui/workshop/scenario_editor.gd")
	main._menu._win.write("")
	await _frames(5)
	table.form.name = "gh"
	nav.scope()._changed()
	copies.keep()
	copies._ours = {}
	table.saved = true
	main._menu.open_workshop("scenario")
	await _pause(0.8)
	await _do("Go on with it")
	_check(nav.scope().get_script() == table and table.form.name == "gh" and not table.saved, "a scenario comes back as well")
	close.call()
	await _pause(0.8)
	_check(asked.call(), "and is asked about")
	await _do("Save and leave")
	_check(quits.size() == 2 and table.saved and table.id == "gh", "it is saved before the window closes: %s" % table.id)
	shop.call("delete", ["scenario", "gh"])
	main._menu.close_window()
	copies.drop_all()
	main._quit = _stay
	await _frames(5)


## The scenario editor with large letters, and with a keyboard that moves the focus.
func _long_words() -> void:
	var table: GDScript = load("res://ui/workshop/scenario_editor.gd")
	for sizes: Array in [[1.5, 1.25], [1.0, 1.5], [1.5, 1.0], [1.5, 1.5]]:
		settings.put("ui_scale", sizes[0])
		settings.put("text_size", sizes[1])
		await _frames(5)
		main._menu.open_workshop("scenario")
		main._menu._win.write("")
		await _frames(5)
		var win: Control = nav.scope()
		for i in 4:
			table.form.get_or_add("happening", []).append({"when": {"after_minutes": 5 + i}, "text": "Something happens.", "then": {"gives": {"gold": 10}}})
			table.form.get_or_add("realm", []).append({"name": "Realm %d" % i, "culture": "aldermoor"})
		await _press("right")
		for page: Array in table.PAGES:
			win._tabs.select(page[0])
			win._turn(page[0])
			await _frames(3)
			await _all_reachable("scenario %s at %s" % [page[0], sizes])
			for text: String in ["Add an event", "Add a realm"]:
				var add: Array = win._sheet.get_children().filter(func(c: Node) -> bool: return c is Button and c.text == text)
				if not add.is_empty():
					nav.focus(win._tabs.button(page[0]))
					await _walk_to(add[0], "%s at %s" % [text, sizes])
		table.saved = true
		main._menu.close_window()
		await _frames(3)
	settings.put("ui_scale", 1.0)
	settings.put("text_size", 1.0)
	settings.put("key_focus", true)
	await _frames(5)
	main._menu.open_workshop("scenario")
	main._menu._win.write("")
	await _frames(5)
	var win: Control = nav.scope()
	# No button opened it, so it might not listen yet.
	nav.keep()
	nav._deaf_until = 0
	await _key(KEY_DOWN)
	_check(not pad.on and pad.keys_on, "the keyboard moves the focus")
	var long: Control = win._sheet.find_children("*", "", true, false).filter(func(n: Node) -> bool: return n.get_script() == load("res://ui/workshop/long_text.gd"))[0]
	nav.focus(long)
	await _key(KEY_ENTER)
	_check(long._edit.has_focus(), "Enter begins to write")
	await _key(KEY_A, "a")
	await _key(KEY_ENTER)
	await _key(KEY_B, "b")
	await _key(KEY_SPACE, " ")
	await _key(KEY_UP)
	await _key(KEY_END)
	await _key(KEY_C, "c")
	_check(table.form.get("tagline") == "ac\nb", "a long text can be written with the keyboard: %s" % str(table.form.get("tagline")).c_escape())
	await _key(KEY_ESCAPE)
	_check(nav.scope() == win and nav.current == long and not long._edit.has_focus(), "Escape only leaves the text")
	await _key(KEY_ENTER)
	await _key(KEY_TAB)
	_check(nav.current != long and not long._edit.has_focus(), "Tab goes on from it")
	win._tabs.select("world")
	win._turn("world")
	await _frames(3)
	var list: Control = win._sheet.find_children("*", "OptionButton", true, false)[0]
	nav.focus(list)
	await _key(KEY_ENTER)
	_check(nav.scope().get_script() == load("res://ui/pad/pick_list.gd"), "Enter opens a list")
	await _key(KEY_ESCAPE)
	_check(nav.scope() == win and main._menu._win != null, "Escape closes the list and nothing else")
	settings.put("key_focus", false)
	table.saved = true
	main._menu.close_window()
	await _press("down")


func _do_title(text: String) -> void:
	var b: Button = main._menu._column.get_children().filter(func(c: Button) -> bool: return c.text == text)[0]
	if await _walk_to(b, "title"):
		await _press("south")
		await _frames(3)


## Chooses from a drop-down list.
func _choose_from(list: OptionButton, text: String) -> void:
	if list == null or not await _walk_to(list, "the list with %s" % text):
		return
	await _press("south")
	await _do(text)


func _write_scenario(shop: Callable) -> void:
	await _press("r1")
	await _do("New scenario")
	var win: Control = nav.scope()
	var table: GDScript = load("res://ui/workshop/scenario_editor.gd")
	_check(win.get_script() == table, "the scenario editor opens")
	if win.get_script() != table:
		return
	await _all_reachable("scenario, story")
	var name: LineEdit = win._sheet.find_children("*", "LineEdit", true, false)[0]
	nav.focus(name)
	await _press("south")
	for i in name.text.length():
		await _press("west")
	await _write("cd")
	await _press("start")
	_check(str(table.form.name).to_lower() == "cd", "it has a name: %s" % table.form.name)
	# A long text opens the letters as well.
	var long: Control = win._sheet.find_children("*", "", true, false).filter(func(n: Node) -> bool: return n.get_script() == load("res://ui/workshop/long_text.gd"))[0]
	if await _walk_to(long, "a long text"):
		await _press("south")
		nav.focus(nav.scope()._field)
		await _press("south")
		await _write("hi")
		await _press("start")
		await _do("Save")
		_check(str(table.form.get("tagline", "")).to_lower() == "hi", "a long text can be written: %s" % table.form.get("tagline"))
	await _press("r1")
	await _all_reachable("scenario, world")
	await _choose_from(win._sheet.find_children("*", "OptionButton", true, false)[0], "Ab" if shop.call("entry", ["map", "ab"]).name == "Ab" else "ab")
	_check(table.form.get("map") == "ab", "it is played on our map: %s" % table.form.get("map"))
	await _press("r1")
	await _all_reachable("scenario, realms")
	await _do("Add a realm")
	await _all_reachable("another realm")
	await _do("Done")
	_check(table.form.get("realm", []).size() == 1, "there is another realm")
	await _press("r1")
	await _all_reachable("scenario, goal")
	await _do("A race")
	_check(table.form.contest.kind == "race", "it is a race")
	await _all_reachable("scenario, a race")
	await _press("r1")
	await _do("Add an event")
	await _all_reachable("an event")
	var event: Control = nav.scope()
	var lists: Array = event.find_children("*", "OptionButton", true, false)
	await _choose_from(lists[lists.size() - 1], "It is left to chance")
	_check(table.form.happening[0].then.has("chance"), "chance has a hand in it: %s" % table.form.happening[0])
	await _all_reachable("an event with a chance")
	await _press("east")
	_check(nav.scope() == win, "back to the scenario")
	await _press("r1")
	await _all_reachable("scenario, check")
	await _until(func() -> bool: return not win._dirty)
	_check(win._problems.is_empty(), "nothing is wrong with it: %s" % [win._problems])
	await _do("Save")
	_check(table.saved and table.id == "cd", "it is saved as %s" % table.id)
	await _do("Try it out")
	_check(await _until(func() -> bool: return main._hud != null and not game.my_buildings("town_center").is_empty()), "the scenario can be played at once: %s" % nav.scope())
	if main._hud == null:
		return
	await _frames(10)
	for i in 5:
		if nav.scope() != null:
			await _press("east")
	await _press("start")
	await _do("Back to the workshop")
	_check(await _until(func() -> bool: return main._menu != null and nav.scope() != null and nav.scope().get_script() == table), "and back to the scenario")
	await _press("east")
	await _press("east")
	_check(main._menu._win == null, "and back to the title")


func _forget() -> void:
	for name: String in [SAVE, HOST, ROAD]:
		if game.list_saves().any(func(s: Dictionary) -> bool: return s.name == name):
			game.delete_save(name)


## See `made_up.gd`.
func _hold(on: bool) -> void:
	_check(await _made_up().hold(game, on), "the world %s" % ("waits for what is made up" if on else "goes on"))


## As if the window on top had come up just now, or as if it went on listening in `left` milliseconds, however long the frames since
## then were. A window that listened from the start still does.
func _fresh(left: int = nav.SURPRISE) -> void:
	nav.keep()
	var now := Time.get_ticks_msec()
	if nav._deaf_until > 0:
		nav._deaf_until = now + left
		nav._deaf_most = now + nav.PATIENCE
	var top: Control = nav.scope()
	if top != null and top.get_script() == load("res://ui/heroes/scene_win.gd"):
		top._since = now


## Waits by the clock that the interface reads. A timer of the scene tree also counts the frame before it, which may have been a long one.
func _pause(seconds: float) -> void:
	var end := Time.get_ticks_msec() + ceili(seconds * 1000.0)
	while Time.get_ticks_msec() < end:
		await process_frame


func _frames(n: int) -> void:
	for i in n:
		await process_frame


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


## Quitting by mistake would end this test, and it would look as if all was well.
func _stay() -> void:
	_fail("something quits the game")


func _finish() -> void:
	OS.remove_logger(errors)
	var broken := errors.found()
	print("pad: %d checks, %d stops visited, %d failures, %d script errors" % [checks, stops, failures.size(), broken.size()])
	for e in broken:
		printerr("  ", e)
	quit(0 if failures.is_empty() and broken.is_empty() else 1)


## From beside this script and not from res://, because the exported game that this also runs against has no tests in it.
func _made_up() -> GDScript:
	return load((get_script() as Script).resource_path.get_base_dir().path_join("made_up.gd"))
