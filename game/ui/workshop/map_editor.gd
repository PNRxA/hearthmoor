class_name MapEditor
extends Node
## The screen for drawing a map: the tools on the left, the small map and the checks on the right, and the land itself in between.
## The map lies on the desk of `Workshop`, so it outlives this screen, which goes away while the map is tried out.

signal leave_requested
signal try_requested(opts: Dictionary)
## The letters or colours are others than when this was made, and no window is open any more.
signal restyle_requested

const EDGE := 8.0
const TOP := 62.0
## How long nothing may happen before the map is looked over.
const CALM := 0.5
## Findings that are listed. More would not help anybody.
const MOST := 40

## The `WorldView`.
var view: Node2D
var tools := ToolPanel.new()
var small: EditorMap
## What the last check has found.
var findings: Array[Dictionary] = []

var _root: Control
var _win_root: Control
var _top_root: Control
var _bar: PanelContainer
var _name: Label
var _undo: Button
var _redo: Button
var _save: Button
var _try: Button
var _info: PanelContainer
var _info_text: Rich
var _checks: PanelContainer
var _checks_head: Button
var _checks_list: VBoxContainer
var _checks_open := true
var _checks_scroll: ScrollContainer
var _toasts: VBoxContainer
var _windows: Array[Win] = []
var _pad: EditorPad
var _state: Dictionary = {}
var _revision := -1
var _checked := -1
var _calm := 0.0
var _hover := Vector2i(-1, -1)
var _stale := false
var _next_start := 0
## The findings of the last check, by what they say, to announce only what is new.
var _was_fine := false


func _init(world_view: Node2D) -> void:
	view = world_view


func _ready() -> void:
	Workshop.show_map()
	_root = Ui.layer_root(10, self)
	_win_root = Ui.layer_root(15, self)
	_top_root = Ui.layer_root(18, self)
	_root.add_child(tools)
	_build_bar()
	_build_right()
	_info_text = Rich.new()
	_info = Ui.box("TipPanel", _info_text)
	_info.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_info.visible = false
	_root.add_child(_info)
	var tip := PlacementTip.new(view)
	tip.quiet = true
	_root.add_child(tip)
	_toasts = Ui.vbox(4)
	_toasts.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_toasts.alignment = BoxContainer.ALIGNMENT_END
	_top_root.add_child(_toasts)
	view.hover_changed.connect(func(info: Dictionary) -> void: _look(info.get("tile", Vector2i(-1, -1)) as Vector2i))
	view.target_picked.connect(func(tile: Vector2i, _unit: int, _building: int) -> void: pick_up(tile))
	view.sound.connect(func(id: String, _at: Vector2) -> void: Sound.play(id))
	Settings.changed.connect(_apply_option)
	for key: String in Hud.VIEW_OPTIONS + ["quality", "palette", "text_size"]:
		_apply_option(key)
	# Clouds and rain would only be in the way.
	view.set_option("weather", false)
	Ui.scale_changed.connect(layout)
	Ui.theme_changed.connect(func() -> void: _stale = true)
	_pad = EditorPad.new(self)
	add_child(_pad)
	view.begin_paint()
	_refresh()
	_check()
	layout()
	Sound.set_mood(["title"] as Array[String])
	Sound.set_ambience({})


# --- Layout -----------------------------------------------------------------

func _build_bar() -> void:
	var menu := Ui.button("", "menu", open_menu, "IconButton")
	Ui.tip(menu, Ui.keyed.bind(Say.t("Menu ({back})\nSave, share, change the name, or go back to the Workshop.")))
	_name = Ui.label("", "Head")
	_name.clip_text = true
	_name.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	_name.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_undo = Ui.button("", "workshop/undo", undo, "IconButton")
	Ui.tip(_undo, Say.t("Undo (Ctrl + Z)"))
	_redo = Ui.button("", "workshop/redo", redo, "IconButton")
	Ui.tip(_redo, Say.t("Do it again (Ctrl + Y)"))
	_save = Ui.button(Say.t("Save"), "save", save)
	Ui.tip(_save, Say.t("Save (Ctrl + S)"))
	_try = Ui.button(Say.t("Try it out"), "play", try_out, "PrimaryButton")
	Ui.tip(_try, Say.t("Try it out\nStarts a world on this map at once. When you leave it you are back here, and nothing that happened is kept."))
	# On a narrow screen they show only their pictures.
	_save.accessibility_name = Say.t("Save")
	_try.accessibility_name = Say.t("Try it out")
	_bar = Ui.box("TipPanel", Ui.hbox(8, [menu, _name, _undo, _redo, _save, _try]))
	_bar.mouse_filter = Control.MOUSE_FILTER_STOP
	_root.add_child(_bar)


