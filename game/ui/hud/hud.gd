class_name Hud
extends Node
## The in-game interface: owns every widget and window, routes hotkeys, and links the UI to the WorldView.

signal leave_requested
## The realm has fallen and its ruler wants another go in the same world.
signal afresh_requested

## Stops closer than this cannot trade; the same as MIN_ROUTE in the simulation.
const MIN_ROUTE := 12.0
const PANELS := {
	"tech": ["research", "panel_tech", "Technologies ({panel_tech})\nPlan what your scholars study."],
	"realm": ["crown", "panel_realm", "Realm ({panel_realm})\nEconomy, laws, towns and governors."],
	"market": ["market", "panel_market", "Market ({panel_market})\nBuy, sell and run trade routes."],
	"diplomacy": ["diplomacy", "panel_diplomacy", "Diplomacy ({panel_diplomacy})\nNeighbours, deals and wars."],
	"chronicle": ["score", "panel_chronicle", "Chronicle ({panel_chronicle})\nWho leads, our saga, and the story of the world."],
	"help": ["help", "panel_help", "Help (F1)\nHow everything works."],
}
const FX_SOUNDS := {
	"built": "build_complete", "destroyed": "building_destroyed", "unit_died": "unit_death", "house_upgraded": "house_upgrade",
	"town_founded": "town_founded", "coins": "coins",
}
const EDGE := 8.0
const TOP := 62.0

## The `WorldView` in world.tscn.
var view: Node2D
var notices: Notices
var banner: EventBanner

var _sea := SeaWatch.new()
var _root: Control
var _win_root: Control
## Above the windows: short messages.
var _top_root: Control
var _left: VBoxContainer
var _right: VBoxContainer
var _research: ResearchWidget
var _goals: Objectives
var _selection: SelectionPanel
var _chat: Chat
var _build: BuildBar
var _map: Minimap
var _overlays: OverlayMenu
var _players: PlayerList
var _popups: Popups
var _prompt: PanelContainer
var _prompt_text: Rich
var _toasts: VBoxContainer
var _shortcuts: Dictionary = {}
var _badges: Dictionary = {}
var _windows: Array[Win] = []
var _panel_id := ""
var _dilemma: DilemmaWin
var _mode := ""
var _target: Callable
var _speed_before := 1
var _idle_at := 0
## Control groups live in the WorldView; this only remembers who was put into each, by key.
var _group_keys: Dictionary = {}
var _spot_ok := false
var _player_count := 0
var _dancing := true
var _fallen := false
var _units_known := -1
var _court_known := -1
var _hover: Dictionary = {}
## What `Game.civs()` last said, by id.
var _civs: Dictionary = {}


func _init(world_view: Node2D) -> void:
	view = world_view


func _ready() -> void:
	# First of all listeners, so that everyone else sees fresh data.
	Game.civs_updated.connect(func() -> void: _civs.clear())
	_root = Ui.layer_root(10, self)
	_win_root = Ui.layer_root(15, self)
	_top_root = Ui.layer_root(18, self)
	banner = EventBanner.new()
	_build_left()
	_build_right()
	_build = BuildBar.new(self)
	_build.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_root.add_child(_build)
	_build_center()
	_root.add_child(TopBar.new(self))
	_players = PlayerList.new(self)
	_root.add_child(_players)
	_root.add_child(PlacementTip.new(self))
	_root.add_child(banner)
	view.mode_changed.connect(_on_mode)
	view.target_picked.connect(_on_target)
	view.hover_changed.connect(func(info: Dictionary) -> void: _hover = info)
	view.placement_info.connect(func(valid: bool, _reason: String, _detail: String) -> void: _spot_ok = valid)
	Game.command_failed.connect(func(_seq: int, _name: String, reason: String) -> void: toast(reason))
	Game.dilemma_received.connect(_on_dilemma)
	Game.own_updated.connect(_refresh_badges)
	Game.era_began.connect(_on_era)
	Game.tech_completed.connect(func(_id: String) -> void:
		Sound.play("research_complete"))
	Game.fx.connect(_on_fx)
	view.sound.connect(_hear)
	Game.own_updated.connect(_listen_for_news)
	Game.notice.connect(_on_notice)
	Game.players_updated.connect(_on_players)
	Game.world_updated.connect(_update_mood)
	Game.civs_updated.connect(_update_mood)
	Game.civs_updated.connect(_check_fallen)
	Settings.changed.connect(_apply_option)
	for key: String in ["edge_scroll", "screen_shake", "weather", "grid", "show_health"]:
		_apply_option(key)
	Ui.scale_changed.connect(func() -> void:
		layout()
		_make_room())
	layout()
	_update_mood()
	var listen := Timer.new()
	listen.wait_time = 4.0
	listen.autostart = true
	listen.timeout.connect(_update_ambience)
	add_child(listen)
	if Db.own().get("dilemma") is Dictionary:
		open_dilemma.call_deferred()


