class_name AskWin
extends Win
## Asks for a line of text. `done` gets it and returns what is wrong with it, or "". With `lines` it may be several lines, which are
## shown as one with a sign where a new one begins.

const BREAK := "¶"

var _field: LineEdit
var _done: Callable
var _trouble: Label


func _init(window_title: String, name: String, value: String, limit: int, done: Callable, lines := false) -> void:
	super(window_title, Vector2(480, 210))
	_done = done
	_field = Form.line(value.replace("\n", BREAK) if lines else value, name, limit)
	if lines:
		_field.set_meta("lines", BREAK)


func build() -> void:
	body.add_child(Form.row(_field.placeholder_text, _field))
	if _field.has_meta("lines"):
		body.add_child(Ui.para(Say.t("{sign} begins a new line.", {sign = BREAK})))
	_trouble = Ui.para("", "Bad")
	_trouble.size_flags_vertical = Control.SIZE_EXPAND_FILL
	body.add_child(_trouble)
	var ok := Ui.button(Say.t("Save"), "", _send, "PrimaryButton")
	ok.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	body.add_child(ok)
	_field.text_submitted.connect(func(_text: String) -> void: _send())
	if not Pad.on:
		_field.grab_focus.call_deferred()
		_field.select_all.call_deferred()


func first_focus() -> Control:
	return _field


func _send() -> void:
	var text := _field.text.replace(BREAK, "\n") if _field.has_meta("lines") else _field.text
	var trouble: String = _done.call(text.strip_edges())
	if trouble.is_empty():
		close()
	else:
		Sound.play("ui_error")
		_trouble.text = trouble