func _build_right() -> void:
	small = EditorMap.new(view)
	_root.add_child(small)
	_checks_head = Ui.button("...", "check", _toggle_checks, "SmallButton")
	_checks_head.alignment = HORIZONTAL_ALIGNMENT_LEFT
	_checks_head.clip_text = true
	_checks_head.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	# Where there is little room, the land comes first.
	_checks_open = Ui.screen().x >= Ui.em(760.0)
	_checks_head.add_theme_constant_override("icon_max_width", 16)
	_checks_list = Ui.vbox(3)
	_checks_list.minimum_size_changed.connect(func() -> void: layout.call_deferred())
	_checks_scroll = Ui.scroll(_checks_list)
	_checks = Ui.box("TipPanel", Ui.vbox(4, [_checks_head, _checks_scroll]))
	_checks.mouse_filter = Control.MOUSE_FILTER_STOP
	_root.add_child(_checks)


func layout() -> void:
	var s := Ui.screen()
	var bottom := EDGE + HintBar.room()
	var narrow := s.x < Ui.em(900.0)
	Ui.set_text(_save, "" if narrow else Say.t("Save"))
	Ui.set_text(_try, "" if s.x < Ui.em(700.0) else Say.t("Try it out"))
	_bar.position = Vector2(EDGE, 6)
	_bar.size = Vector2(s.x - EDGE * 2.0, 0)
	var top := maxf(TOP, 12.0 + _bar.get_combined_minimum_size().y)
	var wide := 262.0
	tools.position = Vector2(EDGE, top)
	tools.size = Vector2(wide, s.y - top - bottom)
	small.set_side(180.0 if s.y >= 560.0 and s.x >= 900.0 else 130.0)
	small.position = Vector2(s.x - small.size.x - EDGE, top)
	var right := maxf(small.size.x, 250.0 if s.x >= 900.0 else 180.0)
	var from := top + small.size.y + 6.0
	_checks_scroll.visible = _checks_open
	_checks_scroll.custom_minimum_size.y = 0.0
	var tall := s.y - from - bottom
	if not _checks_open:
		tall = 0.0
	else:
		# No higher than what it has to say.
		tall = minf(tall, _checks_list.get_combined_minimum_size().y + 60.0)
	_checks.custom_minimum_size.x = right
	_checks.size = Vector2(right, tall)
	_checks.position = Vector2(s.x - right - EDGE, from)
	_toasts.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_toasts.offset_left = wide + EDGE * 2.0
	_toasts.offset_right = -right - EDGE * 2.0
	_toasts.offset_bottom = -bottom - 40.0
	_place_info()


func _place_info() -> void:
	_info.reset_size()
	var s := Ui.screen()
	var left := tools.position.x + tools.size.x + 6.0
	var right := _checks.position.x - 6.0
	_info.position = Vector2(roundf(maxf(left, (left + right - _info.size.x) * 0.5)), s.y - EDGE - HintBar.room() - _info.size.y)


# --- What is going on ---------------------------------------------------------

func _process(delta: float) -> void:
	var now: int = Workshop.revision()
	if now != _revision:
		_refresh()
		_calm = CALM
	elif _checked != now:
		_calm -= delta
		if _calm <= 0.0:
			_check()
	if Pad.on:
		_look(Vector2i((view.pad_tile() as Vector2).floor()))


func _refresh() -> void:
	_revision = Workshop.revision()
	_state = Workshop.map_state()
	if _state.is_empty():
		return
	_name.text = str(_state["name"]) if bool(_state["saved"]) else Say.t("{name} (not saved)", {name = _state["name"]})
	_undo.disabled = not bool(_state["can_undo"])
	_redo.disabled = not bool(_state["can_redo"])
	_save.disabled = bool(_state["saved"])
	tools.refresh(_state)
	_look(_hover, true)


## What lies under the pointer, in a line.
func _look(tile: Vector2i, again := false) -> void:
	if tile == _hover and not again:
		return
	_hover = tile
	var t: Dictionary = Workshop.look_at(tile)
	_info.visible = not t.is_empty()
	if t.is_empty():
		return
	var ground := str(t["terrain"])
	var parts: Array[String] = ["[i terrain/%s] %s" % [ground, Db.label("terrain", ground)]]
	if bool(t["fresh"]):
		parts.append("[i service/water] " + Say.t("Fresh water"))
	if str(t["feature"]) != "none":
		parts.append("[i feature/%s] %s" % [t["feature"], Db.label("features", str(t["feature"]))])
	if int(t["start"]) > 0:
		parts.append("[i workshop/start] " + Say.t("Starting place {n}", {n = int(t["start"])}))
	if t["site"] != null:
		parts.append("[i poi/%s] %s" % [t["site"], Db.label("pois", str(t["site"]))])
	if t["herd"] != null:
		parts.append("[i beast/%s] %s: %d" % [t["herd"], Db.label("beasts", str(t["herd"])), int(t["heads"])])
	parts.append(Ui.colored("%d, %d" % [tile.x, tile.y], Ui.MUTED))
	_info_text.set_rich("   ".join(parts))
	_place_info()


