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
	var address: String = Game.host_address()
	if not address.is_empty():
		var b := _entry("Copy address", "copy", Callable())
		b.pressed.connect(func() -> void:
			DisplayServer.clipboard_set(address)
			b.text = "Copied!")
		Ui.tip(b, "Invite friends\nThey choose Join Game and type %s" % address)
		v.add_child(b)
	v.add_child(_entry("Leave to title", "exit", func() -> void: leave.emit()))
	var solo: bool = Game.is_host() and Game.players().size() <= 1
	var note := Ui.para("Your world is saved when you leave." if solo else "A steward will look after your realm until you return.")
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


func _entry(text: String, icon_id: String, action: Callable, variation := "") -> Button:
	var b := Ui.button(text, icon_id, action, variation)
	b.alignment = HORIZONTAL_ALIGNMENT_LEFT
	return b
