class_name GazettePage
extends VBoxContainer
## The town gazette, laid out like a newspaper: one sheet for each season, the latest first.

var _sheet: VBoxContainer
var _older: Button
var _newer: Button
var _which: Label
## Counted from the latest.
var _back := 0
var _key := ""
## The latest issue anybody has looked at. Issues of another realm count from one again.
static var _read := 0


func _init() -> void:
	size_flags_vertical = Control.SIZE_EXPAND_FILL
	add_theme_constant_override("separation", 6)
	_older = Ui.button(Say.t("Older"), "arrow_left", _turn.bind(1), "SmallButton")
	_newer = Ui.button(Say.t("Newer"), "arrow_right", _turn.bind(-1), "SmallButton")
	_which = Ui.label("", "Muted")
	_which.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_which.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	add_child(Ui.hbox(8, [_older, _which, _newer]))
	_sheet = Ui.vbox(8)
	add_child(Ui.scroll(_sheet))
	Game.folk_updated.connect(refresh)


## Whether there is an issue that nobody has looked at yet.
static func unread() -> bool:
	var all: Array = Folk.own().get("gazettes", [])
	if all.is_empty():
		return false
	var latest := int((all.back() as Dictionary)["issue"])
	_read = mini(_read, latest)
	return latest > _read


func _turn(by: int) -> void:
	_back += by
	refresh()


func refresh() -> void:
	var all: Array = Folk.own()["gazettes"]
	_back = clampi(_back, 0, maxi(0, all.size() - 1))
	_older.disabled = _back >= all.size() - 1
	_newer.disabled = _back <= 0
	var key := "%d %d" % [(all.back() as Dictionary)["issue"] if not all.is_empty() else -1, _back]
	if key == _key:
		return
	_key = key
	HudWin.clear(_sheet)
	if all.is_empty():
		_which.text = ""
		_sheet.add_child(Ui.para(Say.t("The first issue comes out at the end of the season. The editor is sharpening a pencil.")))
		return
	var g: Dictionary = all[all.size() - 1 - _back]
	# It tells of the season that ended when it came out.
	_read = maxi(_read, int(g["issue"]))
	_which.text = Say.t("No. {n}, {date}", {n = int(g["issue"]), date = Timeline.when(maxi(0, int(g["tick"]) - 100))})
	_print(g)


func _print(g: Dictionary) -> void:
	var tight := Ui.screen().x < 1000.0
	var name := Ui.label(str(g["name"]), "Title")
	name.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	name.clip_text = true
	var motto := Ui.label(str(g["motto"]), "Muted")
	motto.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_sheet.add_child(name)
	_sheet.add_child(motto)
	_sheet.add_child(_rule())
	var stories: Array = g["stories"]
	var left := Ui.vbox(10, [_story(stories[0] as Dictionary, true)])
	left.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	left.size_flags_stretch_ratio = 1.5
	var right := Ui.vbox(10)
	right.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	for i in range(1, stories.size()):
		(left if i % 2 == 0 or tight else right).add_child(_story(stories[i] as Dictionary, false))
	left.add_child(_column(Say.t("In brief"), g["small"] as Array))
	left.add_child(_column(Say.t("Letters"), [Say.quote(str(g["letter"]))]))
	right.add_child(_column(Say.t("Register"), g["register"] as Array))
	right.add_child(_column(Say.t("Small advertisements"), g["ads"] as Array))
	var cols: BoxContainer = Ui.vbox(12, [left, right]) if tight else Ui.hbox(20, [left, right])
	_sheet.add_child(cols)
	_sheet.add_child(_rule())
	var weather := Ui.para(str(g["weather"]))
	weather.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_sheet.add_child(weather)


func _story(s: Dictionary, lead: bool) -> Control:
	var head := Ui.para(str(s["head"]), "Head")
	if lead:
		head.add_theme_font_size_override("font_size", Ui.font_px(48) if Ui.screen().x >= 1200.0 and str(s["head"]).length() < 34 else Ui.font_px(24))
	return Ui.vbox(2, [head, Ui.para(str(s["body"]), "")])


func _column(title: String, lines: Array) -> Control:
	var v := Ui.vbox(4, [Ui.label(title, "Amber")])
	for l: String in lines:
		v.add_child(Ui.para(l, ""))
	return Ui.box("PageInsetPanel", v)


func _rule() -> Control:
	var r := Panel.new()
	r.add_theme_stylebox_override("panel", Ui.panel("divider"))
	r.custom_minimum_size.y = maxf(8.0, float(Ui.frame("ui", "panel/divider").get("h", 8)))
	return r