## Looks the whole map over and says in plain words what stands in the way of playing on it.
func _check() -> void:
	_checked = Workshop.revision()
	findings = Workshop.check_map()
	var fatal := findings.filter(func(f: Dictionary) -> bool: return bool(f["fatal"])).size()
	var advice := findings.size() - fatal
	_checks_head.icon = Ui.icon("cross" if fatal > 0 else ("info" if advice > 0 else "check"))
	if fatal > 0:
		_checks_head.text = Say.t("Not ready: {n}", {n = int(fatal)})
	elif advice > 0:
		_checks_head.text = Say.t("Advice: {n}", {n = int(advice)})
	else:
		_checks_head.text = Say.t("Ready to play")
	Ui.tip(_checks_head, _checks_head.text + "\n" + Say.t("What stands in the way of playing on this map, and what could be better. <<Click|Press>> to fold it away or open it again."))
	_checks_head.accessibility_live = AccessibilityServer.LIVE_POLITE
	HudWin.clear(_checks_list)
	for f in findings.slice(0, MOST):
		_checks_list.add_child(_finding(f))
	if findings.size() > MOST:
		_checks_list.add_child(Ui.para(Say.n(findings.size() - MOST, "There is {n} more.", "There are {n} more.")))
	if findings.is_empty():
		_checks_list.add_child(Ui.para(Say.t("Nothing stands in the way.")))
	var starts: Array[Vector2i] = []
	starts.assign(Workshop.starts())
	small.show_starts(starts)
	if fatal == 0 and not _was_fine and _windows.is_empty():
		Sound.play("notice_good")
	_was_fine = fatal == 0
	layout.call_deferred()


func _finding(f: Dictionary) -> Control:
	var at: Vector2i = f["at"]
	var b := Ui.button("", "", Callable(), "CardButton")
	var text := Ui.para(str(f["text"]), "Ink")
	var icon := Ui.img(Ui.icon("cross" if bool(f["fatal"]) else "info"), 16)
	icon.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	var row := Ui.hbox(6, [icon, text])
	b.accessibility_name = Say.sentences([Say.t("Has to be put right.") if bool(f["fatal"]) else Say.t("Advice."), f["text"]])
	row.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 5)
	b.add_child(row)
	TownsPage._grow(b, row)
	if at.x >= 0:
		b.pressed.connect(func() -> void:
			view.focus_tile(at)
			_pad.leave_hud())
	return b


func _toggle_checks() -> void:
	_checks_open = not _checks_open
	layout()


# --- Doing things ----------------------------------------------------------------

func undo() -> void:
	Sound.play("ui_tab" if Workshop.undo() else "ui_error")


func redo() -> void:
	Sound.play("ui_tab" if Workshop.redo() else "ui_error")


func pick_up(tile: Vector2i) -> void:
	var name := tools.pick_up(tile)
	if not name.is_empty():
		Sound.play("ui_click")
		toast(Say.t("In your hand: {name}", {name = name}), false)


## The next starting place, or the middle of the map.
func fly_home() -> void:
	var starts: Array = Workshop.starts()
	if starts.is_empty():
		view.focus_tile(Vector2i(int(_state["w"]), int(_state["h"])) / 2)
		return
	_next_start = (_next_start + 1) % starts.size()
	view.focus_tile(starts[_next_start] as Vector2i)


## Saves the map, after asking for a name if it never had one.
func save(then := Callable()) -> void:
	if _state["id"] == null and str(_state["name"]) == Say.t("New map"):
		_open(AskWin.new(Say.t("Save the map"), Say.t("Name"), "", 40, func(text: String) -> String:
			if text.is_empty():
				return Say.t("Give it a name.")
			Workshop.describe_map(text, str(_state["author"]), str(_state["about"]))
			_refresh()
			return _save_now(then)))
		return
	var trouble := _save_now(then)
	if not trouble.is_empty():
		_open(NoticeWin.new(Say.t("It could not be saved"), trouble, [[Say.t("Back"), Callable(), true]] as Array[Array]))


