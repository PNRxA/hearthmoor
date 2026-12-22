class_name Crest
extends Control
## A culture's emblem on the civ's banner colour.

var _culture := ""
var _color := 0
var _faded := false


func _init(px := 32.0) -> void:
	custom_minimum_size = Vector2(px, px)
	size_flags_vertical = Control.SIZE_SHRINK_CENTER
	mouse_filter = Control.MOUSE_FILTER_IGNORE


func set_civ(culture: String, color: int, faded := false) -> void:
	if culture == _culture and color == _color and faded == _faded:
		return
	_culture = culture
	_color = color
	_faded = faded
	queue_redraw()


func _draw() -> void:
	if _culture.is_empty() and size.x >= 32.0:
		draw_texture_rect(Ui.icon("unknown"), Rect2(((size - Vector2(32, 32)) * 0.5).round(), Vector2(32, 32)), false)
		return
	var shield := Ui.crest(_culture, _color) if size.x >= 32.0 and not _culture.is_empty() else null
	if shield != null:
		draw_texture_rect(shield, Rect2(((size - Vector2(size.x, size.x)) * 0.5).round(), Vector2(size.x, size.x)), false,
			Color(0.6, 0.57, 0.66) if _faded else Color.WHITE)
		return
	var r := Rect2(Vector2.ZERO, size)
	draw_rect(r.grow_individual(-2, 0, -2, 0), Ui.INK)
	draw_rect(r.grow_individual(0, -2, 0, -2), Ui.INK)
	draw_rect(r.grow(-2), Ui.banner(_color, 1))
	draw_rect(Rect2(2, 2, size.x - 4, 2), Ui.banner(_color, 3))
	draw_rect(Rect2(2, size.y - 4, size.x - 4, 2), Ui.banner(_color, 0))
	if not _culture.is_empty():
		var s := 32.0 if size.x >= 40.0 else 16.0
		draw_texture_rect(Ui.icon("culture/" + _culture), Rect2(((size - Vector2(s, s)) * 0.5).round(), Vector2(s, s)), false)
	if _faded:
		draw_rect(r.grow(-2), Color(Ui.INK, 0.5))
