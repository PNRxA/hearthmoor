class_name LongText
extends PanelContainer
## A text of several lines. With a gamepad it opens the letters on screen in a window of its own.

signal edited(text: String)

var _edit := TextEdit.new()
var _name: String
var _limit: int
var _was := ""


func _init(name: String, text: String, limit: int) -> void:
	theme_type_variation = "BarePanel"
	size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_name = name
	_limit = limit
	_was = text
	_edit.text = text
	_edit.placeholder_text = name
	_edit.accessibility_name = name
	_edit.wrap_mode = TextEdit.LINE_WRAPPING_BOUNDARY
	_edit.context_menu_enabled = false
	_edit.scroll_fit_content_height = true
	_edit.custom_minimum_size.y = Ui.em(56.0)
	_edit.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_edit.text_changed.connect(_on_changed)
	# Tab goes on to the next field, as it does everywhere else.
	_edit.gui_input.connect(func(event: InputEvent) -> void:
		var k := event as InputEventKey
		if k != null and k.pressed and k.keycode == KEY_TAB:
			_edit.release_focus()
			accept_event())
	add_child(_edit)
	Pad.clickable(self, _write)
	accessibility_name = name


func value() -> String:
	return _edit.text.strip_edges()


func put(text: String) -> void:
	_edit.text = text
	_was = text


func _on_changed() -> void:
	if _edit.text.length() > _limit:
		var line := _edit.get_caret_line()
		var column := _edit.get_caret_column()
		_edit.text = _was
		_edit.set_caret_line(mini(line, _edit.get_line_count() - 1))
		_edit.set_caret_column(maxi(0, column - 1))
		Sound.play("ui_error")
		return
	_was = _edit.text
	edited.emit(value())


func _write() -> void:
	if not Pad.on:
		_edit.grab_focus()
		return
	SubWin.put_over(self, AskWin.new(_name, Say.t("Text"), value(), _limit, func(text: String) -> String:
		if text != value():
			put(text)
			edited.emit(text)
		return "", true))
