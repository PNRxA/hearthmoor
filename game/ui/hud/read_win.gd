class_name ReadWin
extends Win
## News too long for a notice. Stays until it is closed.

var _hud: Hud
var _text: String
var _tile: Vector2i


func _init(hud: Hud, text: String, tile: Vector2i) -> void:
	super(Say.t("News"), Vector2(560, 380))
	_hud = hud
	_text = text
	_tile = tile


func build() -> void:
	body.add_child(Ui.scroll(Ui.para(_text, "")))
	var row := Ui.hbox(10)
	row.alignment = BoxContainer.ALIGNMENT_CENTER
	if _tile.x >= 0:
		row.add_child(Ui.button(Say.t("Show the place"), "", func() -> void:
			close()
			_hud.view.focus_tile(_tile)))
	row.add_child(Ui.button("Good", "", close, "PrimaryButton"))
	body.add_child(row)
