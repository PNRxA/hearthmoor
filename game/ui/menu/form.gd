class_name Form
## Small builders for labelled form fields.


static func line(value: String, hint: String, limit := 0) -> LineEdit:
	var e := LineEdit.new()
	e.text = value
	e.placeholder_text = hint
	e.max_length = limit
	e.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	e.context_menu_enabled = false
	return e


static func row(name: String, field: Control, width := 70.0) -> HBoxContainer:
	var l := Ui.label(name, "Muted")
	l.custom_minimum_size.x = width
	field.accessibility_name = name
	field.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	return Ui.hbox(8, [l, field])


static func check(text: String, on: bool) -> CheckBox:
	var c := CheckBox.new()
	c.text = text
	c.button_pressed = on
	c.focus_mode = Control.FOCUS_ACCESSIBILITY
	c.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	Ui.sounds(c)
	return c


static func slider(value: float, low: float, high: float, step: float, change: Callable) -> HSlider:
	var s := HSlider.new()
	s.min_value = low
	s.max_value = high
	s.step = step
	s.value = value
	s.focus_mode = Control.FOCUS_ACCESSIBILITY
	s.custom_minimum_size = Vector2(140, 24)
	s.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	s.value_changed.connect(change)
	return s
