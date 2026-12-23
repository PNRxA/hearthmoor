class_name MapPad
extends Node
## A gamepad on the map: the cursor, orders, wheels and quick jumps. Lives in the HUD. What the buttons are is up to `Bindings`.

const ZOOM_REPEAT := 0.24
## The four that move by a tile, while they are where they usually are.
const NUDGE := "prev_idle+next_alert+focus_hud+next_idle"

var hud: Hud
var wheel: Wheel
## The button that opened the wheel, so that letting go of it chooses.
var _wheel_by := ""
var _zoom := 0.0
var _town := -1
var _idle := -1
var _news := 0
var _news_at := 0
## The focus went into the panels for the sake of what is selected.
var _for_card := false
var _shelf := "civic"
var _spots_ok := false


func _init(owner_hud: Hud) -> void:
	hud = owner_hud


func _ready() -> void:
	Pad.map = self
	Pad.changed.connect(_on_pad)
	hud.view.mode_changed.connect(func(mode: String) -> void:
		if not mode.is_empty():
			leave_hud())
	hud.view.selection_changed.connect(func(sel: Dictionary) -> void:
		if _for_card and str(sel.get("type", "none")) == "none":
			leave_hud())
	_on_pad()


func _exit_tree() -> void:
	if Pad.map == self:
		Pad.map = null
		Pad.nav.in_hud = false


func _on_pad() -> void:
	hud.view.set_pad(Pad.on)
	if not Pad.on:
		_close_wheel()
	hud.layout()


## The controller's battery is empty. A ruler who is alone gets a moment to find another.
func lost_pad() -> void:
	if Hud.may_set_speed():
		hud.open_menu()
	hud.toast("The gamepad is gone", false)


# --- The panels on screen --------------------------------------------------------

func hud_scope() -> Control:
	return hud._root


func enter_hud(at: Control = null) -> void:
	Pad.nav.in_hud = true
	Pad.nav.look_again()
	_for_card = false
	Pad.nav.keep()
	var first := at
	if first == null and hud._selection.visible:
		_for_card = true
		first = hud._selection
	if first == null:
		first = adviser()
	if first == null:
		first = hud._research if hud._research.is_visible_in_tree() else hud._root
	for c in Pad.nav.stops(first):
		if not c.has_meta("nav_late"):
			Pad.nav.focus(c)
			return


## The box of the guided first game, while it is there.
func adviser() -> Control:
	for n in get_tree().get_nodes_in_group(Navigator.EXTRA):
		if (n as Control).is_visible_in_tree():
			return n
	return null


func leave_hud() -> void:
	if Pad.nav.in_hud:
		Pad.nav.in_hud = false
		Pad.nav.look_again()
	hud._overlays.visible = false
	_for_card = false


## Whether a window belongs to the game, and not to what lies over it, like a lost connection.
func has_window(w: Control) -> bool:
	return hud._windows.has(w)


func turns_windows() -> bool:
	return not hud._panel_id.is_empty()


## From one big window to the next, in the order of their buttons.
func turn_window(by: int) -> bool:
	if hud._panel_id.is_empty():
		return false
	var ids := Hud.PANELS.keys()
	hud.toggle_panel(str(ids[posmod(ids.find(hud._panel_id) + by, ids.size())]))
	return true


# --- Every frame -------------------------------------------------------------------

func _process(delta: float) -> void:
	if not Pad.on:
		return
	if wheel != null and Pad.nav.scope() != null:
		_close_wheel()
	var free: bool = wheel == null and Pad.nav.scope() == null
	hud.view.pad_push(Pad.stick("l") * Settings.num("cursor_speed") if free else Vector2.ZERO)
	var tilt := Pad.stick("r").y * (-1.0 if Settings.on("invert_zoom") else 1.0) if free else 0.0
	_zoom = maxf(0.0, _zoom - delta)
	if absf(tilt) < 0.5:
		_zoom = 0.0
	elif _zoom <= 0.0:
		_zoom = ZOOM_REPEAT
		hud.view.pad_zoom(-1 if tilt > 0.0 else 1)


# --- Buttons ------------------------------------------------------------------------

