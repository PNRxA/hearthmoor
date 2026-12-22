class_name Meter
extends Control
## A small progress bar with an optional caption, drawn from the `bar_*` nine-patches.

const COLORS := {"gold": Ui.AMBER, "green": Color("86b34f"), "red": Ui.RED, "blue": Color("5a88bd"), "violet": Color("8b66c8")}

var fill := "gold":
	set(v):
		if v != fill:
			fill = v
			queue_redraw()
var caption := "":
	set(v):
		if v != caption:
			caption = v
			queue_redraw()
## Fills from the middle: 0.5 is empty, below it grows to the left and above it to the right.
var centered := false
var _value := 0.0


func _init(height := 16.0, fill_name := "gold") -> void:
	custom_minimum_size = Vector2(40, height)
	size_flags_horizontal = Control.SIZE_EXPAND_FILL
	size_flags_vertical = Control.SIZE_SHRINK_CENTER
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	fill = fill_name


func set_value(v: float) -> void:
	v = clampf(v, 0.0, 1.0)
	if absf(v - _value) > 0.002:
		_value = v
		queue_redraw()


func _draw() -> void:
	draw_style_box(Ui.panel("bar_bg"), Rect2(Vector2.ZERO, size))
	if centered:
		_draw_centered()
		return
	var w := roundf(size.x * _value)
	if w >= 1.0:
		if size.y >= 14.0 and w >= 12.0:
			draw_style_box(Ui.panel("bar_fill_" + fill), Rect2(0, 0, w, size.y))
		else:
			draw_rect(Rect2(2, 2, maxf(1.0, w - 4.0), size.y - 4.0), COLORS[fill] as Color)
	if not caption.is_empty():
		var f := get_theme_default_font()
		var pos := Vector2(0, size.y * 0.5 + 5.0)
		draw_string_outline(f, pos, caption, HORIZONTAL_ALIGNMENT_CENTER, size.x, 16, 4, Ui.INK)
		draw_string(f, pos, caption, HORIZONTAL_ALIGNMENT_CENTER, size.x, 16, Ui.CREAM)


func _draw_centered() -> void:
	var mid := roundf(size.x * 0.5)
	var w := roundf((size.x * 0.5 - 2.0) * absf(_value - 0.5) * 2.0)
	if w >= 1.0:
		draw_rect(Rect2(mid if _value > 0.5 else mid - w, 2, w, size.y - 4.0), COLORS[fill] as Color)
	draw_rect(Rect2(mid - 1.0, 0, 2, size.y), Ui.CREAM)
