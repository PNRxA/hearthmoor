extends SceneTree
## One half of a real session between two games, through a Lilypad server on this computer. scripts/online.sh runs both.
## The arguments are "host" or "guest", and a directory in which the two leave each other notes.

const SAVE := "Online Test"
const TIMEOUT_MS := 90_000

# Untyped, like in ui.gd: the interface uses autoloads, which do not exist yet when this script is compiled.
var game: Node
var main: Node
var dir := ""
var failures := 0
var checks := 0
## The longest time that one frame has taken lately, in milliseconds.
var slowest := 0.0
var _last := 0


func _initialize() -> void:
	await process_frame
	game = root.get_node("Game")
	var args := OS.get_cmdline_user_args()
	dir = args[1]
	var settings: Node = root.get_node("Settings")
	settings.put("language", "en")
	settings.put("name", "Ana" if args[0] == "host" else "Bob")
	main = (load("res://scenes/main.tscn") as PackedScene).instantiate()
	root.add_child(main)
	await _frames(5)
	if args[0] == "host":
		await _host()
	else:
		await _guest()
	main.queue_free()
	await _frames(3)
	print("online: %d checks, %d failures" % [checks, failures])
	quit(0 if failures == 0 else 1)


func _process(_delta: float) -> bool:
	var now := Time.get_ticks_usec()
	if _last > 0:
		slowest = maxf(slowest, (now - _last) / 1000.0)
	_last = now
	return false


# --- The one who hosts ----------------------------------------------------------

func _host() -> void:
	main._start_solo(SAVE, {"new": true, "seed": 7, "size": 128, "ai_civs": 0, "raiders": false, "open": false, "online": true})
	if not _check(await _until(func() -> bool: return main._hud != null), "our world appears"):
		return
	await _frames(3)
	var win: Control = main._hud._windows.back()
	_check(win.get_script() == load("res://ui/hud/online_win.gd"), "the window with the code opens by itself")
	_check(await _until(func() -> bool: return game.online().status == "online" and win._code.text.length() == 9), "we get a code")
	_check(game.is_host() and game.is_hosting() and not game.is_open(), "it is still our world, and closed to the network around us")
	var code: String = win._code.text
	_leave_note("code", code)
	_check(await _until(func() -> bool: return _players() == ["Ana", "Bob"]), "Bob appears")
	_check(await _until(func() -> bool: return win._rows.values().any(func(r: Array) -> bool: return r.size() > 1 and str(r[1].text).begins_with("Bob, ruler of "))), "and is listed")
	var g: Dictionary = game.online().guests[0]
	_check(await _until(func() -> bool: return game.online().guests[0].route == "direct"), "with a direct way: %s" % g)
	await _read_note("bob_is_in")

	# Hosting is not to be felt.
	win.close()
	await create_timer(1.0).timeout
	slowest = 0.0
	await create_timer(3.0).timeout
	print("the slowest frame of three seconds: %.0f ms" % slowest)
	game.chat("world", "Welcome")
	await _read_note("bob_heard")

	slowest = 0.0
	main._leave()
	await _frames(3)
	print("leaving took %.0f ms" % slowest)
	_check(game.online().status == "off" and game.connect_state() == "offline", "leaving ends all of it")
	await _read_note("bob_is_home")

	# Another day, another code.
	main._start_solo(SAVE, {"online": true})
	_check(await _until(func() -> bool: return main._hud != null and game.online().status == "online"), "the world is online again")
	code = str(game.online().code)
	_leave_note("next_day", code)
	_check(await _until(func() -> bool: return _players() == ["Ana", "Bob"]), "and Bob finds it")
	await _read_note("bob_is_back")

	win = load("res://ui/hud/online_win.gd").new()
	main._hud.open_window(win)
	await _frames(5)
	var bin: Button = win._rows[str(game.online().guests[0].id)][3]
	bin.pressed.emit()
	_check(game.online().guests.size() == 1, "one press removes nobody")
	bin.pressed.emit()
	_check(await _until(func() -> bool: return game.online().guests.is_empty() and _players() == ["Ana"]), "two do")
	_check(await _until(func() -> bool: return game.online().status == "online" and not str(game.online().code).is_empty() and game.online().code != code), "the code is another one now")
	await _read_note("bob_is_out")
	_leave_note("new_code", str(game.online().code))
	await _read_note("bob_is_done")
	_check(_players() == ["Ana"], "nobody has slipped back in")
	main._leave()
	await _frames(3)

	# On the third day Ana hides everybody.
	var settings: Node = root.get_node("Settings")
	settings.put("hide_ip_hosting", true)
	main._start_solo(SAVE, {"online": true})
	_check(await _until(func() -> bool: return main._hud != null and game.online().status == "online"), "the world is online once more")
	win = main._hud._windows.back()
	_check(game.online().hidden and win._privacy.text.begins_with("You and your guests cannot find out"), "and says that it hides everybody: %s" % win._privacy.text)
	_leave_note("third_day", str(game.online().code))
	_check(await _until(func() -> bool: return _players() == ["Ana", "Bob"]), "Bob may come in again")
	await _read_note("bob_was_hidden")
	_check(game.online().guests.all(func(guest: Dictionary) -> bool: return guest.route == "relayed"), "and never had a direct way: %s" % [game.online().guests])
	main._leave()
	await _frames(3)

	# There is no hiding with an old Lilypad server, and no code that would promise it.
	OS.set_environment("LILYPAD_SERVER", FileAccess.get_file_as_string(dir + "/old_address").strip_edges())
	main._start_solo(SAVE, {"online": true})
	_check(await _until(func() -> bool: return main._hud != null and game.online().status == "retrying"), "an old server cannot hide us")
	win = main._hud._windows.back()
	win._refresh()
	_check(win._state.text.contains("needs an update") and win._state.text.contains("stop hosting") and not win._code_row.visible, "which is said, with a way out: %s" % win._state.text)
	win._stop.pressed.emit()
	for box: CheckBox in win._hide.find_children("*", "CheckBox", true, false):
		box.button_pressed = false
	win._go.pressed.emit()
	_check(await _until(func() -> bool: return game.online().status == "online" and not str(game.online().code).is_empty()), "without hiding it works: %s" % game.online())
	main._leave()
	await _frames(3)
	game.delete_save(SAVE)


