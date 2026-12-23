class_name ScenarioWin
extends Win
## The scenarios as cards, and what the chosen one is about.

const CARD := Vector2(202, 176)

var _menu: MainMenu
var _cards: Dictionary = {}
var _chosen := ""
var _grid: GridContainer
var _about: VBoxContainer
var _friends: CheckBox


func _init(menu: MainMenu, first := "") -> void:
	super("Scenarios", Vector2(1160, 618))
	_menu = menu
	_chosen = first


func build() -> void:
	var cols := Ui.hbox(16 if Ui.screen().x >= 1000.0 else 10)
	cols.size_flags_vertical = Control.SIZE_EXPAND_FILL
	body.add_child(cols)
	_grid = GridContainer.new()
	_grid.add_theme_constant_override("h_separation", 6)
	_grid.add_theme_constant_override("v_separation", 6)
	for d in Trials.all():
		var card := _card(d)
		_cards[str(d["id"])] = card
		_grid.add_child(card)
	var left := Ui.scroll(_grid)
	left.size_flags_stretch_ratio = 2.0
	cols.add_child(left)
	_about = Ui.vbox(7)
	_friends = Form.check("Open to friends", false)
	Ui.tip(_friends, "Open to friends\nOthers can drop in over your network. Share the address from the pause menu.")
	var go := Ui.button("Begin", "", _start, "PrimaryButton")
	go.custom_minimum_size.x = 130
	var foot := Ui.hbox(8, [_friends, Ui.spacer(), go])
	var right := Ui.vbox(6, [Ui.scroll(_about), foot])
	right.size_flags_horizontal = Control.SIZE_FILL
	right.custom_minimum_size.x = 384.0 if Ui.screen().x >= 1000.0 else 282.0
	cols.add_child(right)
	_fit_cards()
	_choose(_chosen if _cards.has(_chosen) else str(Trials.all()[0]["id"]))


func fit() -> void:
	super()
	if _grid != null:
		_fit_cards()


func _fit_cards() -> void:
	var room := size.x - 100.0 - (384.0 if Ui.screen().x >= 1000.0 else 282.0)
	_grid.columns = clampi(int((room + 6.0) / (CARD.x + 6.0)), 1, 3)


func _card(d: Dictionary) -> Button:
	var id := str(d["id"])
	var b := Ui.button("", "", _choose.bind(id), "CardButton")
	b.toggle_mode = true
	b.accessibility_name = str(d["name"])
	b.accessibility_description = "%s %s" % [d["desc"], d["goal"]]
	b.custom_minimum_size = CARD
	b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var pic := TextureRect.new()
	pic.texture = Ui.sprite("ui", "scenario/" + id)
	pic.custom_minimum_size = Vector2(192, 128)
	pic.stretch_mode = TextureRect.STRETCH_KEEP_CENTERED
	pic.mouse_filter = Control.MOUSE_FILTER_IGNORE
	pic.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	var name := Ui.para(str(d["name"]), "Ink")
	var row := Ui.hbox(4, [name])
	name.custom_minimum_size.x = 100
	var best := Trials.best(id)
	if not best.is_empty() and int(best["medal"]) >= 0:
		row.add_child(Ui.img(Ui.icon("medal/" + Trials.MEDALS[int(best["medal"])]), 32))
	else:
		row.add_child(Ui.label(Trials.length(d).trim_prefix("about ").replace("minutes", "min"), "InkMuted"))
	row.custom_minimum_size.y = 32
	var v := Ui.vbox(2, [pic, row])
	v.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 5)
	b.add_child(v)
	TownsPage._grow(b, v)
	return b


func _choose(id: String) -> void:
	_chosen = id
	for k: String in _cards:
		(_cards[k] as Button).set_pressed_no_signal(k == id)
	for c in _about.get_children():
		_about.remove_child(c)
		c.queue_free()
	var d := Trials.def(id)
	_about.add_child(Ui.vbox(-2, [Ui.label(str(d["name"]), "Head"), Ui.para(str(d["desc"]))]))
	_about.add_child(Ui.para(str(d["setup"]), ""))
	_about.add_child(_point("objectives", str(d["goal"])))
	_about.add_child(_point("star", str(d["twist"])))
	_about.add_child(medals(d, -1))
	var best := Trials.best(id)
	if not best.is_empty():
		var runs := int(best["runs"])
		_about.add_child(Ui.para("Your best: %s, after %s." % [Trials.best_text(d, best), "one try" if runs == 1 else "%d tries" % runs], "Good"))
	var people: Array[Control] = [PeopleRow.new()]
	if Ui.screen().x >= 1000.0:
		people.push_front(Ui.label("People", "Muted"))
	_about.add_child(Ui.hbox(8, people))
	_about.add_child(Ui.para("A word of advice. " + str(d["hint"])))


static func _point(icon_id: String, text: String) -> Control:
	var i := Ui.img(Ui.icon(icon_id), 16)
	i.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	return Ui.hbox(8, [i, Ui.para(text, "")])


## What each medal takes, side by side. `got` is the best one that was earned, or -1.
static func medals(d: Dictionary, got: int) -> Control:
	var row := Ui.hbox(4)
	for i in 3:
		var text := Ui.para(Trials.mark(d, i), "")
		text.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		text.add_theme_constant_override("line_spacing", -3)
		var icon := Ui.img(Ui.icon("medal/" + Trials.MEDALS[i]), 32)
		icon.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
		var box := Ui.box("CardOnPanel" if got == i else "CardPanel", Ui.vbox(0, [icon, text]))
		box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		row.add_child(box)
	return row


func _start() -> void:
	_menu.start_solo.emit(Trials.fresh_name(str(Trials.def(_chosen)["name"])), {
		"new": true, "scenario": _chosen, "open": _friends.button_pressed})
