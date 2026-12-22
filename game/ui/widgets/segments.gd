class_name Segments
extends HBoxContainer
## A row of buttons of which one is chosen.

signal picked(id: String)

var _buttons: Dictionary = {}
var selected := ""


func _init(gap := 2) -> void:
	add_theme_constant_override("separation", gap)


## `variation` sets the look, e.g. "TabButton" or "ToggleButton".
func add(id: String, text: String, icon_id := "", tip: Variant = "", variation := "ToggleButton") -> Button:
	var b := Ui.button(text, icon_id, Callable(), variation)
	b.toggle_mode = true
	b.pressed.connect(func() -> void: _pick(id))
	if tip is Callable or not str(tip).is_empty():
		Ui.tip(b, tip)
	add_child(b)
	_buttons[id] = b
	return b


func _pick(id: String) -> void:
	Sound.play("ui_tab")
	select(id)
	picked.emit(id)


func select(id: String) -> void:
	selected = id
	for k: String in _buttons:
		(_buttons[k] as Button).set_pressed_no_signal(k == id)


func button(id: String) -> Button:
	return _buttons.get(id)