# --- The one who joins ----------------------------------------------------------

func _guest() -> void:
	var code: String = await _read_note("code")
	await _join(code)
	if not _check(await _until(func() -> bool: return main._lobby != null), "the lobby appears"):
		return
	_nothing_local()
	main._lobby.chosen.emit("new", -1)
	if not _check(await _until(func() -> bool: return main._hud != null and not game.my_buildings("town_center").is_empty()), "our realm appears"):
		return
	_check(await _until(func() -> bool: return _players() == ["Ana", "Bob"]), "and Ana is there")
	_check(not game.is_host() and not game.is_hosting() and str(game.host_address()).is_empty(), "it is her world, not ours")
	_check(await _until(func() -> bool: return game.connection().route == "direct"), "the way is direct: %s" % game.connection())
	var way: Dictionary = game.connection()
	_check(way.way == "code" and way.code == code and not way.lasting, "we know how we got here: %s" % way)
	main._hud.open_menu()
	await _frames(3)
	var said: String = main._hud._windows.back()._way.text
	_check(said.begins_with("Connected directly, ") and not said.contains("hides"), "the menu says it: %s" % said)
	_check(_udp_sockets() > 0 or OS.get_name() != "Linux", "the way there has sockets of its own: %d" % _udp_sockets())
	main._hud._close_all()
	var civ: int = game.my_civ()
	var heard := [false]
	game.chat_received.connect(func(_a: Variant = null, _b: Variant = null, _c: Variant = null, text: Variant = null) -> void:
		heard[0] = heard[0] or str(text) == "Welcome")
	_leave_note("bob_is_in", "")
	_check(await _until(func() -> bool: return heard[0]), "Ana can be heard")
	_nothing_local()
	_leave_note("bob_heard", "")

	_check(await _until(func() -> bool: return main._notice != null), "Ana leaves, which is said: %s" % (main._notice._text if main._notice != null else ""))
	_check(not main._notice._text.contains("127.0.0.1"), "without an address")
	var offers := _buttons(main._notice)
	_check(offers.has("Enter another code") and not offers.has("Try again") and main._notice._text.contains("ask your friend for the new one"), "her code is used up, and we are told what to do: %s" % [offers])
	for b: Button in main._notice.find_children("*", "Button", true, false):
		if b.text == "Enter another code":
			b.pressed.emit()
	await _frames(3)
	_check(main._hud == null and main._menu._win != null and main._menu._win._code.text.is_empty(), "there is room for the new code")
	_leave_note("bob_is_home", "")

	# This time without telling Ana where we live.
	var next_day: String = await _read_note("next_day")
	await _join(next_day, true)
	_check(await _until(func() -> bool: return main._lobby != null), "there is a next day")
	main._lobby.chosen.emit("auto", -1)
	_check(await _until(func() -> bool: return main._hud != null and game.my_civ() == civ), "and our realm has waited")
	_nothing_local()
	# A direct way would have been found by now, as on the first day.
	await create_timer(3.0).timeout
	_check(await _until(func() -> bool: return game.connection().route == "relayed"), "through a relay, as we wanted: %s" % game.connection())
	_leave_note("bob_is_back", "")

	_check(await _until(func() -> bool: return main._notice != null), "being removed is said")
	_check(main._notice._text.contains("removed you from"), "in plain words: %s" % main._notice._text)
	_check(_buttons(main._notice) == ["Main menu"], "and leads nowhere but home: %s" % [_buttons(main._notice)])
	await create_timer(3.0).timeout
	_check(game.connect_state() == "offline", "nobody knocks again by themselves")
	_dismiss()
	await _join(next_day)
	_check(await _until(func() -> bool: return main._notice != null), "the old code is worth nothing: %s" % (main._notice._text if main._notice != null else ""))
	_dismiss()
	_leave_note("bob_is_out", "")
	await _join(await _read_note("new_code"))
	_check(await _until(func() -> bool: return main._notice != null or main._lobby != null), "the new one gets an answer")
	_check(main._lobby == null and main._notice != null and main._notice._text.contains("removed you"), "but not for somebody who was removed: %s" % (main._notice._text if main._notice != null else "let in"))
	_dismiss()
	_leave_note("bob_is_done", "")

	await _hidden_by_host()

	# Hosting is another matter.
	main._start_solo("Bob's", {"new": true, "seed": 7, "size": 128, "ai_civs": 0, "raiders": false, "open": false, "online": true})
	_check(await _until(func() -> bool: return main._hud != null and game.online().status == "online"), "we host as well")
	_check(not game.online().hidden, "and hide from nobody, as we were not asked")
	main._leave()
	await _frames(3)
	game.delete_save("Bob's")


