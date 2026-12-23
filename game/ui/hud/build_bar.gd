class_name BuildBar
extends VBoxContainer
## Categories and tools along the bottom. An open category shows its buildings as cards above.
## Keys: 1 to 6 open a category, then 1 to 0 pick a card.

# translate: what the buildings of a category are for
const CATEGORIES := {
	"civic": "Homes, faith, learning and delight", "gathering": "Food, wood, stone and ore", "industry": "Turn raw goods into better ones",
	"military": "Training, walls and towers", "infrastructure": "Docks and trading posts", "wonder": "One of each in the whole world",
}

## Walls are drawn as a line with their own tool; towns are founded by settlers.
const NOT_CARDS: Array[String] = ["wall", "town_center"]

## On a card: its picture, the space beside that and the one all around.
const PICTURE := 32
const GAP := 4
const MARGIN := 6

var open_category := ""
var _hud: Hud
var _tray: PanelContainer
var _bar: PanelContainer
## The keys on the buttons.
var _letters: Array[Label] = []
var _scroll: ScrollContainer
var _flow: HFlowContainer
var _tabs: Dictionary = {}
var _cards: Dictionary = {}
var _tools: Dictionary = {}
var _last: Dictionary = {}
## Something was just built, so the cards need not come back when placing ends.
var _done := false
## What the WorldView is busy with.
var _mode := ""


func _init(hud: Hud) -> void:
	_hud = hud


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	alignment = BoxContainer.ALIGNMENT_END
	add_theme_constant_override("separation", 4)
	_tray = PanelContainer.new()
	_tray.visible = false
	_tray.add_theme_stylebox_override("panel", ThemeBuilder._pad(Ui.panel("dark"), 8, 8, 8, 9))
	_tray.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	add_child(_tray)
	_flow = HFlowContainer.new()
	_flow.add_theme_constant_override("h_separation", 4)
	_flow.add_theme_constant_override("v_separation", 4)
	_scroll = Ui.scroll(_flow)
	_tray.add_child(_scroll)
	var row := Ui.hbox(3)
	var i := 1
	for id: String in CATEGORIES:
		var key := str(i)
		var b := _tab("category/" + id, key)
		b.pressed.connect(func() -> void: toggle(id))
		Ui.tip(b, "%s (%s)\n%s" % [Db.label("categories", id), key, Say.known(str(CATEGORIES[id]))])
		_tabs[id] = b
		row.add_child(b)
		i += 1
	var gap := Control.new()
	gap.custom_minimum_size.x = 6
	row.add_child(gap)
	for t: Array in [
		["road", "road", "tool_road", Say.t("Road ({tool_road})\n<<Drag|Mark both ends>> to lay a road. It bridges shallows too.") + Ui.colored("<<\n%s|>>" % Say.t("Hold Shift to remove roads."), Ui.MUTED)],
		["wall", "wall", "tool_wall", Say.t("Walls<< ({tool_wall})|>>\n<<Drag|Mark both ends of>> a line of stone walls. Place a gate to let your people through.")],
		["demolish", "demolish", "tool_demolish", Say.t("Demolish ({tool_demolish})\n<<Click|Pick>> a building to tear it down. You get some of the materials back.")],
	]:
		var b := _tab(str(t[1]), Ui.key(str(t[2])))
		b.pressed.connect(tool.bind(str(t[0])))
		Ui.tip(b, Ui.keyed.bind(str(t[3])))
		_tools[str(t[0])] = b
		row.add_child(b)
	var bar := PanelContainer.new()
	_bar = bar
	add_to_group(Navigator.SCOPE)
	Pad.changed.connect(_shelf)
	Pad.changed.connect(_show_letters)
	Settings.changed.connect(func(key: String) -> void:
		if key == "hints":
			_show_letters())
	_show_letters()
	bar.add_theme_stylebox_override("panel", ThemeBuilder._pad(Ui.panel("dark"), 8, 6, 8, 8))
	bar.add_child(row)
	bar.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	add_child(bar)
	Game.own_updated.connect(_refresh)
	Game.civs_updated.connect(_refresh)
	_hud.view.mode_changed.connect(_on_mode)
	Ui.scale_changed.connect(_fit)
	_shelf()
	_fit()


func _tab(icon_id: String, key: String) -> Button:
	var b := Ui.button("", icon_id, Callable(), "IconButton")
	b.toggle_mode = true
	b.custom_minimum_size = Vector2(46, 46)
	if not key.is_empty():
		var l := Ui.label(key, "Shadowed")
		l.position = Vector2(4, 1)
		_letters.append(l)
		b.add_child(l)
	return b


## What stands in a drawer, in order.
static func cards_of(category: String) -> Array[String]:
	var out: Array[String] = []
	for d: Dictionary in Db.list("buildings"):
		if str(d["category"]) == category and not str(d["id"]) in NOT_CARDS and (Wild.awake() or not bool(d["wild"])):
			out.append(str(d["id"]))
	return out


