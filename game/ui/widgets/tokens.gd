class_name Tokens
extends Control
## A compact run of small icons with numbers, such as a cost or a list of flows. One draw item, no child nodes.

const ICON := 16.0

var _items: Array[Array] = []
## Light cards need dark text.
var on_light := false
var _gap := 3.0
var _spacing := 9.0


func _init(light := false) -> void:
	on_light = light
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	size_flags_vertical = Control.SIZE_SHRINK_CENTER
	custom_minimum_size.y = Ui.em(18.0)


## Squeezes things together for small cards.
func compact() -> Tokens:
	_gap = 1.0
	_spacing = 5.0
	return self


## `items` are `[icon id, text, Color]`.
func set_items(items: Array[Array]) -> void:
	if items == _items:
		return
	_items = items
	var w := 0.0
	for it in _items:
		w += _width(it) + _spacing
	custom_minimum_size.x = maxf(0.0, w - _spacing)
	queue_redraw()


## Shows a cost, with what the realm lacks in red. `times` multiplies it.
func set_cost(cost: Dictionary, check := true, times := 1.0) -> void:
	var ok := Ui.INK if on_light else Ui.CREAM
	var bad := Ui.INK_BAD if on_light else Ui.BAD
	var items: Array[Array] = []
	for r: String in cost:
		var need := float(cost[r]) * times
		var fine: bool = not check or Game.can_afford({r: need})
		items.append(["resource/" + r, Ui.num(need), ok if fine else bad])
	set_items(items)


func set_flows(flows: Dictionary) -> void:
	var items: Array[Array] = []
	for r: String in flows:
		var v := float(flows[r])
		var c := (Ui.INK_GOOD if on_light else Ui.GOOD) if v >= 0.0 else (Ui.INK_BAD if on_light else Ui.BAD)
		items.append(["resource/" + r, Ui.signed(v), c])
	set_items(items)


func _width(it: Array) -> float:
	var text := str(it[1])
	var w := 0.0 if str(it[0]).is_empty() else Ui.em(ICON)
	if not text.is_empty():
		w += _gap + get_theme_default_font().get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, Ui.font_px(16)).x
	return w


func _draw() -> void:
	var f := get_theme_default_font()
	var px := Ui.font_px(16)
	var icon := Ui.em(ICON)
	var x := 0.0
	var y := roundf((size.y - icon) * 0.5)
	var base := roundf(y + icon * 0.5 + px * 0.32)
	for it in _items:
		var w := _width(it)
		if x + w > size.x + 1.0 and x > 0.0:
			draw_string(f, Vector2(x, base), "..", HORIZONTAL_ALIGNMENT_LEFT, -1, px, Ui.INK if on_light else Ui.CREAM)
			return
		var tx := x
		if not str(it[0]).is_empty():
			draw_texture_rect(Ui.icon(str(it[0])), Rect2(x, y, icon, icon), false)
			tx += icon + _gap
		draw_string(f, Vector2(tx, base), str(it[1]), HORIZONTAL_ALIGNMENT_LEFT, -1, px, it[2] as Color)
		x += w + _spacing
