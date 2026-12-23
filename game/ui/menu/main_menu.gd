class_name MainMenu
extends Control
## Title screen: a column of choices in the middle, which windows replace.

signal start_solo(save_name: String, opts: Dictionary)
signal join_server(address: String, password: String)
signal join_code(code: String, password: String)
## The map on the desk of the workshop is to be worked on.
signal edit_map

## Of each choice.
const WIDTH := 270.0

var _column: GridContainer
var _logo: TextureRect
var _win: Win
## A corner of its own, a globe and the name a language gives itself: whoever cannot read the rest finds this.
var _language: Button
## The saves the column was made for.
var _saves: Array[Dictionary] = []
## The choices were made for other letters.
var _stale := false


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_to_group(Navigator.SCOPE)
	_column = GridContainer.new()
	_column.add_theme_constant_override("h_separation", 8)
	_column.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_column)
	_logo = TextureRect.new()
	_logo.texture = Ui.sprite("ui", "logo")
	_logo.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	_logo.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	add_child(_logo)
	_language = Ui.button("", "language", func() -> void: _open(LanguageWin.new()), "SmallButton")
	add_child(_language)
	_name_language()
	_fill_column(_list_saves())
	Ui.scale_changed.connect(_layout)
	Ui.theme_changed.connect(func() -> void: _stale = true)
	_layout()
	Sound.set_mood(["title"] as Array[String])
	Sound.set_ambience({"crickets_night": -4.0})
	if not Trials.again.is_empty():
		_open(ScenarioWin.new(self, Trials.again))
		Trials.again = ""


func _name_language() -> void:
	Ui.set_text(_language, str(Say.languages().get(Say.language(), Say.language())))
	Ui.tip(_language, Say.t("Language"))
	_language.reset_size()


func _list_saves() -> Array[Dictionary]:
	var saves: Array[Dictionary] = Game.list_saves()
	saves.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return int(a["modified"]) > int(b["modified"]))
	return saves


func _fill_column(saves: Array[Dictionary]) -> void:
	_saves = saves
	for b in _column.get_children():
		_column.remove_child(b)
		b.queue_free()
	if not saves.is_empty():
		var latest := str(saves[0]["name"])
		var b := _add(Say.t("Continue"), "play", func() -> void: start_solo.emit(latest, {}), "PrimaryButton")
		Ui.tip(b, Ui.plain(latest) + "\n" + Say.t("Last played: {when}", {when = ago(int(saves[0]["modified"]))}))
	_add(Say.t("Learn to play"), "learn", func() -> void: _open(LearnWin.new(self)), "" if not saves.is_empty() else "PrimaryButton")
	_add(Say.t("New Solo Game"), "town", func() -> void: _open(NewGame.new(self)))
	_add(Say.t("Scenarios"), "scenarios", func() -> void: _open(ScenarioWin.new(self)))
	if not saves.is_empty():
		_add(Say.t("Load Game"), "save", func() -> void: _open(LoadGame.new(self)))
	_add(Say.t("Workshop"), "workshop/bench", open_workshop.bind("map"))
	_add(Say.t("Join Game"), "players", open_join)
	_add(Say.t("Settings"), "settings", func() -> void: _open(SettingsWin.new()))
	_add(Say.t("Credits"), "score", func() -> void: _open(CreditsWin.new()))
	_add(Say.t("Quit"), "exit", func() -> void: get_tree().root.propagate_notification(NOTIFICATION_WM_CLOSE_REQUEST))


func _add(text: String, icon_id: String, action: Callable, variation := "") -> Button:
	var b := Ui.button(text, icon_id, action, variation)
	b.alignment = HORIZONTAL_ALIGNMENT_LEFT
	b.custom_minimum_size.x = Ui.em(WIDTH)
	b.add_theme_font_override("font", ThemeBuilder.font(ThemeBuilder.FONT_HEADING))
	b.add_theme_font_size_override("font_size", Ui.font_px(24))
	b.add_theme_constant_override("h_separation", 10)
	_column.add_child(b)
	return b


func _layout() -> void:
	var s := Ui.screen()
	var small := s.y < 620.0
	var logo := Vector2(476, 148) if s.y >= 600.0 else Vector2(238, 74)
	var x := roundf((s.x - logo.x) * 0.5)
	_logo.size = logo
	_column.add_theme_constant_override("v_separation", 2 if small else 8)
	_column.columns = 1
	# On a low screen the choices stand two by two.
	if logo.y + 28.0 + _column.get_combined_minimum_size().y > s.y:
		_column.columns = 2
		_column.add_theme_constant_override("v_separation", 8)
	_column.reset_size()
	var h := logo.y + 20.0 + _column.get_combined_minimum_size().y
	var y := roundf(maxf(8.0, (s.y - h) * 0.42))
	_logo.position = Vector2(x, y)
	_language.position = Vector2(s.x - _language.get_combined_minimum_size().x - 12.0, 12.0)
	_column.position = Vector2(roundf((s.x - _column.get_combined_minimum_size().x) * 0.5), y + logo.y + 20.0)


func _open(w: Win) -> void:
	close_window()
	_win = w
	w.closed.connect(close_window)
	_make_room()
	add_child(w)


## Where to join. The fields for the code and the password start with these.
func open_join(code := "", password := "") -> void:
	_open(JoinGame.new(self, code, password))


## What players make themselves. `kind` is "map", "scenario" or "mod". Offers what an accident has left behind, unless we `resume`
## something else.
func open_workshop(kind: String, resume := false) -> void:
	var w := WorkshopWin.new(self, kind)
	_open(w)
	if not resume:
		w.offer_lost()


## Goes on with the scenario that was being written.
func write_scenario() -> void:
	(_win as WorkshopWin).write("", true)


func in_workshop() -> bool:
	return _win is WorkshopWin


func _make_room() -> void:
	_column.visible = _win == null
	_logo.visible = _win == null
	_language.visible = _win == null


## True if there was one to close.
func close_window() -> bool:
	if _win == null:
		return false
	_win.queue_free()
	_win = null
	# The window may have deleted some.
	var saves := _list_saves()
	if saves != _saves:
		_fill_column(saves)
		_layout()
	_make_room()
	if _stale:
		_stale = false
		_name_language()
		_fill_column(_saves)
		_layout()
	return true


func _unhandled_input(event: InputEvent) -> void:
	# Not while something else lies over it, like the news that a server does not answer.
	if event.is_action_pressed("back") and _win != null and Pad.nav.scope() == _win:
		_win.close()
		get_viewport().set_input_as_handled()


static func ago(unix: int) -> String:
	var s := int(Time.get_unix_time_from_system()) - unix
	if s < 90:
		return Say.t("just now")
	if s < 5400:
		return Say.n(roundi(s / 60.0), "{n} minute ago", "{n} minutes ago")
	if s < 129600:
		return Say.n(maxi(1, roundi(s / 3600.0)), "{n} hour ago", "{n} hours ago")
	return Say.n(roundi(s / 86400.0), "{n} day ago", "{n} days ago")
