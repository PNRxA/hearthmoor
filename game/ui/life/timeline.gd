class_name Timeline
extends Control
## One lane for each realm, with an icon wherever something happened. Hover one to read it.

const LANE := 30.0
const NAMES := 130.0
## What each kind of event looks like. Kinds that are missing are left to the written chronicle.
const ICONS := {"founded": "home", "town": "town", "wonder": "wonders", "war": "war", "conquest": "attack", "fallen": "fallen", "deed": "laurel", "era": "crown", "heroes": "expedition"}

var _lanes: Array[Dictionary] = []
var _events: Array[Dictionary] = []
var _end := 1.0
## `{rect, text}` of what was drawn.
var _spots: Array[Dictionary] = []
var _hot := -1


func _init() -> void:
	size_flags_horizontal = Control.SIZE_EXPAND_FILL
	mouse_filter = Control.MOUSE_FILTER_PASS
	Ui.tip(self, _tip)


## `civs` in the order they are to be shown.
func set_events(civs: Array[Dictionary], events: Array, end: int) -> void:
	_lanes = civs
	_end = maxf(1.0, float(end))
	_events.clear()
	for e: Dictionary in events:
		if e["civ"] != null and (ICONS.has(e["kind"]) or e["kind"] == "age"):
			_events.append(e)
	custom_minimum_size.y = civs.size() * LANE
	queue_redraw()


func _draw() -> void:
	var f := get_theme_default_font()
	_spots.clear()
	var rows: Dictionary = {}
	for i in _lanes.size():
		var c := _lanes[i]
		rows[int(c["id"])] = i
		var y := i * LANE
		if i % 2 == 0:
			draw_rect(Rect2(0, y, size.x, LANE), Color(Ui.INK_MUTED, 0.08))
		draw_string(f, Vector2(4, y + 20.0), str(c["name"]), HORIZONTAL_ALIGNMENT_LEFT, NAMES - 12.0, Ui.font_px(16), Ui.INK)
		draw_rect(Rect2(NAMES, y + LANE * 0.5 - 2.0, size.x - NAMES - 6.0, 4), Ui.banner(int(c["color"]), 1))
		draw_rect(Rect2(NAMES, y + LANE * 0.5 - 2.0, size.x - NAMES - 6.0, 2), Ui.banner(int(c["color"]), 2))
	var wide := size.x - NAMES - 26.0
	for e in _events:
		var row: Variant = rows.get(int(e["civ"]))
		if row == null:
			continue
		var x := roundf(NAMES + float(e["tick"]) / _end * wide)
		var at := Rect2(x, int(row) * LANE + 7.0, 16, 16)
		var icon := "age/" + _age_of(str(e["text"])) if e["kind"] == "age" else str(ICONS[e["kind"]])
		draw_rect(at.grow(1.0), Color(Ui.CREAM, 0.85))
		draw_texture_rect(Ui.icon(icon), at, false)
		if _spots.size() == _hot and Pad.focusing() and has_focus():
			draw_style_box(Ui.panel("focus"), at.grow(5.0))
		_spots.append({"rect": at.grow(2.0), "text": "%s\n%s" % [when(int(e["tick"])), Ui.colored(Ui.plain(str(e["text"])), Ui.CREAM)]})


static func _age_of(text: String) -> String:
	for a: Dictionary in Db.list("ages"):
		if text.contains(str(a["name"])):
			return str(a["id"])
	return "hearth"


static func when(tick: int) -> String:
	var seasons := Db.list("seasons")
	return Say.t("{season}, year {year}", {season = (seasons[tick / 2700 % 4] as Dictionary)["name"], year = str(tick / 10800 + 1)})


func _gui_input(e: InputEvent) -> void:
	if e is InputEventMouseMotion:
		var now := -1
		for i in _spots.size():
			if (_spots[i]["rect"] as Rect2).has_point((e as InputEventMouseMotion).position):
				now = i
		if now != _hot:
			_hot = now
			Ui.hide_tip()
			if now >= 0:
				mouse_entered.emit()


## The D-pad goes from one event to the next, and to the realm above or below.
func nav_step(way: Vector2) -> bool:
	if _spots.is_empty():
		return false
	var from := (_spots[_hot]["rect"] as Rect2).get_center() if _hot >= 0 and _hot < _spots.size() else Vector2(NAMES, LANE * 0.5) - way * 4.0
	var best := -1
	var least := INF
	for i in _spots.size():
		var d := (_spots[i]["rect"] as Rect2).get_center() - from
		var ahead := d.dot(way)
		var aside := absf(d.dot(Vector2(way.y, way.x)))
		if i == _hot or ahead < 4.0 or way.x != 0.0 and aside > 2.0:
			continue
		var cost := ahead * (1.0 if way.x != 0.0 else 8.0) + aside
		if cost < least:
			least = cost
			best = i
	if best < 0:
		return false
	_hot = best
	queue_redraw()
	Ui.show_tip(self)
	return true


func _tip() -> String:
	return str(_spots[_hot]["text"]) if _hot >= 0 and _hot < _spots.size() else ""