# --- Layout -----------------------------------------------------------------

func _build_left() -> void:
	_left = Ui.vbox(6)
	_root.add_child(_left)
	_research = ResearchWidget.new(self)
	_research.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	_goals = Objectives.new()
	_goals.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	_chat = Chat.new()
	_selection = SelectionPanel.new(self)
	_selection.minimum_size_changed.connect(func() -> void: layout.call_deferred())
	for c: Control in [_research, _goals, Ui.spacer(), _chat, _selection]:
		_left.add_child(c)


func _build_right() -> void:
	_right = Ui.vbox(6)
	_root.add_child(_right)
	var row := Ui.hbox(2)
	for id: String in PANELS:
		var spec: Array = PANELS[id]
		var b := Ui.button("", str(spec[0]), toggle_panel.bind(id), "IconButton")
		Ui.tip(b, Ui.keyed(str(spec[2])))
		row.add_child(b)
		_shortcuts[id] = b
		var dot := Ui.img(Ui.icon("info"), 16)
		dot.position = Vector2(26, -2)
		dot.visible = false
		b.add_child(dot)
		_badges[id] = dot
	var bar := PanelContainer.new()
	bar.add_theme_stylebox_override("panel", ThemeBuilder._pad(Ui.panel("dark"), 6, 5, 6, 6))
	bar.add_child(row)
	bar.size_flags_horizontal = Control.SIZE_SHRINK_END
	_right.add_child(bar)
	notices = Notices.new(self)
	notices.size_flags_horizontal = Control.SIZE_SHRINK_END
	_right.add_child(notices)
	_right.add_child(Ui.spacer())
	_overlays = OverlayMenu.new(self)
	_overlays.size_flags_horizontal = Control.SIZE_SHRINK_END
	_right.add_child(_overlays)
	var tools := Ui.hbox(2)
	tools.alignment = BoxContainer.ALIGNMENT_END
	for t: Array in [
		["home", "Home ({home})\nFly to your capital.", func() -> void: view.focus_home()],
		["zoom_out", "Map size\nSwitch between nearby land and the whole world. The wheel zooms too.", func() -> void: _map.toggle_zoom()],
		["overlay", "Overlays ({overlay})\nColour the map by fertility, borders or services.", func() -> void: _overlays.visible = not _overlays.visible],
		["ping", "Ping (Alt + click)\nPoint something out to allies and co-rulers.", _ping],
		["chat", "Chat (Enter)", _open_chat],
		["players", "Players (hold Tab)", _toggle_players],
	]:
		var b := Ui.button("", str(t[0]), t[2] as Callable, "SmallButton")
		Ui.tip(b, Ui.keyed(str(t[1])))
		tools.add_child(b)
	_right.add_child(tools)
	_map = Minimap.new(self)
	_map.size_flags_horizontal = Control.SIZE_SHRINK_END
	_right.add_child(_map)


func _build_center() -> void:
	_toasts = Ui.vbox(4)
	_prompt_text = Rich.new()
	_prompt = Ui.box("TipPanel", _prompt_text)
	_prompt.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	_prompt.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_prompt.visible = false
	_toasts.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_toasts.alignment = BoxContainer.ALIGNMENT_END
	_top_root.add_child(_toasts)
	_build.add_child(_prompt)
	_build.move_child(_prompt, 0)
	_popups = Popups.new(self)
	_popups.set_anchors_and_offsets_preset(Control.PRESET_TOP_WIDE)
	_popups.offset_top = TOP + 4.0
	_root.add_child(_popups)


