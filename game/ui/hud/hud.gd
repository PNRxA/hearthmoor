class_name Hud
extends Node
## The in-game interface: owns every widget and window, routes hotkeys, and links the UI to the WorldView.

signal leave_requested
## The letters or colours are others than when this was made, and no window is open any more.
signal restyle_requested
## The realm has fallen and its ruler wants another go in the same world.
signal afresh_requested

# translate
const PANELS := {
	"tech": ["research", "panel_tech", "Technologies ({panel_tech})\nPlan what your scholars study."],
	"realm": ["crown", "panel_realm", "Realm ({panel_realm})\nEconomy, laws, towns, governors and faith."],
	"market": ["market", "panel_market", "Market ({panel_market})\nBuy, sell and run trade routes."],
	"diplomacy": ["diplomacy", "panel_diplomacy", "Diplomacy ({panel_diplomacy})\nNeighbours, deals, wars and agents."],
	"heroes": ["heroes", "panel_heroes", "Heroes ({panel_heroes})\nHeroes, their relics, and expeditions."],
	"chronicle": ["score", "panel_chronicle", "Chronicle ({panel_chronicle})\nWho leads, our saga, and the story of the world."],
	"help": ["help", "panel_help", "Help ({panel_help})\nHow everything works."],
}
const FX_SOUNDS := {
	"built": "build_complete", "destroyed": "building_destroyed", "unit_died": "unit_death", "house_upgraded": "house_upgrade",
	"town_founded": "town_founded", "coins": "coins",
}
## Settings that the WorldView wants to know about.
const VIEW_OPTIONS: Array[String] = ["edge_scroll", "screen_shake", "weather", "grid", "show_health", "reduced_motion", "reduced_flashing",
	"markers", "tap_drag"]
## `world().speed` when a second takes two. Only offered to those who ask for it in the settings.
const HALF := 4
const HOTKEYS: Array[String] = ["back", "chat", "home", "zoom_in", "zoom_out", "overlay", "next_idle", "prev_idle", "next_alert", "focus_hud",
	"box_select", "tool_road", "tool_wall", "tool_demolish", "pause_game", "speed_up", "speed_down"]
const EDGE := 8.0
const TOP := 62.0

## The `WorldView` in world.tscn.
var view: Node2D
## This world comes from the workshop and is only being tried out. Leaving goes back there.
var trial_run := false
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
var _captions: Captions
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
var _desk: TrialDesk
var _wild: WildDesk
var _road: HeroesDesk
var _pad: MapPad
## The speed to go back to once the last window is closed, for rulers who want peace and quiet to read. -1 without.
var _rest := -1
## The speed that was asked for and has not been confirmed yet, or -1.
var _asked_speed := -1
var _asked_at := 0
var _prompt_source := ""
var _stale := false
var _units_known := -1
var _court_known := -1
var _faith_known := true
var _hover: Dictionary = {}
## What `Game.civs()` last said, by id.
var _civs: Dictionary = {}
## The book of the last era opens shortly.
var _book_due := false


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
	_root.add_child(PlacementTip.new(view))
	_top_root.add_child(banner)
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
	Game.world_updated.connect(_hear_speed)
	Game.civs_updated.connect(_update_mood)
	Game.civs_updated.connect(_check_fallen)
	Settings.changed.connect(_apply_option)
	for key: String in VIEW_OPTIONS + ["quality", "palette", "text_size"]:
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
	_desk = TrialDesk.new(self)
	add_child(_desk)
	_wild = WildDesk.new(self)
	add_child(_wild)
	_road = HeroesDesk.new(self)
	add_child(_road)
	_pad = MapPad.new(self)
	add_child(_pad)
	Pad.changed.connect(_on_device)
	Ui.theme_changed.connect(func() -> void: _stale = true)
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
		var b := Ui.button("", str(spec[0]), toggle_panel.bind(id), "TightButton")
		Ui.tip(b, Ui.keyed.bind(Say.known(str(spec[2]))))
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
		["home", Say.t("Home ({home})\nFly to your capital."), func() -> void: view.focus_home()],
		["zoom_out", Say.t("Map size\nSwitch between nearby land and the whole world. <<The wheel|The right stick>> zooms too."), func() -> void: _map.toggle_zoom()],
		["overlay", Say.t("Overlays ({overlay})\nColour the map by fertility, borders, faith or services."), func() -> void: _overlays.visible = not _overlays.visible],
		["ping", Say.t("Ping<< (Alt + click)|>>\nPoint something out to allies and co-rulers."), _ping],
		["chat", Say.t("Chat ({chat})"), _open_chat],
		["players", Say.t("Players (<<hold {players}|{players}>>)"), _toggle_players],
	]:
		var b := Ui.button("", str(t[0]), t[2] as Callable, "SmallButton")
		Ui.tip(b, Ui.keyed.bind(str(t[1])))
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
	_captions = Captions.new(self)
	_top_root.add_child(_captions)
	_popups = Popups.new(self)
	_popups.set_anchors_and_offsets_preset(Control.PRESET_TOP_WIDE)
	_popups.offset_top = TOP + 4.0
	_root.add_child(_popups)


