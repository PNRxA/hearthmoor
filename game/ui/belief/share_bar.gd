class_name ShareBar
extends Control
## What the people of a town believe, as one bar in the colours of the faiths. What is left has not decided.

var _shares: Array = []


func _init(height := 14.0) -> void:
	custom_minimum_size = Vector2(60, height)
	size_flags_horizontal = Control.SIZE_EXPAND_FILL
	size_flags_vertical = Control.SIZE_SHRINK_CENTER
	mouse_filter = Control.MOUSE_FILTER_IGNORE


## `shares` are `{faith, share}` in percent, largest first.
func set_shares(shares: Array) -> void:
	if shares != _shares:
		_shares = shares
		queue_redraw()


func _draw() -> void:
	draw_style_box(Ui.panel("bar_bg"), Rect2(Vector2.ZERO, size))
	var room := size - Vector2(4, 4)
	var x := 2.0
	for s: Dictionary in _shares:
		var w := roundf(room.x * float(s["share"]) / 100.0)
		if w < 1.0 or x >= 2.0 + room.x:
			continue
		w = minf(w, 2.0 + room.x - x)
		var c := Creed.color(str(s["faith"]))
		draw_rect(Rect2(x, 2, w, room.y), c)
		draw_rect(Rect2(x, 2, w, 2), c.lightened(0.3))
		draw_rect(Rect2(x + w - 2.0, 2, 2, room.y), c.darkened(0.35))
		if Settings.on("markers"):
			_weave(Rect2(x, 2, w, room.y), str(s["faith"]), c)
		x += w


## Each faith in a pattern of its own, for players who ask for more than colour.
func _weave(box: Rect2, faith: String, c: Color) -> void:
	var kind := Db.list("faiths").find_custom(func(f: Dictionary) -> bool: return str(f["id"]) == faith)
	var ink := Color(Ui.INK, 0.65) if c.get_luminance() > 0.2 else Color(Ui.CREAM, 0.65)
	var at := 4.0
	while kind > 0 and at < box.size.x - 3.0:
		match kind:
			1:
				draw_rect(Rect2(box.position.x + at, box.position.y + 4.0, 4, 2), ink)
			2:
				draw_rect(Rect2(box.position.x + at, box.position.y + 3.0, 2, 2), ink)
			3:
				draw_rect(Rect2(box.position.x + at, box.position.y, 2, box.size.y), ink)
			4:
				draw_rect(Rect2(box.position.x + at, box.position.y + (2.0 if int(at) % 16 < 8 else 6.0), 3, 2), ink)
			_:
				draw_rect(Rect2(box.position.x + at, box.position.y + 5.0, 2, box.size.y - 5.0), ink)
		at += 8.0