func layout() -> void:
	var s := Ui.screen()
	var tight := s.x < 1000.0
	var w := 296.0 if tight else 336.0
	_left.position = Vector2(EDGE, TOP)
	_left.custom_minimum_size.x = w
	_left.size = Vector2(w, s.y - TOP - EDGE)
	_research.custom_minimum_size.x = 210.0 if tight else 250.0
	_goals.custom_minimum_size.x = _research.custom_minimum_size.x
	_map.set_side(130.0 if tight else 190.0)
	_right.size = Vector2(Notices.WIDTH, s.y - TOP - EDGE)
	_right.position = Vector2(s.x - Notices.WIDTH - EDGE, TOP)
	_build.offset_left = w + EDGE * 2.0
	_build.offset_right = -(_map.side + 20.0 + EDGE * 2.0)
	notices.limit = clampi(int((s.y - TOP - _map.side - 116.0) / 60.0), 1, 6)
	_build.offset_bottom = -EDGE
	_toasts.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_toasts.offset_left = _build.offset_left
	_toasts.offset_right = _build.offset_right
	_toasts.offset_bottom = -124.0
	_players.reset_size()
	_players.position = Vector2(roundf((s.x - _players.custom_minimum_size.x) * 0.5), TOP + 20.0)
	# Goals, then research, give way when a selection needs the room.
	var need := _selection.get_combined_minimum_size().y if _selection.visible else 0.0
	_goals.crowded = s.y - TOP - need < 260.0
	_research.visible = s.y - TOP - need > 90.0
	_settle.call_deferred(Vector2(w, s.y - TOP - EDGE))


## Containers grow with their content but only shrink when told to.
func _settle(size: Vector2) -> void:
	_left.size = size
	_right.size.y = size.y


## Width between the side columns, where the build cards live.
func free_width() -> float:
	return Ui.screen().x - _left.size.x - _map.side - 20.0 - EDGE * 4.0


# --- Windows ----------------------------------------------------------------

func toggle_panel(id: String) -> void:
	if _must_answer():
		return
	if _panel_id == id:
		_windows[0].close()
		return
	_close_all()
	var w: Win
	match id:
		"tech":
			w = TechPanel.new(self)
		"realm":
			w = RealmPanel.new(self)
		"market":
			w = MarketPanel.new(self)
		"diplomacy":
			w = DiplomacyPanel.new(self)
		"chronicle":
			w = ChroniclePanel.new(self)
		_:
			w = HelpPanel.new()
	_panel_id = id
	_build.open("")
	view.cancel_mode()
	open_window(w)


func open_window(w: Win) -> void:
	_windows.append(w)
	w.closed.connect(func() -> void:
		_windows.erase(w)
		w.queue_free()
		if _windows.is_empty():
			_panel_id = ""
		_make_room())
	_win_root.add_child(w)
	_make_room()


## Whatever a panel would half cover steps aside until it closes.
func _make_room() -> void:
	var panel: HudWin = null
	for w in _windows:
		if w is HudWin:
			panel = w
	_left.visible = panel == null
	_build.visible = panel == null
	_popups.visible = panel == null
	_right.visible = panel == null or panel.docked()


func _close_all() -> void:
	for w: Win in _windows.duplicate():
		w.close()
	_panel_id = ""


## A window without a way out but its own buttons is open. Nothing may close or cover it.
func _must_answer() -> bool:
	return _windows.any(func(w: Win) -> bool: return not w.closable)


## Closes the big panels but not a decision that is waiting.
func close_panels() -> void:
	for w: Win in _windows.duplicate():
		if w is HudWin:
			w.close()


## The realm window, at one of its tabs.
func open_realm(tab: String) -> void:
	if _panel_id != "realm":
		toggle_panel("realm")
	if _panel_id == "realm":
		(_windows[0] as RealmPanel).show_tab(tab)


## An era has closed. Everyone stops for a moment to read how it went.
func _on_era(_era: int) -> void:
	# After the banner of the last wonder, and never on top of a question.
	await get_tree().create_timer(5.0).timeout
	while _must_answer():
		await get_tree().create_timer(1.0).timeout
	_close_all()
	_build.open("")
	view.cancel_mode()
	open_window(EndingWin.new(self))


