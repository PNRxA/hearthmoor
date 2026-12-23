extends Node
## Switches between the title screen, the map editor, the lobby and the running game as the connection changes.

const WORLD := "res://scenes/world.tscn"

var _backdrop_layer: CanvasLayer
var _menu_root: Control
var _overlay: ConnectOverlay
var _menu: MainMenu
var _lobby: LobbyWin
var _notice: NoticeWin
var _world: Node
var _hud: Hud
var _address := ""
var _password := ""
var _leaving := false
## The solo world being played: its name and options.
var _solo: Array = []
var _editor: MapEditor
## What is being tried out from the workshop: "map", "scenario" or "". Leaving the world goes back to it.
var _bench := ""
## Why the last choice in the lobby did not work.
var _refusal := ""


func _ready() -> void:
	get_window().min_size = Vector2i(960, 540)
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
		_menu.open_workshop("scenario")
		_menu.write_scenario()


func _show_menu() -> void:
	_clear_game()
	_clear_lobby()
	_show_backdrop()
	if _menu == null:
		_menu = MainMenu.new()
		_menu.start_solo.connect(_start_solo)
		_menu.join_server.connect(_join_server)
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
	_leaving = false
	# Starting afresh returns to this world, which exists by then.
	var again := opts.duplicate()
	again.erase("new")
	_solo = [save_name, again]
	_bench = "" if not opts.has("draft") else ("scenario" if opts.has("draft_scenario") else "map")
	Trials.enter(save_name, opts.has("new"), not _bench.is_empty())
	Game.set_profile(Settings.text("name"), Settings.text("culture"))
	Game.start_solo(save_name, opts)


func _join_server(address: String, password: String) -> void:
	_address = address
	_password = password
	_bench = ""
	Trials.enter(address, false)
	_leaving = false
	Game.set_profile(Settings.text("name"), Settings.text("culture"))
	Game.connect_to(address, password)


func _on_state(state: String) -> void:
	match state:
		"connecting":
			if _hud != null:
				_overlay.open("Reconnecting", true, Game.reconnect_reason() + ". You will be back by yourself as soon as it answers.")
			else:
				_overlay.open("Waking the world" if _address.is_empty() else "Finding %s" % _address, false)
		"joining":
			_overlay.open("Entering the realm" if _hud == null else "Reconnecting", _hud != null)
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
	var retry := func() -> void:
		if _address.is_empty():
			_go_home()
		else:
			_join_server(_address, _password)
	var actions: Array[Array] = [["Main menu", _go_home, _address.is_empty()]]
	if _editor != null or _menu != null and _menu.in_workshop():
		actions = [["Back to work", _go_home, true]]
	if not _address.is_empty():
		actions.push_front(["Try again", retry, true])
	_notice = NoticeWin.new("Connection lost" if _hud != null else ("This world cannot be opened" if _address.is_empty() else "Could not connect"), reason, actions)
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


func _enter_game() -> void:
	_clear_menu()
	_clear_lobby()
	if _hud != null:
		return
	_clear_backdrop()
	_world = (load(WORLD) as PackedScene).instantiate()
	add_child(_world)
	_add_hud()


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
	_leave()
	if _address.is_empty():
		_start_solo(str(_solo[0]), _solo[1] as Dictionary)
	else:
		_join_server(_address, _password)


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