# With a gamepad the bar is a shelf that opens on a button, and a window of its own as far as the focus is concerned.

func _show_letters() -> void:
	for l in _letters:
		l.visible = Settings.on("hints") and not Pad.on


func _shelf() -> void:
	var up := _tray.visible
	_bar.visible = up or not Pad.on
	if up and Pad.on:
		remove_meta("nav_off")
	else:
		set_meta("nav_off", true)
	Pad.nav.look_again()


func first_focus() -> Control:
	return _cards.values()[0] if not _cards.is_empty() else null


func pad_action(action: String, pressed: bool) -> bool:
	match action:
		"nav_prev_tab", "nav_next_tab":
			if pressed:
				var ids := CATEGORIES.keys()
				open(str(ids[posmod(ids.find(open_category) + (1 if action == "nav_next_tab" else -1), ids.size())]))
				remove_meta("nav_last")
				Pad.nav.keep()
				Pad.nav.focus(first_focus(), true)
			return true
		"back", "pad_build":
			if pressed:
				open("")
			return true
		"nav_prev_window", "nav_next_window":
			return true
	return false


func pad_hints() -> Array[Array]:
	return [["nav_accept", Say.t("Take it")], ["nav_prev_tab+nav_next_tab", Say.t("Drawers")], ["back", Say.t("Close")], ["nav_tips", Say.t("Hide tips") if Pad.tips else Say.t("Show tips")]]


func toggle(id: String) -> void:
	open("" if open_category == id else id)


func open(id: String) -> void:
	open_category = id
	for k: String in _tabs:
		(_tabs[k] as Button).set_pressed_no_signal(k == id)
	_tray.visible = not id.is_empty()
	_shelf()
	if id.is_empty():
		Ui.hide_tip()
		return
	_hud.close_panels()
	_hud.view.cancel_mode()
	for c in _flow.get_children():
		_flow.remove_child(c)
		c.queue_free()
	_cards.clear()
	_last.clear()
	var n := 1
	for kind in cards_of(id):
		var card := _card(Db.building(kind), str(n % 10) if n <= 10 and id != "wonder" else "")
		_cards[kind] = card
		_flow.add_child(card)
		n += 1
	_refresh()
	_fit()
	Ui.pop_in(_tray)
	Sound.play("ui_open")


## A building was put down.
func placed() -> void:
	_done = true


## Picks the `n`th card, counting from 1.
func pick(n: int) -> void:
	if n <= _cards.size():
		_place(str(_cards.keys()[n - 1]))


func _fit() -> void:
	var roomy := Ui.screen().x >= 1000.0
	var px := 46.0 if roomy else 36.0
	for b: Button in _tabs.values() + _tools.values():
		b.theme_type_variation = "IconButton" if roomy else "TightButton"
		b.custom_minimum_size = Vector2(px, px)
	if open_category.is_empty():
		return
	var s := Ui.screen()
	var card := _size()
	for b: Button in _cards.values():
		b.custom_minimum_size = card
	var columns := clampi(int((_hud.free_width() - 12.0) / (card.x + 4.0)), 2, 6)
	columns = mini(columns, maxi(2, _cards.size()))
	var rows := ceili(float(_cards.size()) / columns)
	var h := rows * (card.y + 4.0) - 4.0
	var room := s.y - 190.0 - HintBar.room()
	var bar := 24.0 if h > room else 0.0
	# Left to itself, the scroll bar of a drawer that is only just growing takes the room of a column, and then stays for want of it.
	_scroll.vertical_scroll_mode = ScrollContainer.SCROLL_MODE_AUTO if h > room else ScrollContainer.SCROLL_MODE_SHOW_NEVER
	_scroll.custom_minimum_size = Vector2(columns * (card.x + 4.0) - 4.0 + bar, minf(h, room))
	_tray.reset_size()


## Of every card: wide enough for the longest text on one of them, as long as two fit side by side. What is needed counts even once it is
## known, or the cards would jump about.
func _size() -> Vector2:
	var wide := 0.0
	for id: String in _cards:
		var name: Label = (_cards[id] as Button).get_meta("name")
		var row := name.get_parent() as Control
		var tech := str(Db.tech(str(Db.building(id).get("tech"))).get("name", ""))
		wide = maxf(wide, maxf(_width(name, name.text) + row.get_combined_minimum_size().x - name.get_combined_minimum_size().x, _width(name, tech)))
	var most := floorf((_hud.free_width() - 12.0) / 2.0) - 4.0
	return Vector2(maxf(Ui.em(167.0), minf(ceilf(wide) + PICTURE + GAP + 2.0 * MARGIN + 1.0, most)), Ui.em(50.0))


static func _width(label: Label, text: String) -> float:
	return label.get_theme_font("font").get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, label.get_theme_font_size("font_size")).x