func open_menu() -> void:
	if _must_answer():
		return
	_close_all()
	var m := PauseMenu.new(self)
	m.leave.connect(func() -> void: leave_requested.emit())
	open_window(m)


func dilemma_open() -> bool:
	return _dilemma != null


## Never pushes in front of a ruler in the middle of something; a reminder waits at the top instead.
func _on_dilemma(_id: String) -> void:
	if _mode.is_empty() and _windows.is_empty() and _build.open_category.is_empty() and not _selection.has_units():
		open_dilemma.call_deferred()
	else:
		Sound.play("dilemma")
		_popups.refresh.call_deferred()


func open_dilemma() -> void:
	var d: Variant = Db.own().get("dilemma")
	if not d is Dictionary or _dilemma != null:
		return
	_dilemma = DilemmaWin.new(str((d as Dictionary)["dilemma"]))
	_dilemma.closed.connect(func() -> void:
		_dilemma = null
		_popups.refresh())
	Sound.play("dilemma")
	_build.open("")
	open_window(_dilemma)
	_popups.refresh()


func _refresh_badges() -> void:
	var own := Db.own()
	_set_badge("tech", own.get("researching") == null)
	_set_badge("diplomacy", (own.get("offers", []) as Array).any(func(o: Dictionary) -> bool: return int(o["to"]) == Game.my_civ()))
	_set_badge("realm", (own.get("policies", []) as Array).has(null) or Life.waiting())
	if _dilemma != null and not own.get("dilemma") is Dictionary:
		_dilemma.close()


func _set_badge(id: String, on: bool) -> void:
	(_badges[id] as Control).visible = on


# --- Messages ---------------------------------------------------------------

## A short refusal or hint above the build bar.
func toast(text: String, error := true) -> void:
	if error:
		Sound.play("ui_error")
	for c: Control in _toasts.get_children():
		if str(c.get_meta("text")) == text:
			Ui.flash(c)
			return
	var l := Ui.label(text, "Bad" if error else "")
	var p := Ui.box("TipPanel", Ui.hbox(6, [Ui.img(Ui.icon("cross" if error else "info"), 16), l]))
	p.mouse_filter = Control.MOUSE_FILTER_IGNORE
	p.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	p.set_meta("text", text)
	_toasts.add_child(p)
	if _toasts.get_child_count() > 3:
		_toasts.get_child(0).queue_free()
	Ui.pop_in(p)
	var t := p.create_tween()
	t.tween_interval(2.6)
	t.tween_property(p, "modulate:a", 0.0, 0.4)
	t.tween_callback(p.queue_free)


## Tells the player what the current mode expects. Cleared when the mode ends.
func set_prompt(rich: String) -> void:
	_prompt_text.set_rich(rich)
	_prompt.visible = true
	_prompt.reset_size()


func _on_mode(mode: String) -> void:
	_mode = mode
	_prompt.visible = not mode.is_empty()
	if mode.is_empty():
		_target = Callable()


## Asks for a click on the map. `done` gets `(tile, unit, building)` with -1 for nothing.
func pick_target(purpose: String, prompt: String, done: Callable) -> void:
	view.begin_target(purpose)
	_target = done
	set_prompt(prompt)


func _on_target(tile: Vector2i, unit: int, building: int) -> void:
	var done := _target
	_target = Callable()
	_prompt.visible = false
	if done.is_valid():
		done.call(tile, unit, building)


func _ping() -> void:
	pick_target("ping", "[i ping] Click a place to point it out.", func(tile: Vector2i, _u: int, _b: int) -> void:
		Game.ping_map(Vector2(tile) + Vector2(0.5, 0.5)))


## Starts choosing where `caravan` should trade. It leaves from the nearest town of ours.
func pick_route(caravan: int) -> void:
	var by_sea := str(Game.unit(caravan).get("kind", "")) == "trade_ship"
	var where := "a Trading Dock" if by_sea else "a town, market, dock or trading post"
	pick_target("route", "[i route] Click %s to trade with." % where,
		func(_tile: Vector2i, _u: int, building: int) -> void:
			var goal := Game.building(building) as Dictionary
			if building < 0 or goal.is_empty() or by_sea and str(goal["kind"]) != "dock":
				toast("Pick %s" % where)
				return
			var start := _nearest_trade_place(caravan, building)
			if start < 0:
				toast("You need a dock of your own to sail from" if by_sea else "You need a town to trade from")
				return
			Game.command("create_route", {"caravan": caravan, "from": start, "to": building}))


