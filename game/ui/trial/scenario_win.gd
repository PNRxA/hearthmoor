class_name ScenarioWin
extends Win
## The scenarios as cards, and what the chosen one is about.

const CARD := Vector2(202, 176)
## In front of the ids of scenarios that players have made.
const MADE := "made:"

var _menu: MainMenu
var _cards: Dictionary = {}
var _chosen := ""
var _grid: GridContainer
var _about: VBoxContainer
var _friends: CheckBox


func _init(menu: MainMenu, first := "") -> void:
	super(Say.t("Scenarios"), Vector2(1160, 618))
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
		var id := str(d["id"])
		var best := Trials.best(id)
		var medal := int(best.get("medal", -1))
		var note := Trials.short_length(d)
		_add_card(id, str(d["name"]), Say.sentences([d["desc"], d["goal"]]), Ui.sprite("ui", "scenario/" + id), note, medal)
	for e in Trials.made():
		var id := MADE + str(e["id"])
		var pic: Texture2D = Workshop.picture(str(e["map"])) if e["map"] != null else null
		var file: Dictionary = Workshop.scenario(str(e["id"]))
		# It may have gone since the list was made. The others are still there.
		if file.is_empty():
			continue
		var d := Trials.from_file(file, bool(e.get("sample", false)))
		var note := Trials.short_length(d) if str(d["contest"]) != "none" else ""
		_add_card(id, str(e["name"]), Say.t("An example that came with the game.") if bool(e.get("sample", false)) else Say.t("Made by a player."),
			pic if pic != null else Ui.icon("workshop/scenario"), note, int(Trials.best_of(d).get("medal", -1)))
		# After a game we only know what it was called.
		if _chosen == MADE + "?" + str(e["name"]):
			_chosen = id
	var left := Ui.scroll(_grid)
	left.size_flags_stretch_ratio = 2.0
	cols.add_child(left)
	_about = Ui.vbox(7)
	_friends = Form.check(Say.t("Open to friends"), false)
	Ui.tip(_friends, Say.t("Open to friends\nOthers can drop in over your network. Share the address from the pause menu."))
	var go := Ui.button(Say.t("Begin"), "", _start, "PrimaryButton")
	go.custom_minimum_size.x = 130
	# With large letters on a small screen, both need a line of their own.
	var foot: BoxContainer = Ui.hbox(8, [_friends, Ui.spacer(), go]) if Ui.screen().x >= Ui.em(700.0) else Ui.vbox(4, [_friends, go])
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


func _add_card(id: String, title: String, about: String, picture: Texture2D, note: String, medal: int) -> void:
	var b := Ui.button("", "", _choose.bind(id), "CardButton")
	b.toggle_mode = true
	b.accessibility_name = title
	b.accessibility_description = about
	b.custom_minimum_size = CARD
	b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var pic := TextureRect.new()
	pic.texture = picture
	pic.custom_minimum_size = Vector2(192, 128)
	pic.stretch_mode = TextureRect.STRETCH_KEEP_CENTERED
	if id.begins_with(MADE):
		pic.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
		pic.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	pic.mouse_filter = Control.MOUSE_FILTER_IGNORE
	pic.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	var name := Ui.para(title, "Ink")
	name.custom_minimum_size.y = 32
	# In a corner of the picture, so that the name has the whole width of the card.
	if medal >= 0 or not note.is_empty():
		var corner := PanelContainer.new()
		corner.mouse_filter = Control.MOUSE_FILTER_IGNORE
		corner.add_theme_stylebox_override("panel", ThemeBuilder.flat(Color(Ui.INK, 0.7), 4))
		if medal >= 0:
			corner.add_child(Ui.img(Ui.icon("medal/" + Trials.MEDALS[medal]), 32))
		else:
			var length := Ui.label(note)
			length.add_theme_color_override("font_color", Ui.CREAM)
			corner.add_child(length)
		corner.set_anchors_preset(Control.PRESET_BOTTOM_RIGHT)
		corner.grow_horizontal = Control.GROW_DIRECTION_BEGIN
		corner.grow_vertical = Control.GROW_DIRECTION_BEGIN
		pic.add_child(corner)
	var v := Ui.vbox(2, [pic, name])
	v.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 5)
	b.add_child(v)
	TownsPage._grow(b, v)
	_cards[id] = b
	_grid.add_child(b)


func _choose(id: String) -> void:
	_chosen = id
	for k: String in _cards:
		(_cards[k] as Button).set_pressed_no_signal(k == id)
	for c in _about.get_children():
		_about.remove_child(c)
		c.queue_free()
	var d := _def(id)
	var name := Ui.para(str(d["name"]), "Head")
	_about.add_child(Ui.vbox(-2, [name, Ui.para(str(d["desc"]))]))
	# What players write may leave some of these out.
	if not str(d["setup"]).is_empty():
		_about.add_child(Ui.para(str(d["setup"]), ""))
	if not str(d["goal"]).is_empty():
		_about.add_child(_point("objectives", str(d["goal"])))
	if not str(d["twist"]).is_empty():
		_about.add_child(_point("star", str(d["twist"])))
	_about.add_child(medals(d, -1))
	var best := Trials.best_of(d)
	if not best.is_empty():
		var runs := int(best["runs"])
		_about.add_child(Ui.para("%s (%s)" % [Say.t("Your best: {result}", {result = Trials.best_text(d, best)}), Say.n(runs, "{n} try", "{n} tries")], "Good"))
	var people: Array[Control] = [PeopleRow.new()]
	if Ui.screen().x >= 1000.0:
		people.push_front(Ui.label(Say.c("a nation with its culture", "People"), "Muted"))
	_about.add_child(Ui.hbox(8, people))
	if not str(d["hint"]).is_empty():
		_about.add_child(Ui.para(Say.t("A word of advice. {advice}", {advice = d["hint"]})))


static func _def(id: String) -> Dictionary:
	return Trials.from_file(Workshop.scenario(id.trim_prefix(MADE)), Trials.is_sample(id.trim_prefix(MADE))) if id.begins_with(MADE) else Trials.def(id)


static func _point(icon_id: String, text: String) -> Control:
	var i := Ui.img(Ui.icon(icon_id), 16)
	i.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	return Ui.hbox(8, [i, Ui.para(text, "")])


## What each medal takes, side by side, or below each other with large letters. `got` is the best one that was earned, or -1.
static func medals(d: Dictionary, got: int) -> Control:
	if str(d["contest"]) == "none":
		return Ui.para(Say.t("Nothing is counted here. The story decides how it ends."))
	var large := Settings.num("text_size") > 1.3
	var row: BoxContainer = Ui.vbox(4) if large else Ui.hbox(4)
	for i in 3:
		var text := Ui.para(Trials.mark(d, i), "")
		text.horizontal_alignment = HORIZONTAL_ALIGNMENT_LEFT if large else HORIZONTAL_ALIGNMENT_CENTER
		text.add_theme_constant_override("line_spacing", -3)
		var icon := Ui.img(Ui.icon("medal/" + Trials.MEDALS[i]), 32)
		icon.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
		var box := Ui.box("CardOnPanel" if got == i else "CardPanel", Ui.hbox(8, [icon, text]) if large else Ui.vbox(0, [icon, text]))
		box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		row.add_child(box)
	return row


func _start() -> void:
	var opts := {"new": true, "open": _friends.button_pressed}
	if _chosen.begins_with(MADE):
		opts["custom_scenario"] = _chosen.trim_prefix(MADE)
	else:
		opts["scenario"] = _chosen
	_menu.start_solo.emit(Trials.fresh_name(str(_def(_chosen)["name"]).left(32).strip_edges()), opts)
