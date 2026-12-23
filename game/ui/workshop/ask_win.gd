class_name AskWin
extends Win
## Asks for a line of text. `done` gets it and returns what is wrong with it, or "".

var _field: LineEdit
var _done: Callable
var _trouble: Label


func _init(window_title: String, name: String, value: String, limit: int, done: Callable) -> void:
	super(window_title, Vector2(480, 210))
	_done = done
	_field = Form.line(value, name, limit)


func build() -> void:
	body.add_child(Form.row(_field.placeholder_text, _field))
	_trouble = Ui.para("", "Bad")
	_trouble.size_flags_vertical = Control.SIZE_EXPAND_FILL
	body.add_child(_trouble)
	var ok := Ui.button("Save", "", _send, "PrimaryButton")
	ok.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	body.add_child(ok)
	_field.text_submitted.connect(func(_text: String) -> void: _send())
	if not Pad.on:
		_field.grab_focus.call_deferred()
		_field.select_all.call_deferred()


func first_focus() -> Control:
	return _field


func _send() -> void:
	var trouble: String = _done.call(_field.text.strip_edges())
	if trouble.is_empty():
		close()
	else:
		Sound.play("ui_error")
		_trouble.text = trouble