## Ana hides everybody, and nobody has asked us. We must not have an address to give away at any moment.
func _hidden_by_host() -> void:
	var settings: Node = root.get_node("Settings")
	var code: String = await _read_note("third_day")
	_check(await _until(func() -> bool: return _udp_sockets() <= 0), "nothing is left of the days before")
	await _join(code)
	# What was seen on the way: sockets, and for how many frames in a row the words over the menu and the box behind them were behind.
	# The lobby may come so soon after the answer that there is no time to show either.
	var seen := [0, 0, 0]
	var late := [0, 0]
	var look := func() -> void:
		seen[0] = maxi(seen[0], _udp_sockets())
		var hides: bool = game.connection().host_hides
		var over: bool = main._overlay.visible and not (main._overlay._hidden.visible and main._overlay._hidden.text == "This host hides everyone's IP address.")
		var win: Control = main._menu._win if main._menu != null else null
		var box: bool = win != null and not (win._hide.disabled and win._hide.button_pressed and win._hidden.visible)
		late[0] = late[0] + 1 if hides and over else 0
		late[1] = late[1] + 1 if hides and box else 0
		seen[1] = maxi(seen[1], late[0])
		seen[2] = maxi(seen[2], late[1])
	process_frame.connect(look)
	_check(await _until(func() -> bool: return main._lobby != null), "the third day has a lobby")
	await _frames(3)
	_check(main._lobby.find_children("*", "Label", true, false).any(func(l: Label) -> bool: return l.text == "This host hides everyone's IP address."), "which says that everybody is hidden")
	main._lobby.chosen.emit("new", -1)
	_check(await _until(func() -> bool: return main._hud != null and game.connection().route == "relayed"), "the way is a relay")
	await create_timer(4.0).timeout
	_check(game.connection().route == "relayed" and game.connection().host_hides, "and stays one: %s" % game.connection())
	process_frame.disconnect(look)
	_check(seen[0] <= 0, "there was never a socket that has an address: %d" % seen[0])
	_check(seen[1] <= 2, "it was said while connecting, at once: %d frames" % seen[1])
	_check(seen[2] <= 2, "with the box ticked and locked, at once: %d frames" % seen[2])
	_check(not settings.on("hide_ip_joining") and not main._hidden, "but our own choice is what it was")
	main._hud.open_menu()
	await _frames(3)
	var said: String = main._hud._windows.back()._way.text
	_check(said.begins_with("Connected through a relay, ") and said.ends_with("\nThis host hides everyone's IP address."), "the menu says it: %s" % said)
	main._hud._close_all()
	_leave_note("bob_was_hidden", "")
	_check(await _until(func() -> bool: return main._notice != null), "Ana goes home")
	_dismiss()
	await _frames(3)
	main._menu.open_join()
	await _frames(3)
	var win: Control = main._menu._win
	_check(not win._hide.disabled and not win._hide.button_pressed and not win._hidden.visible, "and the next time it is up to us again")
	main._menu.close_window()