## Our trade stop closest to the caravan. Stops too close to `goal` for a route count only if there is no other.
func _nearest_trade_place(caravan: int, goal: int) -> int:
	var at: Vector2 = Game.unit(caravan).get("pos", Vector2.ZERO)
	var goal_at := Vector2(Game.building(goal)["at"] as Vector2i)
	var best := -1
	var best_d := INF
	var stops: Array[String] = ["town_center", "market", "dock", "trading_post"]
	if str(Game.unit(caravan).get("kind", "")) == "trade_ship":
		stops = ["dock"]
	for kind in stops:
		for id: int in Game.my_buildings(kind):
			if id == goal:
				continue
			var stop := Vector2(Game.building(id)["at"] as Vector2i)
			var d := at.distance_to(stop)
			if stop.distance_to(goal_at) < MIN_ROUTE:
				d += 10000.0
			if d < best_d:
				best = id
				best_d = d
	return best


# --- Lookups ----------------------------------------------------------------

func civ(id: int) -> Dictionary:
	if _civs.is_empty():
		for c: Dictionary in Game.civs():
			_civs[int(c["id"])] = c
	return _civs.get(id, {})


## Terrain facts of a tile that was just clicked, from the WorldView's hover report.
func tile_info(tile: Vector2i) -> Dictionary:
	return _hover if _hover.get("tile", Vector2i(-1, -1)) == tile else {}


## Shared worlds keep their own pace; only a ruler who is alone may change it.
static func may_set_speed() -> bool:
	return Game.is_host() and Game.players().size() <= 1


# --- Input ------------------------------------------------------------------

func _unhandled_key_input(event: InputEvent) -> void:
	if _chat.is_open or event.is_echo():
		return
	if event.is_action("players"):
		_players.visible = event.is_pressed()
		if event.is_pressed():
			_players.visible = false
			_players.open()
		get_viewport().set_input_as_handled()
		return
	if not event.is_pressed():
		return
	var used := true
	if event.is_action("back"):
		_back()
	elif event.is_action("chat"):
		_open_chat()
	elif event.is_action("home"):
		view.focus_home()
	elif event.is_action("zoom_in"):
		view.set_zoom_level(view.zoom_level() + 1)
	elif event.is_action("zoom_out"):
		view.set_zoom_level(view.zoom_level() - 1)
	elif event.is_action("overlay"):
		_overlays.visible = not _overlays.visible
	elif event.is_action("next_idle"):
		_next_idle()
	elif event.is_action("tool_road"):
		_build.tool("road")
	elif event.is_action("tool_demolish"):
		_build.tool("demolish")
	elif event.is_action("pause_game") and may_set_speed():
		_toggle_pause()
	elif event.is_action("speed_up") and may_set_speed():
		Game.set_speed(mini(3, int(Game.world()["speed"]) + 1))
	elif event.is_action("speed_down") and may_set_speed():
		Game.set_speed(maxi(1, int(Game.world()["speed"]) - 1))
	else:
		used = _number_key(event as InputEventKey) or _panel_key(event)
	if used:
		get_viewport().set_input_as_handled()


func _panel_key(event: InputEvent) -> bool:
	for id: String in PANELS:
		if event.is_action(str((PANELS[id] as Array)[1])):
			toggle_panel(id)
			return true
	return false


func _number_key(k: InputEventKey) -> bool:
	if k == null or k.keycode < KEY_0 or k.keycode > KEY_9:
		return false
	var n := int(k.keycode) - KEY_0
	if k.ctrl_pressed:
		_group_keys[n] = _selection.selected() if _selection.has_units() else PackedInt32Array()
		if n > 0 and _group_lives(n):
			toast("Group %d set. Press %d to select it." % [n, n], false)
		return false
	if _build.open_category.is_empty() and _group_lives(n):
		return false
	if not _build.open_category.is_empty():
		_build.pick(10 if n == 0 else n)
	elif n >= 1 and n <= BuildBar.CATEGORIES.size():
		_build.open(str(BuildBar.CATEGORIES.keys()[n - 1]))
	return true


