class_name SettingsWin
extends Win
## Preferences. Everything applies at once.


func _init() -> void:
	super("Settings", Vector2(620, 480))


func build() -> void:
	var v := Ui.vbox(6)
	v.add_child(Ui.label("Sound", "Head"))
	for pair: Array in [["vol_master", "Everything"], ["vol_music", "Music"], ["vol_ambience", "Ambience"], ["vol_sfx", "Effects"]]:
		v.add_child(_volume(str(pair[0]), str(pair[1])))
	v.add_child(Ui.label("Display", "Head"))
	var scales := Segments.new()
	for p: int in [75, 90, 100, 125, 150]:
		scales.add(str(p), "%d%%" % p).size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scales.select(str(roundi(Settings.num("ui_scale") * 100.0)))
	scales.picked.connect(func(id: String) -> void: Settings.put("ui_scale", id.to_float() / 100.0))
	v.add_child(Form.row("Interface size", scales, 110))
	var quality := Segments.new()
	for q: Array in [["low", "Low", "Low\nNo clouds, lamplight, weather or people in the streets. For old or small computers."],
			["medium", "Medium", "Medium\nNo clouds, and fewer people, less rain and less snow."], ["high", "High", "High\nEverything there is to see."]]:
		quality.add(str(q[0]), str(q[1]), "", q[2]).size_flags_horizontal = Control.SIZE_EXPAND_FILL
	quality.select(Settings.text("quality"))
	quality.picked.connect(func(id: String) -> void: Settings.put("quality", id))
	v.add_child(Form.row("Graphics", quality, 110))
	var limit := Segments.new()
	for n: int in [0, 30, 60, 120, 144]:
		limit.add(str(n), str(n) if n > 0 else "None", "", "" if n > 0 else "No limit\nAs fast as vertical sync or your computer allows.").size_flags_horizontal = Control.SIZE_EXPAND_FILL
	limit.select(str(int(Settings.num("max_fps"))))
	limit.picked.connect(func(id: String) -> void: Settings.put("max_fps", id.to_int()))
	v.add_child(Form.row("Frame limit", limit, 110))
	var grid := GridContainer.new()
	grid.columns = 2
	grid.add_theme_constant_override("h_separation", 20)
	grid.add_theme_constant_override("v_separation", 4)
	_toggle(grid, "fullscreen", "Fullscreen", "")
	_toggle(grid, "vsync", "Vertical sync", "Vertical sync\nStops tearing. Turn it off for the lowest input delay.")
	_toggle(grid, "weather", "Weather effects", "Weather effects\nRain, snow and mist over the land.")
	_toggle(grid, "screen_shake", "Screen shake", "")
	_toggle(grid, "grid", "Tile grid", "")
	_toggle(grid, "show_health", "Always show health bars", "")
	_toggle(grid, "show_fps", "Show frame rate", "")
	v.add_child(grid)
	v.add_child(Ui.label("Play", "Head"))
	var play := grid.duplicate(0) as GridContainer
	for c in play.get_children():
		play.remove_child(c)
		c.free()
	_toggle(play, "edge_scroll", "Scroll at screen edges", "")
	_toggle(play, "hints", "Show key hints", "Show key hints\nLetters on buttons and tips on what to do next.")
	_toggle(play, "markers", "Colour-blind friendly markers",
		"Colour-blind friendly markers\nAdds symbols wherever colour alone tells friend from foe or good from bad.")
	v.add_child(play)
	body.add_child(Ui.scroll(v))


func _volume(key: String, name: String) -> Control:
	var value := Ui.label("%d%%" % roundi(Settings.num(key) * 100.0))
	value.custom_minimum_size.x = 44
	value.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	var s := Form.slider(Settings.num(key), 0.0, 1.0, 0.05, func(v: float) -> void:
		Settings.put(key, v)
		value.text = "%d%%" % roundi(v * 100.0)
		if key == "vol_master" or key == "vol_sfx":
			Sound.play("ui_click"))
	return Form.row(name, Ui.hbox(8, [s, value]), 110)


func _toggle(parent: Control, key: String, text: String, tip: String) -> void:
	var c := Form.check(text, Settings.on(key))
	c.toggled.connect(func(on: bool) -> void: Settings.put(key, on))
	if not tip.is_empty():
		Ui.tip(c, tip)
	c.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	parent.add_child(c)