func layout() -> void:
	var s := Ui.screen()
	var tight := s.x < 1000.0
	# The buttons of a gamepad are explained along the bottom.
	var low := HintBar.room()
	var w := 296.0 if tight else 336.0
	_left.position = Vector2(EDGE, TOP)
	_left.custom_minimum_size.x = w
	_left.size = Vector2(w, s.y - TOP - EDGE - low)
	_research.custom_minimum_size.x = minf(Ui.em(210.0 if tight else 250.0), w)
	_goals.custom_minimum_size.x = _research.custom_minimum_size.x
	_map.set_side(130.0 if tight else 190.0)
	_right.size = Vector2(Notices.WIDTH, s.y - TOP - EDGE - low)
	_right.position = Vector2(s.x - Notices.WIDTH - EDGE, TOP)
	_build.offset_left = w + EDGE * 2.0
	_build.offset_right = -(_map.side + 20.0 + EDGE * 2.0)
	notices.limit = clampi(int((s.y - TOP - _map.side - 116.0 - low) / Ui.em(60.0)), 1, 6)
	_build.offset_bottom = -EDGE - HintBar.room()
	_toasts.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_toasts.offset_left = _build.offset_left
	_toasts.offset_right = _build.offset_right
	_toasts.offset_bottom = -124.0
	_captions.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_captions.offset_bottom = -96.0 if _pad == null or not Pad.on else -72.0
	_players.reset_size()
	_players.position = Vector2(roundf((s.x - _players.custom_minimum_size.x) * 0.5), TOP + 20.0)
	# Goals, then research, give way when a selection needs the room. The strip of a scenario stays.
	var need := _selection.get_combined_minimum_size().y if _selection.visible else 0.0
	if _desk != null:
		need += _desk.height()
	if _wild != null:
		need += _wild.height()
	_goals.crowded = s.y - TOP - need < Ui.em(260.0) + low
	if Settings.num("text_size") > 1.0 and not _goals.crowded and _selection.visible:
		_goals.crowded = need + _research.get_combined_minimum_size().y + _goals.get_combined_minimum_size().y + 20.0 > s.y - TOP - EDGE - low
	_research.visible = s.y - TOP - need > Ui.em(90.0) + low
	_goals.room = s.y - TOP - EDGE - low - need - (_research.get_combined_minimum_size().y + 6.0 if _research.visible else 0.0) - 40.0
	_settle.call_deferred(Vector2(w, s.y - TOP - EDGE - low))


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
		"heroes":
			w = HeroesPanel.new(self)
		_:
			w = HelpPanel.new()
	_panel_id = id
	_build.open("")
	view.cancel_mode()
	open_window(w)