func _group_lives(n: int) -> bool:
	var ours: PackedInt32Array = Game.my_units("")
	return Array(_group_keys.get(n, PackedInt32Array()) as PackedInt32Array).any(func(id: int) -> bool: return ours.has(id))


## Sounds for clicks on the world. The WorldView does the actual work.
func _unhandled_input(event: InputEvent) -> void:
	var b := event as InputEventMouseButton
	if b == null or not b.pressed:
		return
	if b.button_index == MOUSE_BUTTON_RIGHT and _mode.is_empty() and _selection.has_units():
		Sound.play("order_attack" if b.ctrl_pressed else "order_move")
		_hear_ship()
	elif b.button_index == MOUSE_BUTTON_LEFT and _spot_ok:
		if _mode.begins_with("place"):
			Sound.play("build_place")
			_build.placed()
		elif _mode == "demolish":
			Sound.play("demolish")
		elif _mode in ["road", "wall"]:
			Sound.play("road_place")


## Closes the top-most thing, or opens the menu when nothing is left.
func _back() -> void:
	if _must_answer():
		return
	if not _windows.is_empty():
		_windows[_windows.size() - 1].close()
	elif not _mode.is_empty():
		view.cancel_mode()
	elif not _build.open_category.is_empty():
		_build.open("")
	elif _overlays.visible:
		_overlays.visible = false
	elif _selection.has_selection():
		view.clear_selection()
	else:
		open_menu()


func _toggle_pause() -> void:
	var now := int(Game.world()["speed"])
	if now > 0:
		_speed_before = now
	Game.set_speed(0 if now > 0 else _speed_before)


## The chat shares the left column with things that panels hide.
func _open_chat() -> void:
	close_panels()
	_chat.open()


func _toggle_players() -> void:
	if _players.visible:
		_players.visible = false
	else:
		_players.open()


func _next_idle() -> void:
	var idle: Array[int] = []
	for id: int in Game.my_units(""):
		if str(Game.unit(id).get("activity", "")) == "idle":
			idle.append(id)
	if idle.is_empty():
		toast("Nobody is standing idle", false)
		return
	_idle_at = (_idle_at + 1) % idle.size()
	var id := idle[_idle_at]
	view.select_units(PackedInt32Array([id]))
	view.focus_tile(Vector2i(Game.unit(id)["pos"] as Vector2))


# --- World reactions --------------------------------------------------------

func _apply_option(key: String) -> void:
	if key in ["edge_scroll", "screen_shake", "weather", "grid", "show_health"]:
		view.set_option(key, Settings.on(key))


## Canvas, ropes or oars, when the order went to somebody afloat.
func _hear_ship() -> void:
	var ids := _selection.selected()
	var kind := "" if ids.is_empty() else str(Game.unit(ids[0]).get("kind", ""))
	if kind in ["fishing_boat", "galley"]:
		Sound.play("oars")
	elif bool(Db.unit(kind).get("ship", false)):
		Sound.play("ship_move")


func _on_fx(name: String, at: Vector2, data: Dictionary) -> void:
	# Sinking ships are heard through the WorldView.
	if name == "unit_died" and bool(Db.unit(str(data.get("kind", ""))).get("ship", false)):
		return
	if FX_SOUNDS.has(name):
		_hear(str(FX_SOUNDS[name]), at)


## Plays a sound from somewhere on the map. What happens off screen is only faintly heard.
func _hear(id: String, at: Vector2) -> void:
	var near := (view.camera_rect() as Rect2).grow(4.0).has_point(at)
	Sound.play(id, 0.0 if near else -14.0)


## Fanfares for what has no effect of its own on the map.
func _listen_for_news() -> void:
	var dancing := int(Db.own().get("festival_ticks", 0)) > 0
	if dancing and not _dancing:
		Sound.play("festival")
	_dancing = dancing
	var court: int = (Life.own().get("governors", []) as Array).size()
	if _court_known >= 0 and court > _court_known:
		Sound.play("governor_arrives")
	_court_known = court
	var units: int = Game.my_units("").size()
	# Going ashore is not the same as being trained.
	for id: int in Game.my_units("transport_cog"):
		units += (Game.unit(id).get("cargo", []) as Array).size()
	if _units_known >= 0 and units > _units_known:
		Sound.play("train_complete")
	_units_known = units


