class_name Meter
extends Control
## A small progress bar with an optional caption, drawn from the `bar_*` nine-patches.

const COLORS := {"gold": Color("f0b93f"), "green": Color("86b34f"), "red": Color("dd6a5c"), "blue": Color("5a88bd"), "violet": Color("8b66c8")}

var fill := "gold":
	set(v):
		if v != fill:
			_judges = _judges or v in ["green", "red"] or fill in ["green", "red"]
			fill = v
			queue_redraw()
var caption := "":
	set(v):
		if v != caption:
			caption = v
			queue_redraw()
## Fills from the middle: 0.5 is empty, below it grows to the left and above it to the right.
var centered := false
## The colour says how well things are, rather than what kind of bar this is.
var _judges := false
var _value := 0.0
## The caption, with an ellipsis where it is too long.
var _line := TextLine.new()


func _init(height := 16.0, fill_name := "gold") -> void:
	custom_minimum_size = Vector2(40, Ui.em(height) if height >= 14.0 else height)
	size_flags_horizontal = Control.SIZE_EXPAND_FILL
	size_flags_vertical = Control.SIZE_SHRINK_CENTER
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	fill = fill_name
	_line.alignment = HORIZONTAL_ALIGNMENT_CENTER
	_line.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS


func set_value(v: float) -> void:
	v = clampf(v, 0.0, 1.0)
	if absf(v - _value) > 0.002:
		_value = v
		queue_redraw()


## Good and bad in colours that the player can tell apart.
func _look() -> String:
	return "blue" if fill == "green" and Settings.text("palette") == "red_green" else fill


## Without relying on colour: what is getting low has notches, what is nearly gone has more of them.
func _draw_marks(w: float) -> void:
	if not Settings.on("markers") or not fill in ["gold", "red"] or not _judges:
		return
	var x := 6.0
	while x < w - 3.0:
		draw_rect(Rect2(x, 2, 2, size.y - 4.0), Color(Ui.INK, 0.7))
		x += 6.0 if fill == "red" else 14.0


func _draw() -> void:
	draw_style_box(Ui.panel("bar_bg"), Rect2(Vector2.ZERO, size))
	if centered:
		_draw_centered()
		return
	var look := _look()
	var w := roundf(size.x * _value)
	if w >= 1.0:
		if size.y >= 14.0 and w >= 12.0:
			draw_style_box(Ui.panel("bar_fill_" + look), Rect2(0, 0, w, size.y))
		else:
			draw_rect(Rect2(2, 2, maxf(1.0, w - 4.0), size.y - 4.0), COLORS[look] as Color)
		_draw_marks(w)
	if not caption.is_empty():
		var f := get_theme_default_font()
		var px := Ui.font_px(16)
		_line.clear()
		_line.add_string(caption, f, px)
		_line.width = size.x
		var pos := Vector2(0, roundf(size.y * 0.5 + px * 0.32) - _line.get_line_ascent())
		_line.draw_outline(get_canvas_item(), pos, 4, Ui.INK)
		_line.draw(get_canvas_item(), pos, Ui.CREAM)


func _draw_centered() -> void:
	var mid := roundf(size.x * 0.5)
	var w := roundf((size.x * 0.5 - 2.0) * absf(_value - 0.5) * 2.0)
	if w >= 1.0:
		draw_rect(Rect2(mid if _value > 0.5 else mid - w, 2, w, size.y - 4.0), COLORS[_look()] as Color)
	draw_rect(Rect2(mid - 1.0, 0, 2, size.y), Ui.CREAM)
