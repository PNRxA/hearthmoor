class_name DescribeWin
extends Win
## What the map is called, who made it and what others should know about it.

var _state: Dictionary
var _name: LineEdit
var _author: LineEdit
var _about: LongText


func _init(state: Dictionary) -> void:
	super("About this map", Vector2(600, 380))
	_state = state


func build() -> void:
	_name = Form.line(str(_state["name"]), "Name of the map", 40)
	_author = Form.line(str(_state["author"]), "Your name", 40)
	_about = LongText.new("Description", str(_state["about"]), 700)
	_about.size_flags_vertical = Control.SIZE_EXPAND_FILL
	body.add_child(Form.row("Name", _name))
	body.add_child(Form.row("Made by", _author))
	body.add_child(Ui.label("Description", "Muted"))
	body.add_child(_about)
	var ok := Ui.button("Done", "", func() -> void:
		Workshop.describe_map(_name.text, _author.text, _about.value())
		close(), "PrimaryButton")
	ok.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	body.add_child(ok)


func first_focus() -> Control:
	return _name
