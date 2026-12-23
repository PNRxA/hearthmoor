class_name LoadGame
extends Win
## Saved solo worlds, newest first.

var _menu: MainMenu
var _list: VBoxContainer
var _confirm := ""
var _online: OnlineChoice


func _init(menu: MainMenu) -> void:
	super(Say.t("Load Game"), Vector2(560, 460))
	_menu = menu


func build() -> void:
	_list = Ui.vbox(6)
	body.add_child(Ui.scroll(_list))
	_online = OnlineChoice.new()
	body.add_child(_online)
	_fill()


func _fill() -> void:
	for c in _list.get_children():
		c.queue_free()
	var saves: Array[Dictionary] = Game.list_saves()
	saves.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return int(a["modified"]) > int(b["modified"]))
	if saves.is_empty():
		_list.add_child(Ui.para(Say.t("No saved worlds yet.")))
	for s in saves:
		var id := str(s["name"])
		var name := Ui.label(id)
		name.clip_text = true
		name.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		var play := Ui.button(Say.t("Play"), "", func() -> void: _menu.start_solo.emit(id, {"online": _online.is_on()}), "SmallButton")
		var sure := _confirm == id
		var bin := Ui.button(Say.t("Really delete?") if sure else "", "" if sure else "trash", _delete.bind(id), "SmallButton")
		Ui.tip(bin, Say.t("Delete this world\nThis cannot be undone."))
		_list.add_child(Ui.box("CardPanel", Ui.hbox(8, [
			Ui.img(Ui.icon("save")), name, Ui.label(MainMenu.ago(int(s["modified"])), "Muted"), play, bin])))


func _delete(id: String) -> void:
	if _confirm == id:
		Game.delete_save(id)
		_confirm = ""
	else:
		_confirm = id
	_fill()
