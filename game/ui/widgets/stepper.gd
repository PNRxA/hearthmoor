class_name Stepper
extends HBoxContainer
## `- value +` with hold to repeat.

signal stepped(dir: int)

var minus: Button
var plus: Button
var _label: Label
var _hold := 0
var _timer: Timer


func _init(width := 44.0) -> void:
	add_theme_constant_override("separation", 2)
	size_flags_vertical = Control.SIZE_SHRINK_CENTER
	minus = _button("-", -1)
	_label = Label.new()
	_label.custom_minimum_size.x = width
	_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_label.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	add_child(minus)
	add_child(_label)
	plus = _button("+", 1)
	add_child(plus)
	_timer = Timer.new()
	_timer.timeout.connect(_repeat)
	add_child(_timer)


func _button(text: String, dir: int) -> Button:
	var b := Ui.button(text, "", Callable(), "SmallButton")
	b.custom_minimum_size = Vector2(28, 28)
	b.button_down.connect(func() -> void:
		_hold = dir
		stepped.emit(dir)
		_timer.start(0.35))
	b.button_up.connect(func() -> void: _timer.stop())
	return b


func _repeat() -> void:
	_timer.wait_time = 0.08
	var b := plus if _hold > 0 else minus
	if b.disabled or not b.is_visible_in_tree():
		_timer.stop()
		return
	stepped.emit(_hold)


func set_text(text: String, variation := "") -> void:
	_label.text = text
	_label.theme_type_variation = variation