## How many UDP sockets this game has, or -1 where that cannot be seen. Without any there is no address that Lilypad could tell others.
func _udp_sockets() -> int:
	var fds := DirAccess.open("/proc/self/fd")
	if fds == null:
		return -1
	var all := {}
	for file: String in ["udp", "udp6"]:
		var f := FileAccess.open("/proc/self/net/" + file, FileAccess.READ)
		while f != null and not f.eof_reached():
			var parts := f.get_line().split(" ", false)
			if parts.size() > 9:
				all["socket:[%s]" % parts[9]] = true
	var n := 0
	for i in 1024:
		if all.has(fds.read_link("/proc/self/fd/%d" % i)):
			n += 1
	return n


## As a player would, except for the letters: those are in pad.gd.
func _join(code: String, hidden := false) -> void:
	main._menu.open_join()
	await _frames(3)
	var win: Control = main._menu._win
	win._code.text = code
	win._hide.button_pressed = hidden
	var began := Time.get_ticks_usec()
	win._join()
	# Only the first time, when Lilypad starts, there is anything to do.
	print("starting to look for the host took %.1f ms" % ((Time.get_ticks_usec() - began) / 1000.0))


## The address on this computer is nowhere to be found, and nothing is remembered that would be useless tomorrow.
func _nothing_local() -> void:
	var settings: Node = root.get_node("Settings")
	_check(settings.recent_servers.is_empty(), "a code that will change is not remembered: %s" % [settings.recent_servers])
	var trials: GDScript = load("res://ui/trial/trials.gd")
	_check(not str(trials.world).contains("127.0.0.1"), "and nothing is filed under an address here: %s" % trials.world)


func _buttons(win: Control) -> Array:
	return win.find_children("*", "Button", true, false).map(func(b: Button) -> String: return b.text)


func _dismiss() -> void:
	if main._notice == null:
		return
	for b: Button in main._notice.find_children("*", "Button", true, false):
		if b.text == "Main menu":
			b.pressed.emit()
			return


# --- Helpers --------------------------------------------------------------------

func _players() -> Array:
	var names: Array = game.players().map(func(p: Dictionary) -> String: return p.name)
	names.sort()
	return names


func _leave_note(name: String, text: String) -> void:
	# In one piece, or the other one reads half of it.
	var f := FileAccess.open("%s/%s.new" % [dir, name], FileAccess.WRITE)
	f.store_string(text)
	f.close()
	DirAccess.rename_absolute("%s/%s.new" % [dir, name], "%s/%s" % [dir, name])


func _read_note(name: String) -> String:
	var path := "%s/%s" % [dir, name]
	_check(await _until(func() -> bool: return FileAccess.file_exists(path)), "a note from the other side: %s" % name)
	return FileAccess.get_file_as_string(path)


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


func _check(ok: bool, what: String) -> bool:
	checks += 1
	if not ok:
		failures += 1
		printerr("FAILED: ", what)
	return ok
