class_name MapPad
extends ViewPad
## A gamepad on the map: orders, wheels and quick jumps. Lives in the HUD. What the buttons are is up to `Bindings`.

## The four that move by a tile, while they are where they usually are.
const NUDGE := "prev_idle+next_alert+focus_hud+next_idle"

var hud: Hud
var _town := -1
var _idle := -1
var _news := 0
var _news_at := 0
## The focus went into the panels for the sake of what is selected.
var _for_card := false
var _shelf := "civic"
var _spots_ok := false


func _init(owner_hud: Hud) -> void:
	super(owner_hud.view)
	hud = owner_hud


func _ready() -> void:
	hud.view.mode_changed.connect(func(mode: String) -> void:
		if not mode.is_empty():
			leave_hud())
	hud.view.selection_changed.connect(func(sel: Dictionary) -> void:
		if _for_card and str(sel.get("type", "none")) == "none":
			leave_hud())
	super()


func _on_pad() -> void:
	super()
	hud.layout()


## The controller's battery is empty. A ruler who is alone gets a moment to find another.
func lost_pad() -> void:
	if Hud.may_set_speed():
		hud.open_menu()
	hud.toast(Say.t("The gamepad is gone"), false)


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
			_open_wheel(action, Say.t("Orders") if hud._selection.has_units() else Say.t("Commands"), _orders() if hud._selection.has_units() else _commands())
		"pad_windows" when pressed:
			if not hud._must_answer():
				_open_wheel(action, Say.t("Windows"), _windows())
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
		hud.toast(Say.t("No news to fly to"), false)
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

func _orders() -> Array[Dictionary]:
	return hud._selection._units.orders()


func _commands() -> Array[Dictionary]:
	var out: Array[Dictionary] = []
	if Hud.may_set_speed():
		var speed := int(Game.world().get("speed", 1))
		out.append(_entry("play" if speed == 0 else "pause", Say.t("Go on") if speed == 0 else Say.t("Pause"), hud.do_action.bind("pause_game")))
		out.append(_entry("faster", Say.t("Faster"), hud.do_action.bind("speed_up"), speed == 3))
		out.append(_entry("play", Say.t("Slower"), hud.do_action.bind("speed_down"), speed in [0, 1] and not Settings.on("half_speed") or speed == Hud.HALF))
	out.append(_entry("road", Say.t("Roads"), hud._build.tool.bind("road")))
	out.append(_entry("close", Say.t("Remove roads"), hud._build.tool.bind("remove_road")))
	out.append(_entry("wall", Say.t("Walls"), hud._build.tool.bind("wall")))
	out.append(_entry("demolish", Say.t("Demolish"), hud._build.tool.bind("demolish")))
	out.append(_entry("overlay", Say.t("Overlays"), act.bind("overlay", true)))
	out.append(_entry("zoom_out", Say.t("Map size"), func() -> void: hud._map.toggle_zoom()))
	out.append(_entry("ping", Say.t("Point here"), func() -> void: Game.ping_map(hud.view.pad_tile())))
	return out


func _windows() -> Array[Dictionary]:
	var out: Array[Dictionary] = []
	for id: String in Hud.PANELS:
		var spec: Array = Hud.PANELS[id]
		var news: bool = (hud._badges[id] as Control).visible
		out.append(_entry(str(spec[0]), str(spec[2]).get_slice(" (", 0), hud.toggle_panel.bind(id), false, news, Say.t("Something new") if news else ""))
	out.append(_entry("chat", Say.t("Chat"), hud.do_action.bind("chat")))
	out.append(_entry("players", Say.t("Players"), func() -> void: hud._toggle_players()))
	return out


# --- What to say about it ----------------------------------------------------------------

func hints() -> Array[Array]:
	if wheel != null:
		return wheel.hints()
	var mode := hud._mode
	if mode.begins_with("place:"):
		return [["pad_select", Say.t("Build here")], [NUDGE, Say.t("One tile")], ["pad_prev_town+pad_next_town", Say.t("Another building")], ["back", Say.t("Done")]]
	if mode in ["road", "wall", "remove_road"]:
		var begun: bool = hud.view.pad_drawing()
		return [["pad_select", Say.t("Draw to here") if begun else Say.t("Begin here")], [NUDGE, Say.t("One tile")],
			["back", Say.t("Let go of the line") if begun else Say.t("Done")]]
	if mode == "demolish":
		return [["pad_select", Say.t("Tear down")], ["back", Say.t("Done")]]
	if mode.begins_with("target:"):
		# translators: what a button of the gamepad does: point at this place
		return [["pad_select", Say.t("Here")], ["back", Say.t("Never mind")]]
	var out: Array[Array] = []
	if hud._selection.has_units():
		out = [["pad_order", Say.t("Go or attack")], ["pad_wheel", Say.t("Orders")], ["focus_hud", Say.t("Look at them")], ["pad_select", Say.t("Select")], ["pad_box", Say.t("Select several")], ["back", Say.t("Let go")]]
	elif hud._selection.has_selection():
		# translators: what buttons of the gamepad do
		out = [["focus_hud", Say.t("Manage")], ["pad_select", Say.t("Select")], ["pad_build", Say.t("Build")], ["back", Say.t("Close")]]
	else:
		out = [["pad_select", Say.t("Select")], ["pad_build", Say.t("Build")], ["pad_box", Say.t("Select several")], ["pad_wheel", Say.t("Commands")], ["pad_windows", Say.t("Windows")],
			# translators: what buttons of the gamepad do. Home is to fly to the capital
			["next_idle", Say.t("Idle squads")], ["next_alert", Say.t("News")], ["pad_prev_town+pad_next_town", Say.t("Towns")], ["home", Say.t("Home")]]
	if adviser() != null and not hud._selection.has_selection():
		out.push_front(["focus_hud", Say.t("Adviser")])
	if hud._popups.waiting() and not hud._selection.has_selection():
		# translators: what a button of the gamepad does: answer somebody who waits
		out.push_front(["next_alert", Say.t("Answer")])
	return out
