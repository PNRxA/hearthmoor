extends Node
## Switches between the title screen, the map editor, the lobby and the running game as the connection changes.

const WORLD := "res://scenes/world.tscn"
## Seconds between two copies of a map or scenario that is not saved.
const KEEP_EVERY := 60.0

var _backdrop_layer: CanvasLayer
var _menu_root: Control
var _overlay: ConnectOverlay
var _menu: MainMenu
var _lobby: LobbyWin
var _notice: NoticeWin
var _world: Node
var _hud: Hud
## Where we are guests: at an address, or with a code. In a world of our own both are empty.
var _address := ""
var _code := ""
var _password := ""
## Whether our address is hidden from the friend whose code that is.
var _hidden := false
var _leaving := false
## The solo world being played: its name and options.
var _solo: Array = []
var _editor: MapEditor
## What is being tried out from the workshop: "map", "scenario" or "". Leaving the world goes back to it.
var _bench := ""
## Why the last choice in the lobby did not work.
var _refusal := ""
## The question whether to leave without saving, while it is open.
var _asking: CanvasLayer
var _quit := func() -> void: get_tree().quit()


func _ready() -> void:
	get_window().min_size = Vector2i(960, 540)
	get_tree().auto_accept_quit = false
	var clock := Timer.new()
	clock.wait_time = KEEP_EVERY
	clock.autostart = true
	clock.timeout.connect(Recovery.keep)
	add_child(clock)
	_menu_root = Ui.layer_root(20, self)
	_overlay = ConnectOverlay.new()
	Ui.layer_root(60, self).add_child(_overlay)
	_overlay.cancelled.connect(_leave)
	Game.state_changed.connect(_on_state)
	Game.connection_failed.connect(_on_failed)
	Game.lobby_received.connect(_on_lobby)
	Game.co_rule_pending.connect(func(civ: int) -> void:
		if _lobby != null:
			_overlay.close()
			_lobby.show_pending(civ))
	_show_menu()


func _exit_tree() -> void:
	get_tree().auto_accept_quit = true


# --- Closing the window -------------------------------------------------------

func _notification(what: int) -> void:
	if what == NOTIFICATION_WM_CLOSE_REQUEST and is_node_ready():
		# Nothing can be added to the tree while the news of it goes round.
		_ask_to_quit.call_deferred()


## Ends the program, but not before asking about a map or scenario that is not saved.
func _ask_to_quit() -> void:
	if _asking != null:
		return
	if _editor != null:
		_editor.settle()
	var lost := Recovery.unsaved()
	if lost.is_empty():
		_quit.call()
		return
	# The computer may be shutting down and not wait for an answer.
	Recovery.keep()
	var names := "\n".join(lost.map(Recovery.called))
	_ask(Say.t("Leave without saving?"), Say.t("What you have changed here since it was last saved would be lost:") + "\n" + names, [
		[Say.t("Stay"), Callable(), false],
		[Say.t("Leave it"), func() -> void:
			Recovery.drop_all()
			_quit.call(), false],
		[Say.t("Save and leave"), func() -> void:
			var trouble := Recovery.save_all()
			if trouble.is_empty():
				_quit.call()
			else:
				_ask(Say.t("It could not be saved"), trouble, [[Say.t("Back"), Callable(), true]] as Array[Array]), true]] as Array[Array])


## Over everything else, the letters of a gamepad included.
func _ask(title: String, text: String, actions: Array[Array]) -> void:
	var root := Ui.layer_root(107, self)
	_asking = root.get_parent()
	var dim := ColorRect.new()
	dim.color = Color(Ui.INK, 0.5)
	dim.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	root.add_child(dim)
	var w := NoticeWin.new(title, text, actions)
	Navigator.unasked(w)
	w.closed.connect(func() -> void:
		_asking.queue_free()
		_asking = null)
	root.add_child(w)
	Pad.nav.look_again()


## Where we are when no world is open: usually the title screen, but whoever tried out their own work goes back to it.
func _go_home() -> void:
	if _editor != null:
		return
	var bench := _bench
	_bench = ""
	if bench == "map" and Workshop.has_map():
		_open_editor()
		return
	_show_menu()
	if bench == "scenario":
		_menu.open_workshop("scenario", true)
		_menu.write_scenario()


func _show_menu() -> void:
	_clear_game()
	_clear_lobby()
	_show_backdrop()
	if _menu == null:
		_menu = MainMenu.new()
		_menu.start_solo.connect(_start_solo)
		_menu.join_server.connect(_join_server)
		_menu.join_code.connect(_join_code)
		_menu.edit_map.connect(_open_editor)
		_menu_root.add_child(_menu)


func _show_backdrop() -> void:
	if _backdrop_layer == null:
		_backdrop_layer = CanvasLayer.new()
		_backdrop_layer.layer = 5
		_backdrop_layer.add_child(Backdrop.new())
		add_child(_backdrop_layer)


