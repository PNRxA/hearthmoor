class_name DescribeWin
extends Win
## What the map is called, who made it and what others should know about it.

var _state: Dictionary
var _name: LineEdit
var _author: LineEdit
var _about: LongText


func _init(state: Dictionary) -> void:
	super(Say.t("About this map"), Vector2(600, 380))
	_state = state


func build() -> void:
	_name = Form.line(str(_state["name"]), Say.t("Name of the map"), 40)
	_author = Form.line(str(_state["author"]), Say.t("Your name"), 40)
	_about = LongText.new(Say.t("Description"), str(_state["about"]), 700)
	_about.size_flags_vertical = Control.SIZE_EXPAND_FILL
	body.add_child(Form.row(Say.t("Name"), _name))
	body.add_child(Form.row(Say.t("Made by"), _author))
	body.add_child(Ui.label(Say.t("Description"), "Muted"))
	body.add_child(_about)
	var ok := Ui.button(Say.t("Done"), "", close, "PrimaryButton")
	ok.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	body.add_child(ok)


## What was written counts, however the window is left.
func apply() -> void:
	var now: Array[String] = [_name.text.strip_edges(), _author.text.strip_edges(), _about.value()]
	if now != [str(_state["name"]), str(_state["author"]), str(_state["about"])]:
		Workshop.describe_map(now[0], now[1], now[2])
		_state = Workshop.map_state()


func close() -> void:
	apply()
	super()


func first_focus() -> Control:
	return _name