func _on_notice(kind: String, text: String, _tile: Vector2i) -> void:
	var me := str(civ(Game.my_civ()).get("name", ""))
	if text.contains("sighted") and text.contains("heading for your lands"):
		Sound.sting("raiders")
	elif not me.is_empty() and text.contains(me) and (text.ends_with(" have made peace.") or text.ends_with(" are now allies.")):
		Sound.sting("peace")
	if kind != "epic":
		return
	if text.contains("won the age"):
		if not me.is_empty() and text.contains(me):
			Sound.play("victory")
		Sound.sting("wonder")
	elif text.begins_with("Great deed:"):
		Sound.play("deed")
	elif text.contains(" has completed "):
		Sound.sting("wonder")


func _on_players() -> void:
	var now: int = Game.players().size()
	if _player_count > 0 and now != _player_count:
		Sound.play("join" if now > _player_count else "leave")
	_player_count = now


## The end of a realm is not the end of the world.
func _check_fallen() -> void:
	if _fallen or str(civ(Game.my_civ()).get("ruler", "")) != "fallen":
		return
	_fallen = true
	Sound.sting("defeat")
	_close_all()
	view.clear_selection()
	var end := NoticeWin.new("The hearth goes cold", "Your last town is gone and your people have taken to the roads. The world remembers, and there is still room in it for a new beginning.",
		[["Start afresh", func() -> void: afresh_requested.emit(), true], ["Leave", func() -> void: leave_requested.emit(), false]])
	open_window(end)


func _update_mood() -> void:
	var moods: Array[String] = []
	if _sea.in_battle():
		moods.append("naval")
	if Game.civs().any(func(c: Dictionary) -> bool: return str(c["relation"]) == "war" and int(c["id"]) != Game.my_civ()):
		moods.append("war")
	var t := float(Game.world().get("time_of_day", 0.5))
	var season := str(Game.world().get("season", "spring"))
	var night := t < 0.2 or t > 0.82
	if night:
		moods.append("night")
	moods.append(season)
	Sound.set_mood(moods)


## Birds, crickets, weather, surf and street noise, by what the camera is looking at. Checked every few seconds.
func _update_ambience() -> void:
	var w: Dictionary = Game.world()
	var t := float(w.get("time_of_day", 0.5))
	var night := t < 0.22 or t > 0.8
	var winter := str(w.get("season", "")) == "winter"
	var layers: Dictionary = {}
	if str(w.get("weather", "")) in ["rain", "storm"]:
		layers["rain"] = 0.0
	elif winter:
		layers["wind_winter"] = 0.0
	else:
		layers["crickets_night" if night else "birds_day"] = 0.0
	var cam: Rect2 = view.camera_rect()
	if not night:
		for id: int in Game.my_buildings("town_center"):
			if cam.grow(2.0).has_point(Vector2(Game.building(id)["at"] as Vector2i)):
				layers["town_bustle"] = -3.0
	var wet := _water_share(cam)
	if wet > 0.12:
		layers["waves"] = lerpf(-12.0, 0.0, minf(1.0, wet * 1.6))
	Sound.set_ambience(layers)


## How much of the view is water, judged by the colours of the minimap.
func _water_share(area: Rect2) -> float:
	var tex: Texture2D = view.minimap_texture()
	if tex == null:
		return 0.0
	var img := tex.get_image()
	if img == null or img.is_empty():
		return 0.0
	var wet := 0
	for i in 63:
		var p := Vector2i(area.position + area.size * Vector2((i % 9 + 0.5) / 9.0, (i / 9 + 0.5) / 7.0))
		if Rect2i(Vector2i.ZERO, img.get_size()).has_point(p):
			var c := img.get_pixelv(p)
			wet += 1 if c.a > 0.5 and c.b > c.r * 1.7 and c.b > 0.2 else 0
	return wet / 63.0