func _clear_backdrop() -> void:
	if _backdrop_layer != null:
		_backdrop_layer.queue_free()
		_backdrop_layer = null


# --- The map editor ---------------------------------------------------------

## Shows the map that lies on the desk of the workshop.
func _open_editor() -> void:
	_clear_game()
	_clear_lobby()
	_clear_menu()
	_clear_backdrop()
	_world = (load(WORLD) as PackedScene).instantiate()
	add_child(_world)
	_add_editor()


func _add_editor() -> void:
	_editor = MapEditor.new(_world as Node2D)
	_editor.leave_requested.connect(func() -> void:
		_close_editor()
		Workshop.close_map()
		Recovery.keep()
		_show_menu()
		_menu.open_workshop("map"))
	_editor.try_requested.connect(func(opts: Dictionary) -> void:
		_close_editor()
		_show_backdrop()
		_start_solo("", opts))
	_editor.restyle_requested.connect(func() -> void:
		remove_child(_editor)
		_editor.queue_free()
		_add_editor())
	add_child(_editor)


func _close_editor() -> void:
	_editor.queue_free()
	_editor = null
	_clear_game()


# --- Worlds -------------------------------------------------------------------


func _start_solo(save_name: String, opts: Dictionary) -> void:
	_address = ""
	_code = ""
	_leaving = false
	if bool(opts.get("online", false)):
		opts["hide_ip"] = Settings.on("hide_ip_hosting")
	# Starting afresh returns to this world, which exists by then.
	var again := opts.duplicate()
	again.erase("new")
	_solo = [save_name, again]
	_bench = "" if not opts.has("draft") else ("scenario" if opts.has("draft_scenario") else "map")
	if not _bench.is_empty():
		# The trial could be the end of the program.
		Recovery.keep()
	Trials.enter(save_name, opts.has("new"), not _bench.is_empty())
	Game.set_profile(Settings.text("name"), Settings.text("culture"))
	Game.start_solo(save_name, opts)


func _join_server(address: String, password: String) -> void:
	_address = address
	_code = ""
	_password = password
	_bench = ""
	Trials.enter(address, false)
	_leaving = false
	Game.set_profile(Settings.text("name"), Settings.text("culture"))
	Game.connect_to(address, password)


## To a friend's world. The address that the code leads to is only a door in this computer, and nothing is ever kept or shown under
## that name.
func _join_code(code: String, password: String, hidden: bool = Settings.on("hide_ip_joining")) -> void:
	_address = ""
	_code = code
	_password = password
	_hidden = hidden
	_bench = ""
	Trials.enter("lilypad", false)
	_leaving = false
	Game.set_profile(Settings.text("name"), Settings.text("culture"))
	Game.join_code(code, password, hidden)


## Whether we play in a world of our own.
func _at_home() -> bool:
	return _address.is_empty() and _code.is_empty()


func _on_state(state: String) -> void:
	match state:
		"connecting":
			if _hud != null:
				var why := Say.t("The connection to your friend's world was lost. You will be back by yourself as soon as it answers.")
				if _code.is_empty():
					why = Game.reconnect_reason() + "\n" + Say.t("You will be back by yourself as soon as it answers.")
				_overlay.open(Say.t("Reconnecting"), true, why)
			elif not _code.is_empty():
				_overlay.open(Say.t("Looking for your friend's world"), false)
			else:
				_overlay.open(Say.t("Waking the world") if _at_home() else Say.t("Finding {address}", {address = _address}), false)
		"joining":
			_overlay.open(Say.t("Entering the realm") if _hud == null else Say.t("Reconnecting"), _hud != null)
		"lobby":
			_overlay.close()
		"playing":
			_overlay.close()
			_enter_game()
		"offline":
			_overlay.close()
			if _leaving or _hud == null:
				_go_home()


func _on_lobby(info: Dictionary) -> void:
	if not _address.is_empty():
		Settings.remember_server(_address, str(info.get("server_name", "")))
	elif not _code.is_empty():
		# Only servers keep their code. That of a friend is another one every time.
		var way: Dictionary = Game.connection()
		# The host's own key is the only name of theirs that nobody else can have.
		Trials.world = "lilypad:%s" % way["host"]
		if bool(way["lasting"]):
			Settings.remember_server(str(way["code"]), str(info.get("server_name", "")), true)
	if Game.connect_state() != "lobby":
		return
	if _hud != null:
		# Coming back to a realm whose screen is still up: no questions.
		Game.join("auto", -1)
		return
	if _lobby == null:
		_clear_menu()
		_lobby = LobbyWin.new(info)
		_lobby.chosen.connect(func(mode: String, civ: int) -> void: Game.join(mode, civ))
		_lobby.closed.connect(_leave)
		Navigator.unasked(_lobby)
		_menu_root.add_child(_lobby)
	else:
		_lobby.refresh(info)
	if not _refusal.is_empty():
		_lobby.show_message(_refusal, true)
		_refusal = ""


