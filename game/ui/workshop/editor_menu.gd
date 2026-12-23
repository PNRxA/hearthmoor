class_name EditorMenu
extends Win
## Everything about the map that is not drawing.

var _editor: MapEditor


func _init(editor: MapEditor) -> void:
	super(Say.t("Map editor"), Vector2(380, 560))
	_editor = editor


func build() -> void:
	var v := Ui.vbox(8)
	v.size_flags_vertical = Control.SIZE_EXPAND_FILL
	v.alignment = BoxContainer.ALIGNMENT_CENTER
	v.add_child(_entry(Say.t("Back to the map"), "play", Callable(), "PrimaryButton"))
	v.add_child(_entry(Say.t("Save"), "save", _editor.save))
	v.add_child(_entry(Say.t("Name and description"), "edit", _editor.describe))
	v.add_child(_entry(Say.t("Make the land anew"), "rotate", _editor.scramble))
	v.add_child(_entry(Say.t("Share it"), "workshop/give_away", _editor.share))
	v.add_child(_entry(Say.t("Settings"), "settings", func() -> void: _editor._open(SettingsWin.new())))
	v.add_child(_entry(Say.t("How to draw a map"), "help", func() -> void: _editor._open(EditorHelp.new())))
	v.add_child(_entry(Say.t("Back to the Workshop"), "exit", _editor.leave))
	body.add_child(Ui.scroll(v))


## Closes the menu and does something else.
func _entry(text: String, icon_id: String, action: Callable, variation := "") -> Button:
	var b := Ui.button(text, icon_id, func() -> void:
		close()
		if action.is_valid():
			action.call(), variation)
	b.alignment = HORIZONTAL_ALIGNMENT_LEFT
	return b