func open_window(w: Win) -> void:
	_windows.append(w)
	_take_rest(w)
	w.closed.connect(func() -> void:
		_windows.erase(w)
		w.queue_free()
		if _windows.is_empty():
			_panel_id = ""
			if _stale:
				restyle_requested.emit.call_deferred()
		# The next window may open in this very moment.
		_end_rest.call_deferred()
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


## Solo worlds can stand still while there is something to read. For the menu they always do.
func _take_rest(w: Win) -> void:
	if _rest < 0 and _speed() > 0 and may_set_speed() and _rests(w):
		_rest = _speed()
		_ask_speed(0)


static func _rests(w: Win) -> bool:
	return w is PauseMenu or Settings.on("rest_in_windows")


## Once nothing is open any more for which the world stands still.
func _end_rest() -> void:
	if _rest > 0 and not _windows.any(_rests):
		_ask_speed(_rest)
		_rest = -1


## How fast the world goes, or is about to: the server takes a moment to say so.
func _speed() -> int:
	return _asked_speed if _asked_speed >= 0 else int(Game.world().get("speed", 0))


func _ask_speed(speed: int) -> void:
	Game.set_speed(speed)
	_asked_speed = speed
	_asked_at = Time.get_ticks_msec()


func _hear_speed() -> void:
	var now := int(Game.world().get("speed", 0))
	if _asked_speed >= 0:
		if now == _asked_speed or Time.get_ticks_msec() - _asked_at > 2000:
			_asked_speed = -1
	elif _rest > 0 and now > 0:
		# The ruler has set the time going again meanwhile.
		_rest = -1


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


## The window of the heroes, at one of its tabs.
func open_heroes(tab: String) -> void:
	HeroesPanel.tab = tab
	if _panel_id != "heroes":
		toggle_panel("heroes")
	elif _windows[0] is HeroesPanel:
		(_windows[0] as HeroesPanel).show_tab(tab)


## An era has closed. Everyone stops for a moment to read how it went.
func _on_era(_era: int) -> void:
	if _book_due:
		return
	_book_due = true
	# After the banner of the last wonder, and never on top of a question.
	await get_tree().create_timer(5.0).timeout
	while _must_answer():
		await get_tree().create_timer(1.0).timeout
	_book_due = false
	_close_all()
	_build.open("")
	view.cancel_mode()
	var w := EndingWin.new(self)
	Navigator.unasked(w)
	open_window(w)


func open_menu() -> void:
	if _must_answer():
		return
	_close_all()
	var m := PauseMenu.new(self)
	m.leave.connect(func() -> void: leave_requested.emit())
	open_window(m)


func dilemma_open() -> bool:
	return _dilemma != null


## Whether the ruler is only looking around, and something may ask for attention.
func idle() -> bool:
	return _mode.is_empty() and _windows.is_empty() and _build.open_category.is_empty() and not _selection.has_units()


## Never pushes in front of a ruler in the middle of something; a reminder waits at the top instead.
func _on_dilemma(_id: String) -> void:
	if idle():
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
	_set_badge("chronicle", GazettePage.unread())
	_set_badge("diplomacy", (own.get("offers", []) as Array).any(func(o: Dictionary) -> bool: return int(o["to"]) == Game.my_civ()))
	_set_badge("realm", (own.get("policies", []) as Array).has(null) or Life.waiting() or Creed.can_found())
	if _dilemma != null and not own.get("dilemma") is Dictionary:
		_dilemma.close()


func _set_badge(id: String, on: bool) -> void:
	(_badges[id] as Control).visible = on


# --- Messages ---------------------------------------------------------------

## A short refusal or hint above the build bar.
func toast(text: String, error := true) -> void:
	show_toast(_toasts, text, error)


## The same for any other box of messages.
static func show_toast(box: VBoxContainer, text: String, error := true) -> void:
	if error:
		Sound.play("ui_error")
	for c: Control in box.get_children():
		if str(c.get_meta("text")) == text:
			Ui.flash(c)
			return
	var l := Ui.label(text, "Bad" if error else "")
	l.accessibility_live = AccessibilityServer.LIVE_ASSERTIVE if error else AccessibilityServer.LIVE_POLITE
	var p := Ui.box("TipPanel", Ui.hbox(6, [Ui.img(Ui.icon("cross" if error else "info"), 16), l]))
	p.mouse_filter = Control.MOUSE_FILTER_IGNORE
	p.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	p.set_meta("text", text)
	box.add_child(p)
	if box.get_child_count() > 3:
		box.get_child(0).queue_free()
	Ui.pop_in(p)
	var t := p.create_tween()
	t.tween_interval(2.6)
	t.tween_property(p, "modulate:a", 0.0, 0.4)
	t.tween_callback(p.queue_free)


## Tells the player what the current mode expects. Cleared when the mode ends.
func set_prompt(rich: String) -> void:
	_prompt_source = rich
	_prompt_text.set_rich(Ui.keyed(rich))
	_prompt.visible = true
	_prompt.reset_size()


func _on_mode(mode: String) -> void:
	_mode = mode
	_prompt.visible = not mode.is_empty()
	if mode.is_empty():
		_target = Callable()


## The player picked up a gamepad, or put it down.
func _on_device() -> void:
	if _prompt.visible:
		_prompt_text.set_rich(Ui.keyed(_prompt_source))
		_prompt.reset_size()
	for w in _windows:
		w.fit()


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
	pick_target("ping", "[i ping] " + Say.t("<<Click|Pick>> a place to point it out."), func(tile: Vector2i, _u: int, _b: int) -> void:
		Game.ping_map(Vector2(tile) + Vector2(0.5, 0.5)))


## Starts choosing where `caravan` should trade. It leaves from the nearest town of ours.
func pick_route(caravan: int) -> void:
	var by_sea := str(Game.unit(caravan).get("kind", "")) == "trade_ship"
	pick_target("route", "[i route] " + (Say.t("<<Click|Pick>> a Trading Dock to trade with.") if by_sea else Say.t("<<Click|Pick>> a town, market, dock or trading post to trade with.")),
		func(_tile: Vector2i, _u: int, building: int) -> void:
			var goal := Game.building(building) as Dictionary
			if building < 0 or goal.is_empty() or by_sea and str(goal["kind"]) != "dock":
				toast(Say.t("Pick a Trading Dock") if by_sea else Say.t("Pick a town, market, dock or trading post"))
				return
			var start: int = view.route_start(caravan, building)
			if start < 0:
				toast(Say.t("You need a dock of your own to sail from") if by_sea else Say.t("You need a town to trade from"))
				return
			Game.command("create_route", {"caravan": caravan, "from": start, "to": building}))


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
		show_players(event.is_pressed())
		get_viewport().set_input_as_handled()
		return
	if not event.is_pressed():
		return
	var used := false
	for action: String in HOTKEYS:
		if event.is_action(action):
			used = do_action(action)
			break
	if used or _number_key(event as InputEventKey) or _panel_key(event):
		get_viewport().set_input_as_handled()


func show_players(on: bool) -> void:
	_players.visible = false
	if on:
		_players.open()


## Does what a key or a button stands for. False if it means nothing now.
func do_action(action: String) -> bool:
	match action:
		"back":
			_back()
		"chat":
			_open_chat()
		"home":
			view.focus_home()
		"zoom_in":
			view.set_zoom_level(view.zoom_level() + 1)
		"zoom_out":
			view.set_zoom_level(view.zoom_level() - 1)
		"overlay":
			_overlays.visible = not _overlays.visible
		"next_idle":
			_next_idle(1)
		"prev_idle":
			_next_idle(-1)
		"next_alert":
			_pad.next_alert()
		"focus_hud":
			Pad.focus_panels()
		"box_select":
			view.begin_box()
		"tool_road":
			_build.tool("road")
		"tool_wall":
			_build.tool("wall")
		"tool_demolish":
			_build.tool("demolish")
		"pause_game", "speed_up", "speed_down":
			if not may_set_speed():
				return false
			if action == "pause_game":
				_toggle_pause()
			else:
				Game.set_speed(_next_speed(1 if action == "speed_up" else -1))
		_:
			for id: String in PANELS:
				if str((PANELS[id] as Array)[1]) == action:
					toggle_panel(id)
					return true
			return false
	return true


## One step faster or slower than now. From a standstill the first step is the usual pace.
static func _next_speed(by: int) -> int:
	var now := int(Game.world()["speed"])
	if by > 0:
		return 1 if now in [0, HALF] else mini(3, now + 1)
	if now == HALF or now == 1 and Settings.on("half_speed"):
		return HALF
	return maxi(1, now - 1)


func _panel_key(event: InputEvent) -> bool:
	for id: String in PANELS:
		if event.is_action(str((PANELS[id] as Array)[1])):
			toggle_panel(id)
			return true
	return false


func _number_key(k: InputEventKey) -> bool:
	if k == null:
		return false
	var n := -1
	for i in 10:
		if k.is_action("slot_%d" % (i + 1)):
			n = (i + 1) % 10
	if n < 0:
		return false
	if k.ctrl_pressed:
		_group_keys[n] = _selection.selected() if _selection.has_units() else PackedInt32Array()
		if n > 0 and _group_lives(n):
			toast(Say.t("Group {group} set. Press {key} to select it.", {group = int(n), key = Ui.key("slot_%d" % n)}), false)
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
		hear_order(b.ctrl_pressed)
	elif b.button_index == MOUSE_BUTTON_LEFT and _spot_ok:
		hear_select(_mode)


func hear_order(attack: bool) -> void:
	Sound.play("order_attack" if attack else "order_move")
	_hear_ship()


## Something was done on the map in this mode, where it was allowed.
func hear_select(mode: String) -> void:
	if mode.begins_with("place"):
		Sound.play("build_place")
		_build.placed()
	elif mode == "demolish":
		Sound.play("demolish")
	elif mode in ["road", "wall"]:
		Sound.play("road_place")


## Closes the top-most thing, or opens the menu when nothing is left.
func _back() -> void:
	if _must_answer():
		return
	if not _windows.is_empty():
		_windows[_windows.size() - 1].close()
	elif _players.visible:
		_players.visible = false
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


## What this interface knows and the world does not, for the next one over the same world.
func keepsake() -> Dictionary:
	return {"groups": _group_keys, "chat": _chat.keepsake(), "requests": _popups.keepsake(), "speed_before": _speed_before, "overlay": _overlays.current,
		"fallen": _fallen, "asked_speed": _asked_speed, "asked_at": _asked_at, "news": notices.keepsake(), "selected": _selection._sel}


func recall(kept: Dictionary) -> void:
	_group_keys = kept["groups"]
	_chat.recall(kept["chat"] as Dictionary)
	_popups.recall(kept["requests"] as Array[Array])
	notices.recall(kept["news"] as Array[Array])
	_speed_before = kept["speed_before"]
	_overlays.choose(str(kept["overlay"]))
	_fallen = kept["fallen"]
	_asked_speed = kept["asked_speed"]
	_asked_at = kept["asked_at"]
	if not (kept["selected"] as Dictionary).is_empty():
		_selection._on_selection(kept["selected"] as Dictionary)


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


func _next_idle(by := 1) -> void:
	var idle: Array[int] = []
	for id: int in Game.my_units(""):
		if str(Game.unit(id).get("activity", "")) == "idle":
			idle.append(id)
	if idle.is_empty():
		toast(Say.t("Nobody is standing idle"), false)
		return
	_idle_at = posmod(_idle_at + by, idle.size())
	var id := idle[_idle_at]
	view.select_units(PackedInt32Array([id]))
	view.focus_tile(Vector2i(Game.unit(id)["pos"] as Vector2))


# --- World reactions --------------------------------------------------------

func _apply_option(key: String) -> void:
	if key in VIEW_OPTIONS:
		view.set_option(key, Settings.on(key))
	elif key in ["quality", "palette"]:
		view.set_option(key, Settings.text(key))
	elif key == "text_size":
		view.set_option(key, Settings.num(key))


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
	Sound.play(id, 0.0 if near else -14.0, at)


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
	var founded: bool = Creed.own().get("founded") != null
	if founded and not _faith_known:
		Sound.play("deed")
	_faith_known = founded
	var units: int = Game.my_units("").size()
	# Going ashore is not the same as being trained.
	for id: int in Game.my_units("transport_cog"):
		units += (Game.unit(id).get("cargo", []) as Array).size()
	if _units_known >= 0 and units > _units_known:
		Sound.play("train_complete")
	_units_known = units


## `which` is the message in English with its places open.
func _on_notice(kind: String, text: String, _tile: Vector2i, which: String) -> void:
	var me := str(civ(Game.my_civ()).get("name", ""))
	if which.contains("sighted") and which.contains("heading for your "):
		Sound.sting("raiders")
	elif not me.is_empty() and text.contains(me) and which in ["{one} and {other} have made peace.", "{one} and {other} are now allies."]:
		Sound.sting("peace")
	if kind != "epic":
		return
	if which.contains("won the age"):
		if not me.is_empty() and text.contains(me):
			Sound.play("victory")
		Sound.sting("wonder")
	elif which.begins_with("Great deed:"):
		Sound.play("deed")
	elif which.contains(" has completed "):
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
	if _desk.ends_with_us():
		return
	var end := NoticeWin.new(Say.t("The hearth goes cold"), Say.t("Your last town is gone and your people have taken to the roads. The world remembers, and there is still room in it for a new beginning."),
		[[Say.t("Start afresh"), func() -> void: afresh_requested.emit(), true], [Say.t("Leave"), func() -> void: leave_requested.emit(), false]])
	Navigator.unasked(end)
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