func act(action: String, pressed: bool) -> void:
	if wheel != null:
		_act_wheel(action, pressed)
		return
	var busy := not hud._mode.is_empty()
	match action:
		"pad_select":
			if pressed:
				_select()
			else:
				hud.view.pad_press(false)
		"pad_order" when pressed:
			_order()
		"back" when pressed:
			back()
		"pad_box":
			if not busy:
				hud.view.pad_box(pressed)
		"pad_wheel" when pressed:
			_open_wheel(action, "Orders" if hud._selection.has_units() else "Commands", _orders() if hud._selection.has_units() else _commands())
		"pad_windows" when pressed:
			if not hud._must_answer():
				_open_wheel(action, "Windows", _windows())
		"pad_menu" when pressed:
			if not hud._windows.is_empty() and hud._windows.back() is PauseMenu:
				hud._back()
			else:
				hud.open_menu()
			Pad.nav.look_again()
		"pad_build" when pressed:
			open_shelf()
		"pad_prev_town" when pressed:
			_swap_card(-1) if busy else _next_town(-1)
		"pad_next_town" when pressed:
			_swap_card(1) if busy else _next_town(1)
		"focus_hud", "next_alert", "next_idle", "prev_idle":
			if pressed and busy:
				hud.view.pad_nudge({"focus_hud": Vector2i.DOWN, "next_alert": Vector2i.UP, "next_idle": Vector2i.RIGHT, "prev_idle": Vector2i.LEFT}[action])
			elif pressed:
				hud.do_action(action)
		"overlay" when pressed:
			hud.do_action(action)
			if hud._overlays.visible:
				enter_hud(hud._overlays)
		"players":
			hud.show_players(pressed)
		_:
			if pressed:
				hud.do_action(action)
				Pad.nav.look_again()


func _select() -> void:
	var mode := hud._mode
	hud.view.pad_press(true)
	if mode.is_empty():
		return
	if not hud._spot_ok and not mode.begins_with("target"):
		Pad.rumble(0.35, 0.16)
		Sound.play("ui_error")
		return
	Pad.rumble(0.25, 0.07)
	hud.hear_select(mode)


func _order() -> void:
	if hud._mode.is_empty() and hud._selection.has_selection():
		hud.view.pad_order()
		if hud._selection.has_units():
			hud.hear_order(false)
			Pad.rumble(0.15, 0.05)


## Closes the topmost thing. Unlike Esc it never opens the menu, which has a button of its own.
func back() -> void:
	if bool(hud.view.pad_cancel()):
		return
	if hud._windows.is_empty() and not hud._players.visible and hud._mode.is_empty() and hud._build.open_category.is_empty() and not hud._overlays.visible and not hud._selection.has_selection():
		return
	hud._back()


func open_shelf(category := "") -> void:
	if not hud._mode.is_empty():
		hud.view.cancel_mode()
	leave_hud()
	hud.close_panels()
	hud._build.open(category if not category.is_empty() else _shelf)
	Pad.nav.look_again()


## The shelf remembers its drawer.
func shelf_at(category: String) -> void:
	if not category.is_empty():
		_shelf = category


## While something is being placed: the neighbouring card of its drawer, as long as it can be built.
func _swap_card(by: int) -> void:
	if not hud._mode.begins_with("place:"):
		return
	var kind := hud._mode.trim_prefix("place:")
	var cards := BuildBar.cards_of(str(Db.building(kind).get("category", "")))
	var at := cards.find(kind)
	for i in cards.size():
		at = posmod(at + by, cards.size())
		if str(Game.building_locked_reason(cards[at])).is_empty():
			hud._build._place(cards[at])
			return


func _next_town(by: int) -> void:
	var towns: PackedInt32Array = Game.my_buildings("town_center")
	if towns.is_empty():
		return
	_town = posmod(towns.find(_town) + by, towns.size()) if towns.has(_town) else 0
	var b: Dictionary = Game.building(towns[_town])
	_town = towns[_town]
	if b.is_empty():
		return
	hud.view.focus_tile((b["at"] as Vector2i) + Vector2i.ONE)
	if towns.size() > 1 and b.get("name") != null:
		hud.toast(str(b["name"]), false)


## Whatever waits for an answer first, then the news that happened somewhere, the latest first.
func next_alert() -> void:
	if Pad.on:
		for c: Control in hud._popups.get_children():
			if c.visible and hud._popups.is_visible_in_tree():
				enter_hud(c.get_parent() as Control)
				return
	var news := hud.notices.places()
	if news.is_empty():
		hud.toast("No news to fly to", false)
		return
	# A new look starts at the top again.
	if Time.get_ticks_msec() - _news_at > 6000:
		_news = 0
	_news_at = Time.get_ticks_msec()
	var n: Array = news[_news % news.size()]
	_news += 1
	hud.view.focus_tile(n[0] as Vector2i)
	Ui.flash(n[1] as Control)


# --- Wheels ---------------------------------------------------------------------------

func _open_wheel(by: String, title: String, entries: Array[Dictionary]) -> void:
	if entries.is_empty():
		return
	leave_hud()
	_wheel_by = by
	wheel = Wheel.new(title, entries)
	wheel.ended.connect(_close_wheel)
	Ui.layer_root(30, self).add_child(wheel)


