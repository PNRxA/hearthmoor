class_name SettingsWin
extends Win
## Preferences. Everything applies at once.

const LABEL := 118.0

var _pages: Segments
var _body: VBoxContainer
## The page looked at last, for the next time.
static var _last := "general"


func _init() -> void:
	super(Say.t("Settings"), Vector2(720, 540))


func build() -> void:
	_pages = Segments.new(4)
	for p: Array in [["general", Say.t("General"), "settings"], ["access", Say.t("Comfort"), "eye"], ["controls", Say.t("Controls"), "info"]]:
		_pages.add(str(p[0]), str(p[1]), "", "", "TabButton")
	_pages.picked.connect(_open)
	body.add_child(_pages)
	_body = Ui.vbox(0)
	_body.size_flags_vertical = Control.SIZE_EXPAND_FILL
	body.add_child(_body)
	_open(_last)
	Settings.changed.connect(_on_setting)


## Another language: this window is made anew at once, for it is what one looks at to see whether it was the right one.
func _on_setting(key: String) -> void:
	if key != "language":
		return
	Settings.changed.disconnect(_on_setting)
	Pad.nav.keep()
	set_title(Say.t("Settings"))
	for c in body.get_children():
		body.remove_child(c)
		c.queue_free()
	build()


func _open(id: String) -> void:
	_last = id
	_pages.select(id)
	for c in _body.get_children():
		_body.remove_child(c)
		c.queue_free()
	var page: Control
	match id:
		"access":
			page = _access()
		"controls":
			page = ControlsPage.new()
		_:
			page = _general()
	_body.add_child(Ui.scroll(page))


func _general() -> Control:
	var v := Ui.vbox(6)
	v.add_child(LanguagePicker.heading())
	v.add_child(LanguagePicker.new())
	var remark := LanguagePicker.remark()
	if remark != null:
		v.add_child(remark)
	v.add_child(Ui.label(Say.t("Sound"), "Head"))
	for pair: Array in [["vol_master", Say.t("Everything")], ["vol_music", Say.t("Music")], ["vol_ambience", Say.t("Ambience")], ["vol_sfx", Say.t("Effects")]]:
		v.add_child(_volume(str(pair[0]), str(pair[1])))
	v.add_child(Ui.label(Say.t("Display"), "Head"))
	var scales := Segments.new()
	for p: int in [75, 90, 100, 125, 150]:
		scales.add(str(p), "%d%%" % p).size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scales.select(str(roundi(Settings.num("ui_scale") * 100.0)))
	scales.picked.connect(func(id: String) -> void: Settings.put("ui_scale", id.to_float() / 100.0))
	v.add_child(Form.row(Say.t("Interface size"), scales, LABEL))
	var quality := Segments.new()
	for q: Array in [["low", Say.t("Low"), Say.t("Low\nNo clouds, lamplight, weather or people in the streets. For old or small computers.")],
			["medium", Say.t("Medium"), Say.t("Medium\nNo clouds, and fewer people, less rain and less snow.")], ["high", Say.t("High"), Say.t("High\nEverything there is to see.")]]:
		quality.add(str(q[0]), str(q[1]), "", q[2]).size_flags_horizontal = Control.SIZE_EXPAND_FILL
	quality.select(Settings.text("quality"))
	quality.picked.connect(func(id: String) -> void: Settings.put("quality", id))
	v.add_child(Form.row(Say.t("Graphics"), quality, LABEL))
	var limit := Segments.new()
	for n: int in [0, 30, 60, 120, 144]:
		limit.add(str(n), str(n) if n > 0 else Say.c("limit of frames", "None"), "", "" if n > 0 else Say.t("No limit\nAs fast as vertical sync or your computer allows.")).size_flags_horizontal = Control.SIZE_EXPAND_FILL
	limit.select(str(int(Settings.num("max_fps"))))
	limit.picked.connect(func(id: String) -> void: Settings.put("max_fps", id.to_int()))
	v.add_child(Form.row(Say.t("Frame limit"), limit, LABEL))
	var display := grid()
	toggle(display, "fullscreen", Say.t("Fullscreen"), "")
	toggle(display, "vsync", Say.t("Vertical sync"), Say.t("Vertical sync\nStops tearing. Turn it off for the lowest input delay."))
	toggle(display, "weather", Say.t("Weather effects"), Say.t("Weather effects\nRain, snow and mist over the land."))
	toggle(display, "screen_shake", Say.t("Screen shake"), "")
	toggle(display, "grid", Say.t("Tile grid"), "")
	toggle(display, "show_health", Say.t("Always show health bars"), "")
	toggle(display, "show_fps", Say.t("Show frame rate"), "")
	v.add_child(display)
	v.add_child(Ui.label(Say.t("Play"), "Head"))
	var play := grid()
	toggle(play, "edge_scroll", Say.t("Scroll at screen edges"), "")
	toggle(play, "hints", Say.t("Show key hints"), Say.t("Show key hints\nLetters on buttons, tips on what to do next, and what the buttons of a gamepad do."))
	toggle(play, "hide_codes", Say.t("Hide codes on screen"), Say.t("Hide codes on screen\nFor those who stream or share their screen. The code that lets friends into your world stays covered until you show it, and you can copy it all the same. The codes of servers you have joined are covered too."))
	v.add_child(play)
	return v


