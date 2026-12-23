class_name FpsMeter
extends Label
## Frames per second, and how long the slowest frame of the last moment took.

const EVERY := 0.5

var _left := 0.0
var _slowest := 0.0


func _init() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_theme_color_override("font_color", Ui.CREAM)
	add_theme_color_override("font_outline_color", Ui.INK)
	add_theme_constant_override("outline_size", 4)
	set_anchors_and_offsets_preset(Control.PRESET_BOTTOM_LEFT)
	grow_vertical = Control.GROW_DIRECTION_BEGIN
	offset_left = 6.0


func _process(delta: float) -> void:
	_slowest = maxf(_slowest, delta)
	_left -= delta
	if _left > 0.0:
		return
	text = Say.t("{fps} fps, slowest frame {slowest} ms", {fps = int(Engine.get_frames_per_second()), slowest = ceili(_slowest * 1000.0)})
	_left = EVERY
	_slowest = 0.0