func _close_wheel() -> void:
	if wheel != null:
		wheel.get_parent().get_parent().queue_free()
		wheel = null


func _act_wheel(action: String, pressed: bool) -> void:
	if action == _wheel_by:
		if pressed:
			wheel.finish(false)
		else:
			wheel.released()
	elif not pressed:
		return
	elif action == "pad_select":
		wheel.finish(true)
	elif action == "back" or action == "pad_menu":
		wheel.finish(false)
	elif action in ["next_idle", "focus_hud"]:
		wheel.turn(1)
	elif action in ["prev_idle", "next_alert"]:
		wheel.turn(-1)


static func _entry(icon: Variant, text: String, action: Callable, off := false, lit := false, note := "") -> Dictionary:
	return {"icon": icon, "text": text, "action": action, "off": off, "lit": lit, "note": note}


func _orders() -> Array[Dictionary]:
	return hud._selection._units.orders()


func _commands() -> Array[Dictionary]:
	var out: Array[Dictionary] = []
	if Hud.may_set_speed():
		var speed := int(Game.world().get("speed", 1))
		out.append(_entry("play" if speed == 0 else "pause", "Go on" if speed == 0 else "Pause", hud.do_action.bind("pause_game")))
		out.append(_entry("faster", "Faster", hud.do_action.bind("speed_up"), speed == 3))
		out.append(_entry("play", "Slower", hud.do_action.bind("speed_down"), speed in [0, 1] and not Settings.on("half_speed") or speed == Hud.HALF))
	out.append(_entry("road", "Roads", hud._build.tool.bind("road")))
	out.append(_entry("close", "Remove roads", hud._build.tool.bind("remove_road")))
	out.append(_entry("wall", "Walls", hud._build.tool.bind("wall")))
	out.append(_entry("demolish", "Demolish", hud._build.tool.bind("demolish")))
	out.append(_entry("overlay", "Overlays", act.bind("overlay", true)))
	out.append(_entry("zoom_out", "Map size", func() -> void: hud._map.toggle_zoom()))
	out.append(_entry("ping", "Point here", func() -> void: Game.ping_map(hud.view.pad_tile())))
	return out


func _windows() -> Array[Dictionary]:
	var out: Array[Dictionary] = []
	for id: String in Hud.PANELS:
		var spec: Array = Hud.PANELS[id]
		var news: bool = (hud._badges[id] as Control).visible
		out.append(_entry(str(spec[0]), str(spec[2]).get_slice(" (", 0), hud.toggle_panel.bind(id), false, news, "Something new" if news else ""))
	out.append(_entry("chat", "Chat", hud.do_action.bind("chat")))
	out.append(_entry("players", "Players", func() -> void: hud._toggle_players()))
	return out


# --- What to say about it ----------------------------------------------------------------

func hints() -> Array[Array]:
	if wheel != null:
		return wheel.hints()
	var mode := hud._mode
	if mode.begins_with("place:"):
		return [["pad_select", "Build here"], [NUDGE, "One tile"], ["pad_prev_town+pad_next_town", "Another building"], ["back", "Done"]]
	if mode in ["road", "wall", "remove_road"]:
		var begun: bool = hud.view.pad_drawing()
		return [["pad_select", "Draw to here" if begun else "Begin here"], [NUDGE, "One tile"],
			["back", "Let go of the line" if begun else "Done"]]
	if mode == "demolish":
		return [["pad_select", "Tear down"], ["back", "Done"]]
	if mode.begins_with("target:"):
		return [["pad_select", "Here"], ["back", "Never mind"]]
	var out: Array[Array] = []
	if hud._selection.has_units():
		out = [["pad_order", "Go or attack"], ["pad_wheel", "Orders"], ["focus_hud", "Look at them"], ["pad_select", "Select"], ["pad_box", "Select several"], ["back", "Let go"]]
	elif hud._selection.has_selection():
		out = [["focus_hud", "Manage"], ["pad_select", "Select"], ["pad_build", "Build"], ["back", "Close"]]
	else:
		out = [["pad_select", "Select"], ["pad_build", "Build"], ["pad_box", "Select several"], ["pad_wheel", "Commands"], ["pad_windows", "Windows"],
			["next_idle", "Idle squads"], ["next_alert", "News"], ["pad_prev_town+pad_next_town", "Towns"], ["home", "Home"]]
	if adviser() != null and not hud._selection.has_selection():
		out.push_front(["focus_hud", "Adviser"])
	if hud._popups.waiting() and not hud._selection.has_selection():
		out.push_front(["next_alert", "Answer"])
	return out