func _access() -> Control:
	var v := Ui.vbox(6)
	v.add_child(Ui.label(Say.t("Seeing"), "Head"))
	var sizes := Segments.new()
	for p: int in [100, 125, 150]:
		sizes.add(str(p), "%d%%" % p, "", Say.t("Text size\nOnly the letters. The interface size is under General.")).size_flags_horizontal = Control.SIZE_EXPAND_FILL
	sizes.select(str(roundi(Settings.num("text_size") * 100.0)))
	sizes.picked.connect(func(id: String) -> void: Settings.put("text_size", id.to_float() / 100.0))
	v.add_child(Form.row(Say.t("Text size"), sizes, LABEL))
	var colors := Segments.new()
	for c: Array in [["usual", Say.t("Usual"), ""], ["red_green", Say.t("Red and green"), Say.t("Red and green\nFor players who cannot tell red from green. Good is blue and bad is orange, on banners, bars and maps alike.")],
			["blue_yellow", Say.t("Blue and yellow"), Say.t("Blue and yellow\nFor players who cannot tell blue from green, or yellow from pink. Good is teal and bad is red.")]]:
		colors.add(str(c[0]), str(c[1]), "", c[2]).size_flags_horizontal = Control.SIZE_EXPAND_FILL
	colors.select(Settings.text("palette"))
	colors.picked.connect(func(id: String) -> void: Settings.put("palette", id))
	v.add_child(Form.row(Say.t("Hard to tell"), colors, LABEL))
	var seeing := grid()
	toggle(seeing, "markers", Say.t("Shapes besides colours"),
		Say.t("Shapes besides colours\nCrosses for foes, plus signs for allies, notches on low bars and patterns on map overlays: nothing is said by colour alone."))
	toggle(seeing, "high_contrast", Say.t("High contrast"), Say.t("High contrast\nPlain dark and light panels with clear edges."))
	toggle(seeing, "plain_font", Say.t("Plain letters"), Say.t("Plain letters\nA smooth font instead of the pixel one."))
	v.add_child(seeing)
	v.add_child(Ui.label(Say.t("Motion and light"), "Head"))
	var calm := grid()
	toggle(calm, "reduced_motion", Say.t("Less motion"), Say.t("Less motion\nNo shaking, swaying or gliding, and thinner rain and snow."))
	toggle(calm, "reduced_flashing", Say.t("Less flashing"), Say.t("Less flashing\nNo lightning, flicker or blinking. You still hear the thunder."))
	v.add_child(calm)
	v.add_child(Ui.label(Say.t("Hearing"), "Head"))
	var hearing := grid()
	toggle(hearing, "captions", Say.t("Captions for sounds"), Say.t("Captions for sounds\nTells you about alarms, battles and other sounds that matter, and where they come from."))
	v.add_child(hearing)
	v.add_child(Ui.label(Say.t("Hands and time"), "Head"))
	var pace := grid()
	toggle(pace, "tap_drag", Say.t("Click instead of drag"), Say.t("Click instead of drag\nRoads and walls begin with one click and end with the next. {box_select} begins a selection box in the same way."))
	toggle(pace, "rest_in_windows", Say.t("Pause in windows"), Say.t("Pause in windows\nTime stands still while a window is open. Only while you are alone in a world of your own."))
	toggle(pace, "half_speed", Say.t("Offer half speed"), Say.t("Offer half speed\nOne more button beside the calendar, for worlds of your own."))
	v.add_child(pace)
	return v


## Two columns of check boxes, or one for large letters.
static func grid() -> GridContainer:
	var g := GridContainer.new()
	g.columns = 2 if Settings.num("text_size") < 1.4 else 1
	g.add_theme_constant_override("h_separation", 20)
	g.add_theme_constant_override("v_separation", 4)
	return g


func _volume(key: String, name: String) -> Control:
	var value := Ui.label("%d%%" % roundi(Settings.num(key) * 100.0))
	value.custom_minimum_size.x = Ui.em(44.0)
	value.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	var s := Form.slider(Settings.num(key), 0.0, 1.0, 0.05, func(v: float) -> void:
		Settings.put(key, v)
		value.text = "%d%%" % roundi(v * 100.0)
		if key == "vol_master" or key == "vol_sfx":
			Sound.play("ui_click"))
	s.accessibility_name = name
	return Form.row(name, Ui.hbox(8, [s, value]), LABEL)


static func toggle(parent: Control, key: String, text: String, tip: String) -> void:
	var c := Form.check(text, Settings.on(key))
	c.toggled.connect(func(on: bool) -> void: Settings.put(key, on))
	if not tip.is_empty():
		Ui.tip(c, tip)
	c.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	parent.add_child(c)
