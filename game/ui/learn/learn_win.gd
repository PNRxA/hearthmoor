class_name LearnWin
extends Win
## Before the guided first game: what it is, who will be talking, and which people to begin with.

var _menu: MainMenu


func _init(menu: MainMenu) -> void:
	super(Say.t("Learn to play"), Vector2(640, 440))
	_menu = menu


func build() -> void:
	var v := Ui.vbox(10)
	var pic := TextureRect.new()
	pic.texture = Ui.sprite("ui", "portrait/adviser")
	pic.custom_minimum_size = Vector2(96, 96)
	pic.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var who := Ui.vbox(2, [Ui.label("Perpetua Quill", "Head"), Ui.para(Say.t("\"I will tell you what to do. You may then do something else. Most of them do.\""), "")])
	who.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	who.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	v.add_child(Ui.hbox(12, [Trials.picture("first_hearth"), Ui.vbox(6, [Ui.hbox(12, [Ui.box("PageInsetPanel", pic), who])])]))
	(v.get_child(0).get_child(1) as Control).size_flags_horizontal = Control.SIZE_EXPAND_FILL
	v.add_child(Ui.para(Say.t("A quiet valley, a kind neighbour and an adviser who explains the rest, one thing at a time, in about a quarter of an hour. Skip whatever you know, and end the lesson whenever you like. The world is a real one and simply goes on."), ""))
	v.add_child(Ui.hbox(8, [Ui.label(Say.c("a nation with its culture", "People"), "Muted"), PeopleRow.new()]))
	body.add_child(Ui.scroll(v))
	var go := Ui.button(Say.t("Begin"), "", _start, "PrimaryButton")
	go.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	go.custom_minimum_size.x = 160
	body.add_child(go)


func _start() -> void:
	_menu.start_solo.emit(Trials.fresh_name(Say.t("First Hearth")), {"new": true, "scenario": "first_hearth"})
