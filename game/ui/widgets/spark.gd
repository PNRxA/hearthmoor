class_name Spark
extends Control
## A price history line with a baseline at the reference value.

var _points := PackedFloat32Array()
var _base := 0.0


func _init() -> void:
	custom_minimum_size = Vector2(110, 26)
	size_flags_vertical = Control.SIZE_SHRINK_CENTER


func set_points(points: PackedFloat32Array, base: float) -> void:
	_points = points
	_base = base
	queue_redraw()


func _draw() -> void:
	if _points.size() < 2:
		return
	var lo := _base
	var hi := _base
	for p in _points:
		lo = minf(lo, p)
		hi = maxf(hi, p)
	var span := maxf(hi - lo, maxf(_base * 0.1, 0.01))
	var mid := (hi + lo) * 0.5
	lo = mid - span * 0.5
	var h := size.y - 6.0
	var at := func(i: int) -> Vector2:
		return Vector2(size.x * i / (_points.size() - 1), 3.0 + h - (_points[i] - lo) / span * h).round()
	var by := roundf(3.0 + h - (_base - lo) / span * h)
	for x in range(0, int(size.x), 8):
		draw_rect(Rect2(x, by, 4, 1), Color(Ui.INK_MUTED, 0.5))
	var line := PackedVector2Array()
	for i in _points.size():
		line.append(at.call(i) as Vector2)
	var last := _points[_points.size() - 1]
	var c := Ui.INK_MUTED
	if absf(last - _base) > _base * 0.1:
		c = Color("3f7443") if last < _base else Color("b8414a")
	draw_polyline(line, c, 2.0)
	draw_rect(Rect2(line[line.size() - 1] - Vector2(3, 2), Vector2(4, 4)), Ui.INK)
