class_name PickList
extends Win
## The entries of a drop-down list as a window of its own, because pop-ups do not listen to gamepads.

var _from: OptionButton
var _root: Control
var _rows: Array[Button] = []


static func open(from: OptionButton) -> void:
	var w := PickList.new(from)
	w._root = Ui.layer_root(105, Pad)
	w._root.add_child(w)


func _init(from: OptionButton) -> void:
	super(Say.t("Choose"), Vector2(360, clampf(76.0 + from.item_count * 44.0, 140.0, 460.0)))
	_from = from


func build() -> void:
	var v := Ui.vbox(4)
	for i in _from.item_count:
		var b := Ui.button(_from.get_item_text(i), "", _pick.bind(i), "CardButton")
		b.alignment = HORIZONTAL_ALIGNMENT_LEFT
		b.toggle_mode = true
		b.button_pressed = i == _from.selected
		b.disabled = _from.is_item_disabled(i)
		v.add_child(b)
		_rows.append(b)
	body.add_child(Ui.scroll(v))
	_from.tree_exiting.connect(_gone)
	closed.connect(_gone)


func first_focus() -> Control:
	return _rows[_from.selected] if is_instance_valid(_from) and _from.selected >= 0 else null


func pad_action(action: String, pressed: bool) -> bool:
	if action == "back" and pressed:
		close()
		return true
	return false


## The back key too, before whatever is open behind the list hears of it.
func _input(event: InputEvent) -> void:
	if event is InputEventKey and event.is_action_pressed("back") and Pad.nav.scope() == self:
		close()
		Pad.nav.look_again()
		get_viewport().set_input_as_handled()


func _pick(i: int) -> void:
	if is_instance_valid(_from):
		_from.select(i)
		_from.item_selected.emit(i)
	close()


func _gone() -> void:
	if is_instance_valid(_root):
		_root.get_parent().queue_free()
		_root = null
