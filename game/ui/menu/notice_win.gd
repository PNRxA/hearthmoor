class_name NoticeWin
extends Win
## A short message with one or two buttons.

var _text: String
var _actions: Array[Array]


## `actions` are `[label, Callable, is_primary]`. Every button also closes the window.
func _init(window_title: String, text: String, actions: Array[Array]) -> void:
	super(window_title, Vector2(480, 230))
	_text = text
	_actions = actions
	closable = false


func build() -> void:
	var p := Ui.para(_text, "")
	p.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	p.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	p.size_flags_vertical = Control.SIZE_EXPAND_FILL
	# News from a mod can be long.
	body.add_child(Ui.scroll(p))
	var row := Ui.hbox(10)
	row.alignment = BoxContainer.ALIGNMENT_CENTER
	for a in _actions:
		var action: Callable = a[1]
		row.add_child(Ui.button(str(a[0]), "", func() -> void:
			close()
			if action.is_valid():
				action.call(), "PrimaryButton" if bool(a[2]) else ""))
	body.add_child(row)
