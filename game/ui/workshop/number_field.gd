class_name NumberField
extends HBoxContainer
## A whole number that can be typed, or stepped up and down in steps that suit its size.

signal changed(n: float)

var now: float
var _low: float
var _high: float
var _line: LineEdit
var _steps: Stepper


func _init(value: float, low: float, high: float, change := Callable()) -> void:
	add_theme_constant_override("separation", 4)
	now = value
	_low = low
	_high = high
	_line = Form.line(_text(value), "", 8)
	_line.size_flags_horizontal = Control.SIZE_FILL
	_line.custom_minimum_size.x = 84
	_line.alignment = HORIZONTAL_ALIGNMENT_RIGHT
	_line.text_submitted.connect(func(_t: String) -> void: _typed())
	_line.focus_exited.connect(_typed)
	_line.text_changed.connect(func(t: String) -> void:
		# What is typed counts at once, unless it is not a number yet.
		if t.is_valid_float() and t.to_float() >= _low and t.to_float() <= _high:
			_become(t.to_float(), false))
	_steps = Stepper.new(0)
	_steps.stepped.connect(func(dir: int) -> void:
		var by := _step(now if dir > 0 else now - 1.0)
		_become((floorf(now / by) + 1.0) * by if dir > 0 else (ceilf(now / by) - 1.0) * by, true))
	add_child(_line)
	add_child(_steps)
	_mark()
	if change.is_valid():
		changed.connect(change)


func _ready() -> void:
	_line.accessibility_name = accessibility_name


static func _text(n: float) -> String:
	return Ui.trim(n)


static func _step(n: float) -> float:
	var a := absf(n)
	for s: Array in [[20, 1], [100, 5], [200, 10], [1000, 50], [5000, 100], [50000, 1000]]:
		if a < s[0]:
			return s[1]
	return 10000.0


func _typed() -> void:
	_become(_line.text.to_float() if _line.text.is_valid_float() else now, true)


func _become(n: float, write: bool) -> void:
	n = clampf(n, _low, _high)
	var other := n != now
	now = n
	if write:
		_line.text = _text(n)
	_mark()
	if other:
		changed.emit(n)


func _mark() -> void:
	_steps.minus.disabled = now <= _low
	_steps.plus.disabled = now >= _high
