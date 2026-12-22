class_name MainMenu
extends Control
## Title screen: a column of choices on the left, windows beside it.

signal start_solo(save_name: String, opts: Dictionary)
signal join_server(address: String, password: String)

var _column: VBoxContainer
var _logo: TextureRect
var _win: Win


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_column = Ui.vbox(6)
	add_child(_column)
	_logo = TextureRect.new()
	_logo.texture = Ui.sprite("ui", "logo")
	_logo.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	_logo.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	add_child(_logo)
	var saves: Array[Dictionary] = Game.list_saves()
	saves.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return int(a["modified"]) > int(b["modified"]))
	if not saves.is_empty():
		var latest := str(saves[0]["name"])
		var b := _add("Continue", "play", func() -> void: start_solo.emit(latest, {}), "PrimaryButton")
		Ui.tip(b, "%s\nLast played %s" % [Ui.plain(latest), ago(int(saves[0]["modified"]))])
	_add("New Solo Game", "town", func() -> void: _open(NewGame.new(self)), "" if not saves.is_empty() else "PrimaryButton")
	if not saves.is_empty():
		_add("Load Game", "save", func() -> void: _open(LoadGame.new(self)))
	_add("Join Game", "players", func() -> void: _open(JoinGame.new(self)))
	_add("Settings", "settings", func() -> void: _open(SettingsWin.new()))
	_add("Credits", "score", func() -> void: _open(CreditsWin.new()))
	_add("Quit", "exit", func() -> void: get_tree().root.propagate_notification(NOTIFICATION_WM_CLOSE_REQUEST); get_tree().quit())
	Ui.scale_changed.connect(_layout)
	_layout()
	Sound.set_mood(["title"] as Array[String])
	Sound.set_ambience({"crickets_night": -4.0})


func _add(text: String, icon_id: String, action: Callable, variation := "") -> Button:
	var b := Ui.button(text, icon_id, action, variation)
	b.alignment = HORIZONTAL_ALIGNMENT_LEFT
	b.add_theme_font_override("font", ThemeBuilder.font(ThemeBuilder.FONT_HEADING))
	b.add_theme_font_size_override("font_size", 24)
	b.add_theme_constant_override("h_separation", 10)
	_column.add_child(b)
	return b


func _layout() -> void:
	var s := Ui.screen()
	var small := s.y < 620.0
	var logo := Vector2(476, 148) if s.y >= 600.0 else Vector2(238, 74)
	var x := roundf(clampf(s.x * 0.07, 20.0, 160.0))
	_logo.size = logo
	_column.add_theme_constant_override("separation", 2 if small else 8)
	_column.custom_minimum_size.x = 270
	_column.reset_size()
	_make_room.call_deferred()
	var h := logo.y + 20.0 + _column.get_combined_minimum_size().y
	var y := roundf(maxf(8.0, (s.y - h) * 0.42))
	_logo.position = Vector2(x, y)
	_column.position = Vector2(x + (roundf((logo.x - 270.0) * 0.5) if logo.x > 300.0 else 0.0), y + logo.y + 20.0)


func _open(w: Win) -> void:
	close_window()
	_win = w
	w.closed.connect(close_window)
	_make_room()
	add_child(w)


## Windows sit beside the column when they fit there and replace it when they do not.
func _make_room() -> void:
	if _win == null:
		return
	var s := Ui.screen()
	var from := _column.position.x + _column.size.x + 12.0
	var fits := from + _win.preferred.x <= s.x - 12.0
	_column.visible = fits
	_logo.visible = fits and _logo.position.x + _logo.size.x < s.x - _win.preferred.x - 12.0
	_win.region = Rect2(from, 18, s.x - from - 12.0, s.y - 26) if fits else Rect2()


## True if there was one to close.
func close_window() -> bool:
	if _win == null:
		return false
	_win.queue_free()
	_win = null
	_column.visible = true
	_logo.visible = true
	return true


func _unhandled_input(event: InputEvent) -> void:
	if event.is_action_pressed("back") and _win != null:
		_win.close()
		get_viewport().set_input_as_handled()


static func ago(unix: int) -> String:
	var s := int(Time.get_unix_time_from_system()) - unix
	if s < 90:
		return "just now"
	if s < 5400:
		return "%d minutes ago" % roundi(s / 60.0)
	if s < 129600:
		return "%d hours ago" % maxi(1, roundi(s / 3600.0))
	return "%d days ago" % roundi(s / 86400.0)
