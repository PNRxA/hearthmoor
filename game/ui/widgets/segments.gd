class_name Segments
extends BoxContainer
## A row of buttons of which one is chosen, or a column where `vertical` is set because a row would not fit.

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


## Whether these turn the pages of a window, and so listen to the shoulder buttons.
func is_tabs() -> bool:
	return get_child_count() > 0 and (get_child(0) as Control).theme_type_variation == "TabButton"


## To the neighbour of what is chosen, as if it had been pressed.
func step(by: int) -> void:
	var ids := _buttons.keys()
	for i in ids.size():
		var id := str(ids[posmod(ids.find(selected) + by * (i + 1), ids.size())])
		var b: Button = _buttons[id]
		if b.visible and not b.disabled:
			_pick(id)
			return


func button(id: String) -> Button:
	return _buttons.get(id)
