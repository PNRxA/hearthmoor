class_name Chip
extends Control
## One figure in the top bar: icon, value, and either a second line or nothing. Drawn in one go.

signal clicked

var small := false
var _icon := ""
var _text := ""
var _sub := ""
var _color := Ui.CREAM
var _sub_color := Ui.MUTED
var _fill := -1.0
var _hover := false


func _init(icon_id: String, is_small := false) -> void:
	_icon = icon_id
	small = is_small
	custom_minimum_size = Vector2(56, 20) if small else Vector2(74, 40)
	size_flags_vertical = Control.SIZE_SHRINK_CENTER
	mouse_filter = Control.MOUSE_FILTER_PASS
	Pad.clickable(self, func() -> void: clicked.emit())
	mouse_entered.connect(_set_hover.bind(true))
	mouse_exited.connect(_set_hover.bind(false))


func _set_hover(on: bool) -> void:
	_hover = on
	queue_redraw()


func _gui_input(event: InputEvent) -> void:
	var b := event as InputEventMouseButton
	if b != null and b.pressed and b.button_index == MOUSE_BUTTON_LEFT:
		clicked.emit()


## `fill` 0..1 draws a store gauge under the numbers; negative hides it.
func set_data(icon_id: String, text: String, sub := "", color := Ui.CREAM, sub_color := Ui.MUTED, fill := -1.0) -> void:
	fill = snappedf(fill, 0.02)
	if icon_id == _icon and text == _text and sub == _sub and color == _color and sub_color == _sub_color and fill == _fill:
		return
	_icon = icon_id
	_text = text
	_sub = sub
	_color = color
	_sub_color = sub_color
	_fill = fill
	var f := get_theme_default_font()
	var px := _px()
	var w := f.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, px).x
	if not small:
		w = maxf(w, f.get_string_size(sub, HORIZONTAL_ALIGNMENT_LEFT, -1, px).x)
	custom_minimum_size.y = 20.0 if small else maxf(40.0, px * 2.0 + 8.0)
	# Only ever grows, so that neighbours do not jitter.
	custom_minimum_size.x = maxf(custom_minimum_size.x, w + (22.0 if small else 42.0))
	queue_redraw()


## Text here grows no more than the bar has room for.
static func _px() -> int:
	return mini(Ui.font_px(16), 20)


func _draw() -> void:
	var f := get_theme_default_font()
	var px := _px()
	if _hover:
		draw_rect(Rect2(Vector2.ZERO, size), Color(Ui.CREAM, 0.09))
	if small:
		draw_texture_rect(Ui.icon(_icon), Rect2(1, 2, 16, 16), false)
		draw_string(f, Vector2(20, 9.0 + roundf(px * 0.36)), _text, HORIZONTAL_ALIGNMENT_LEFT, -1, px, _color)
		return
	draw_texture_rect(Ui.icon(_icon), Rect2(2, 4, 32, 32), false)
	draw_string(f, Vector2(38, px - 1), _text, HORIZONTAL_ALIGNMENT_LEFT, -1, px, _color)
	draw_string(f, Vector2(38, px * 2 - 2), _sub, HORIZONTAL_ALIGNMENT_LEFT, -1, px, _sub_color)
	if _fill >= 0.0:
		var w := size.x - 44.0
		var y := size.y - 6.0
		draw_rect(Rect2(38, y, w, 4), Ui.INK)
		var c := Ui.RED if _fill >= 0.995 else (Ui.AMBER if _fill > 0.85 else Color("86b34f"))
		draw_rect(Rect2(38, y, roundf(w * clampf(_fill, 0.0, 1.0)), 4), c)
