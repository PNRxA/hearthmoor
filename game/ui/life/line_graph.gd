class_name LineGraph
extends Control
## How the realms fared over time, one line each in their banner colours, with the world's ages of time below.

const LEFT := 44.0
const BOTTOM := 20.0

var _lines: Array[Dictionary] = []
var _count := 2
var _every := 1200
var _marks: Array[int] = []
var _mine := -1


func _init() -> void:
	custom_minimum_size = Vector2(200, 120)
	size_flags_horizontal = Control.SIZE_EXPAND_FILL
	size_flags_vertical = Control.SIZE_EXPAND_FILL
	mouse_filter = Control.MOUSE_FILTER_IGNORE


## `lines` are `{color:int, points:PackedFloat32Array, skip:int, civ:int}`; `marks` are ticks to draw a line at.
func set_lines(lines: Array[Dictionary], every: int, marks: Array[int], mine: int) -> void:
	_lines = lines
	_every = maxi(1, every)
	_marks = marks
	_mine = mine
	_count = 2
	for l in lines:
		_count = maxi(_count, int(l["skip"]) + (l["points"] as PackedFloat32Array).size())
	queue_redraw()


func _draw() -> void:
	var f := get_theme_default_font()
	var area := Rect2(LEFT, 6, size.x - LEFT - 8.0, size.y - BOTTOM - 8.0)
	var top := 1.0
	for l in _lines:
		for v in l["points"] as PackedFloat32Array:
			top = maxf(top, v)
	var step := _nice(top / 3.5)
	var v := 0.0
	while v <= top:
		var y := roundf(area.end.y - v / top * area.size.y)
		for x in range(int(area.position.x), int(area.end.x), 8):
			draw_rect(Rect2(x, y, 4, 2), Color(Ui.INK_MUTED, 0.3 if v > 0.0 else 0.9))
		draw_string(f, Vector2(0, y + 5.0), Ui.num(v), HORIZONTAL_ALIGNMENT_RIGHT, LEFT - 8.0, Ui.font_px(16), Ui.INK_MUTED)
		v += step
	# Years along the bottom, no more than fit.
	var year := 10800.0 / _every
	var across := area.size.x / (_count - 1)
	var skip := maxi(1, ceili(64.0 / maxf(1.0, year * across)))
	var n := skip
	while n * year - 1.0 <= _count - 1:
		var x := roundf(area.position.x + (n * year - 1.0) * across)
		draw_rect(Rect2(x, area.end.y, 2, 5), Ui.INK_MUTED)
		draw_string(f, Vector2(x - 40.0, size.y - 3.0), Say.t("Year {year}", {year = str(n + 1)}), HORIZONTAL_ALIGNMENT_CENTER, 80, Ui.font_px(16), Ui.INK_MUTED)
		n += skip
	for m in _marks:
		var x := roundf(area.position.x + (float(m) / _every - 1.0) * across)
		draw_rect(Rect2(x - 1.0, area.position.y, 2, area.size.y), Ui.AMBER)
		draw_texture_rect(Ui.icon("laurel"), Rect2(x - 16.0, area.position.y - 2.0, 32, 32), false)
	# Ours last, on top and thicker.
	var order := _lines.duplicate()
	order.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return int(a["civ"]) != _mine and int(b["civ"]) == _mine)
	for l: Dictionary in order:
		var pts := PackedVector2Array()
		var i := int(l["skip"])
		for p in l["points"] as PackedFloat32Array:
			pts.append(Vector2(area.position.x + i * across, area.end.y - p / top * area.size.y).round())
			i += 1
		if pts.size() < 2:
			continue
		var ours: bool = int(l["civ"]) == _mine
		draw_polyline(pts, Color(Ui.INK, 0.85), 6.0 if ours else 4.0)
		draw_polyline(pts, Ui.banner(int(l["color"]), 2), 4.0 if ours else 2.0)
		if Settings.on("markers") and not ours:
			# Beads, spaced and shaped by banner, so that lines can be followed without their colours.
			var kind := int(l["color"])
			for bead in range(kind % 3, pts.size(), 3 + kind % 4):
				var b := Rect2(pts[bead] - Vector2(4, 4), Vector2(8, 8))
				draw_rect(b, Ui.INK)
				if kind % 2 == 0:
					draw_rect(b.grow(-2), Ui.CREAM)
		draw_rect(Rect2(pts[pts.size() - 1] - Vector2(4, 4), Vector2(8, 8)), Ui.INK)
		draw_rect(Rect2(pts[pts.size() - 1] - Vector2(2, 2), Vector2(4, 4)), Ui.banner(int(l["color"]), 3))


static func _nice(v: float) -> float:
	var p := pow(10.0, floorf(log(maxf(v, 1.0)) / log(10.0)))
	for k: float in [1.0, 2.0, 5.0, 10.0]:
		if p * k >= v:
			return p * k
	return p * 10.0
