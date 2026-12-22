class_name PauseMenu
extends Win
## Esc menu. Pauses solo games while it is open.

signal leave

var _hud: Hud
var _was := -1


func _init(hud: Hud) -> void:
	super("Hearthmoor", Vector2(360, 420))
	_hud = hud


func build() -> void:
	var v := Ui.vbox(8)
	v.size_flags_vertical = Control.SIZE_EXPAND_FILL
	v.alignment = BoxContainer.ALIGNMENT_CENTER
	v.add_child(_entry("Back to the realm", "play", close, "PrimaryButton"))
	v.add_child(_entry("Settings", "settings", func() -> void: _hud.open_window(SettingsWin.new())))
	v.add_child(_entry("How to play", "help", func() -> void:
		close()
		_hud.toggle_panel("help")))
	if Game.is_hosting():
		v.add_child(_invite())
	v.add_child(_entry("Leave to title", "exit", func() -> void: leave.emit()))
	var solo: bool = Game.is_host() and Game.players().size() <= 1
	var text := "A steward will look after your realm until you return."
	if solo:
		text = "Your world is saved when you leave."
	elif Game.is_hosting():
		text = "Leaving closes this world for everyone. It is saved for next time."
	var note := Ui.para(text)
	note.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	v.add_child(note)
	body.add_child(Ui.scroll(v))
	if solo and int(Game.world().get("speed", 0)) > 0:
		_was = int(Game.world()["speed"])
		Game.set_speed(0)
	closed.connect(_resume)


func _resume() -> void:
	if _was > 0:
		Game.set_speed(_was)
		_was = -1


## Opens the running game to friends. Once it is open, copies the address they need.
func _invite() -> Button:
	var b := _entry("Open to friends", "players", Callable())
	var show_address := func() -> void:
		var address: String = Game.host_address()
		b.text = "Copy %s" % address
		b.icon = Ui.icon("copy")
		Ui.tip(b, "Invite friends\nThey choose Join Game and type %s" % address)
	if Game.is_open():
		show_address.call()
	else:
		Ui.tip(b, "Open to friends\nLets others on your network join this world while you play. The world no longer pauses while they are here.")
	b.pressed.connect(func() -> void:
		if Game.is_open():
			DisplayServer.clipboard_set(Game.host_address())
			b.text = "Copied!"
		elif not str(Game.open_to_friends()).is_empty():
			show_address.call())
	return b


func _entry(text: String, icon_id: String, action: Callable, variation := "") -> Button:
	var b := Ui.button(text, icon_id, action, variation)
	b.alignment = HORIZONTAL_ALIGNMENT_LEFT
	return b