func _card(d: Dictionary, key: String) -> Button:
	var id := str(d["id"])
	var b := Ui.button("", "", _place.bind(id), "CardButton")
	var name := Ui.label(str(d["name"]).trim_prefix("The "), "Ink")
	Ui.clip(name)
	name.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var cost := Tokens.new(true).compact()
	cost.size_flags_horizontal = Control.SIZE_FILL
	cost.clip_contents = true
	var why := Ui.label("", "Ink")
	Ui.clip(why)
	var top := Ui.hbox(2, [name])
	if not key.is_empty() and Settings.on("hints") and not Pad.on:
		top.add_child(Ui.label(key, "InkMuted"))
	why.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var v := Ui.vbox(-1, [top, cost, why])
	v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	v.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var pic := Ui.img(Ui.icon("building/" + id), PICTURE)
	# On the picture, where it leaves the words their room.
	var lock := Ui.img(Ui.icon("lock"), 16)
	lock.set_anchors_preset(Control.PRESET_CENTER)
	lock.offset_left = 2.0
	lock.offset_right = 18.0
	lock.offset_top = 2.0
	lock.offset_bottom = 18.0
	pic.add_child(lock)
	var h := Ui.hbox(GAP, [pic, v])
	h.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, MARGIN)
	b.add_child(h)
	b.set_meta("cost", cost)
	b.set_meta("why", why)
	b.set_meta("lock", lock)
	b.set_meta("name", name)
	b.set_meta("pic", pic)
	b.accessibility_name = str(d["name"])
	Ui.tip(b, Tips.building.bind(id))
	return b


func _refresh() -> void:
	if not _tray.visible:
		return
	for id: String in _cards:
		var b: Button = _cards[id]
		var d := Db.building(id)
		var reason: String = Game.building_locked_reason(id)
		var afford: bool = Game.can_afford(d["cost"] as Dictionary)
		var cost: Tokens = b.get_meta("cost")
		var why: Label = b.get_meta("why")
		cost.visible = reason.is_empty()
		why.visible = not reason.is_empty()
		(b.get_meta("lock") as Control).visible = why.visible
		if reason.is_empty():
			cost.set_cost(d["cost"] as Dictionary)
			cost.custom_minimum_size.x = 0.0
		else:
			# The padlock says that it is needed, and there is little room.
			var tech: String = Game.building_missing_tech(id)
			why.text = reason if tech.is_empty() else Db.label("techs", tech)
		var state := reason + str(afford)
		if _last.get(id) != state:
			_last[id] = state
			b.disabled = not reason.is_empty()
			var about := Ui.spoken(str(d.get("desc", "")))
			b.accessibility_description = about if reason.is_empty() else Say.sentences([Say.stop(reason), about])
			(b.get_meta("pic") as TextureRect).self_modulate = Color(0.55, 0.52, 0.6, 0.8) if b.disabled else Color.WHITE


func _place(id: String) -> void:
	var reason: String = Game.building_locked_reason(id)
	if not reason.is_empty():
		_hud.toast(reason)
		return
	_hud.view.begin_placement(id)
	_hud.set_prompt("[i building/%s] %s   %s" % [id, Db.label("buildings", id),
		Ui.colored("<<%s|>>" % Say.t("Click to build. Hold Shift to place more. Right click to stop."), Ui.MUTED)])
	_hud._pad.shelf_at(open_category)


## Takes up a tool, or puts it away when it is already in hand.
func tool(id: String) -> void:
	var remove := id == "remove_road" or id == "road" and Input.is_key_pressed(KEY_SHIFT)
	if _mode == ("remove_road" if remove else id):
		_hud.view.cancel_mode()
		return
	_hud.close_panels()
	open("")
	var tap := Settings.on("tap_drag")
	var stop := "<< %s|>>" % Say.t("Right click to stop.")
	match id:
		"road", "remove_road":
			_hud.view.begin_road(remove)
			var how := Say.t("<<Click|Mark>> both ends of the roads to remove.") if tap else Say.t("<<Drag|Mark both ends>> over roads to remove them.")
			if not remove:
				how = (Say.t("<<Click|Mark>> both ends to lay a road.") if tap else Say.t("<<Drag|Mark both ends>> to lay a road.")) + stop
			_hud.set_prompt("[i road] " + how)
		"wall":
			_hud.view.begin_wall()
			_hud.set_prompt("[i wall] " + (Say.t("<<Click|Mark>> both ends to raise a wall.") if tap else Say.t("<<Drag|Mark both ends>> to raise a wall.")) + stop)
		"demolish":
			_hud.view.begin_demolish()
			_hud.set_prompt("[i demolish] " + Say.t("<<Click|Pick>> a building to tear it down.") + stop)


func _on_mode(mode: String) -> void:
	_mode = mode
	# Get out of the way while something is being placed.
	if mode.is_empty() and _done:
		open("")
	# With a gamepad one building is swapped for the next without a pause between them.
	_done = _done and Pad.on and not mode.is_empty()
	_tray.visible = not open_category.is_empty() and mode.is_empty()
	_shelf()
	if _tray.visible:
		_refresh()
	else:
		Ui.hide_tip()
	for id: String in _tools:
		(_tools[id] as Button).set_pressed_no_signal(mode.contains(id))