func _on_failed(reason: String) -> void:
	_overlay.close()
	if Game.connect_state() == "lobby":
		# The way in was refused, but the server is still there: `lobby_received` follows.
		_refusal = reason
		return
	if _hud == null:
		_go_home()
	if _notice != null:
		_notice.queue_free()
		_notice = null
	# What has become of the code that we joined with.
	var code_state := "" if _code.is_empty() else str(Game.code_state())
	var removed := code_state == "removed"
	var actions: Array[Array] = [[Say.t("Main menu"), _go_home, _at_home() or removed]]
	if _editor != null or _menu != null and _menu.in_workshop():
		actions = [[Say.t("Back to work"), _go_home, true]]
	match code_state:
		"removed":
			# Nobody knocks again where they were shown the door.
			pass
		"spent":
			# With the old code nobody will ever be found again.
			reason += "\n" + Say.t("Their world has another code each time it is hosted, so ask your friend for the new one.")
			actions.push_front([Say.t("Enter another code"), _ask_for_code.bind(""), true])
		"wrong":
			actions.push_front([Say.t("Change the code"), _ask_for_code.bind(_code), true])
		_:
			if not _code.is_empty():
				actions.push_front([Say.t("Change the code"), _ask_for_code.bind(_code), false])
			if not _at_home():
				actions.push_front([Say.t("Try again"), _join_again, true])
	var title := Say.t("Could not connect")
	if removed:
		title = Say.t("You were removed")
	elif _hud != null:
		title = Say.t("Connection lost")
	elif _at_home():
		title = Say.t("This world cannot be opened")
	_notice = NoticeWin.new(title, reason, actions)
	Navigator.unasked(_notice)
	var dim := ColorRect.new()
	dim.color = Color(Ui.INK, 0.5)
	dim.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_overlay.get_parent().add_child(dim)
	_notice.tree_exited.connect(dim.queue_free)
	_notice.closed.connect(func() -> void:
		_notice.queue_free()
		_notice = null)
	_overlay.get_parent().add_child(_notice)


## The password stays: it is usually the code that was wrong.
func _ask_for_code(code: String) -> void:
	_go_home()
	if _menu != null:
		_menu.open_join(code, _password)


## As before, whatever has been chosen for others since.
func _join_again() -> void:
	if _code.is_empty():
		_join_server(_address, _password)
	else:
		_join_code(_code, _password, _hidden)


func _enter_game() -> void:
	_clear_menu()
	_clear_lobby()
	if _hud != null:
		return
	_clear_backdrop()
	_world = (load(WORLD) as PackedScene).instantiate()
	add_child(_world)
	_add_hud()
	if _at_home() and str((Game.online() as Dictionary)["status"]) != "off":
		# Whoever asked to host now wants the code.
		var w := OnlineWin.new()
		Navigator.unasked(w)
		_hud.open_window(w)


func _add_hud() -> void:
	_hud = Hud.new(_world as Node2D)
	_hud.trial_run = not _bench.is_empty()
	_hud.leave_requested.connect(_leave)
	_hud.afresh_requested.connect(_start_afresh)
	_hud.restyle_requested.connect(_renew_hud)
	add_child(_hud)


## Makes the interface anew over the same world, in other letters or colours.
func _renew_hud() -> void:
	if _hud == null or not _hud._stale or not _hud._windows.is_empty():
		return
	var kept := _hud.keepsake()
	_hud.view.cancel_mode()
	remove_child(_hud)
	_hud.queue_free()
	_add_hud()
	_hud.recall(kept)


func _leave() -> void:
	_leaving = true
	Game.leave()
	_overlay.close()
	_go_home()


## Goes back into the same world, where a fallen ruler founds a new realm.
func _start_afresh() -> void:
	if not _bench.is_empty():
		# Nothing of it was kept, so there is no world to go back into.
		_leave()
		return
	if _at_home():
		# As it is by now, not as it was when the world was opened. Friends who are here have to join again.
		var again: Dictionary = _solo[1]
		again["open"] = Game.is_open()
		again["online"] = str((Game.online() as Dictionary)["status"]) != "off"
	_leave()
	if _at_home():
		_start_solo(str(_solo[0]), _solo[1] as Dictionary)
	else:
		_join_again()


func _clear_menu() -> void:
	if _menu != null:
		_menu.queue_free()
		_menu = null


func _clear_lobby() -> void:
	if _lobby != null:
		_lobby.queue_free()
		_lobby = null


func _clear_game() -> void:
	# A fanfare or the ending theme belongs to the world it was played in.
	Sound.hush_sting()
	if _hud != null:
		_hud.queue_free()
		_hud = null
	if _world != null:
		_world.queue_free()
		_world = null