func _save_now(then: Callable) -> String:
	var made: Dictionary = Workshop.save_map()
	if str(made["error"]).is_empty():
		toast(Say.t("Saved"), false)
		Recovery.keep()
		_refresh()
		if then.is_valid():
			then.call_deferred()
	return str(made["error"])


func try_out() -> void:
	_check()
	for f in findings:
		if bool(f["fatal"]):
			_checks_open = true
			layout()
			toast(Say.t("This map is not ready yet"))
			Ui.flash(_checks)
			if (f["at"] as Vector2i).x >= 0:
				view.focus_tile(f["at"] as Vector2i)
			return
	try_requested.emit({"draft": true, "new": true, "seed": randi() % 1000000, "ai_civs": clampi(int(_state["starts"]) - 1, 0, 10)})


func leave() -> void:
	if bool(_state["saved"]):
		leave_requested.emit()
		return
	_open(NoticeWin.new(Say.t("Leave without saving?"), Say.t("What you have changed on this map since it was last saved would be lost."), [
		[Say.t("Stay"), Callable(), false], [Say.t("Leave it"), func() -> void: leave_requested.emit(), false],
		[Say.t("Save and leave"), func() -> void: save(func() -> void: leave_requested.emit()), true]] as Array[Array]))


func share() -> void:
	save(func() -> void:
		var made: Dictionary = Workshop.export("map", str(_state["id"]), "")
		var good := str(made["error"]).is_empty()
		_open(NoticeWin.new(Say.t("Ready to share") if good else Say.t("It cannot be shared yet"),
			# translators: a button that closes the message
			Say.t("Everything is in this one file:\n{path}", {path = made["path"]}) if good else str(made["error"]), [[Say.t("Good"), Callable(), true]] as Array[Array])))


func toast(text: String, error := true) -> void:
	Hud.show_toast(_toasts, text, error)


# --- Windows ----------------------------------------------------------------------

func _open(w: Win) -> void:
	_windows.append(w)
	w.closed.connect(func() -> void:
		_windows.erase(w)
		w.queue_free()
		Pad.nav.look_again()
		if _stale and _windows.is_empty():
			restyle_requested.emit())
	_win_root.add_child(w)
	Pad.nav.look_again()


## Takes over what is written in a window that is still open.
func settle() -> void:
	for w in _windows:
		if w is DescribeWin:
			(w as DescribeWin).apply()


func open_menu() -> void:
	if _windows.is_empty():
		_open(EditorMenu.new(self))


func describe() -> void:
	_open(DescribeWin.new(_state))


func scramble() -> void:
	_open(ScrambleWin.new())


func back() -> void:
	if _windows.is_empty():
		open_menu()
	elif _windows.back().closable:
		_windows.back().close()


# --- Keys ---------------------------------------------------------------------------

func _unhandled_key_input(event: InputEvent) -> void:
	var k := event as InputEventKey
	if k == null or not k.pressed:
		return
	# Something else lies over us, such as a list to choose from.
	var over := Pad.nav.scope()
	if over != null and over != _root and not (over is Win and _windows.has(over)):
		return
	if k.is_command_or_control_pressed():
		if not _windows.is_empty():
			return
		match k.keycode:
			KEY_Z:
				if k.shift_pressed:
					redo()
				else:
					undo()
			KEY_Y:
				redo()
			KEY_S when not k.is_echo():
				save()
			_:
				return
		get_viewport().set_input_as_handled()
		return
	if k.is_action("back") and not k.is_echo():
		if over == _root and Pad.nav.in_hud:
			_pad.leave_hud()
		else:
			back()
		get_viewport().set_input_as_handled()
		return
	if not _windows.is_empty():
		return
	if k.is_action("speed_up") or k.is_action("speed_down"):
		tools.set_brush(tools.size_now + (1 if k.is_action("speed_up") else -1))
	elif k.is_action("home"):
		fly_home()
	elif k.is_action("focus_hud") and not k.is_echo():
		Pad.focus_panels()
	else:
		for i in ToolPanel.TOOLS.size():
			if k.is_action("slot_%d" % (i + 1)) and not k.is_echo():
				Sound.play("ui_click")
				tools.choose(str(ToolPanel.TOOLS[i][0]))
				get_viewport().set_input_as_handled()
				return
		return
	get_viewport().set_input_as_handled()


func _apply_option(key: String) -> void:
	if key == "weather":
		return
	if key in Hud.VIEW_OPTIONS:
		view.set_option(key, Settings.on(key))
	elif key in ["quality", "palette"]:
		view.set_option(key, Settings.text(key))
	elif key == "text_size":
		view.set_option(key, Settings.num(key))
