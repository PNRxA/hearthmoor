class_name Calendar
extends HBoxContainer
## Season, day, a little sky that follows the sun, the weather, and speed controls for whoever may use them.

const SKY := {0.0: "1b2040", 0.21: "4f3a8a", 0.27: "e08a3c", 0.33: "86b2d4", 0.68: "86b2d4", 0.75: "cc6549", 0.8: "4f3a8a", 0.86: "1b2040"}

var _hud: Hud
var _sky: Control
var _season: TextureRect
var _date: Label
var _weather: TextureRect
var _speeds: Segments
var _time := 0.3


func _init(hud: Hud) -> void:
	_hud = hud


func _ready() -> void:
	add_theme_constant_override("separation", 6)
	_sky = Control.new()
	_sky.custom_minimum_size = Vector2(54, 38)
	_sky.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	_sky.draw.connect(_draw_sky)
	Ui.tip(_sky, _tip)
	add_child(_sky)
	_season = Ui.img(null, 32)
	Ui.tip(_season, _tip)
	add_child(_season)
	_date = Ui.label("")
	_date.add_theme_constant_override("line_spacing", -4)
	_date.custom_minimum_size.x = 52
	_date.add_theme_font_size_override("font_size", Chip._px())
	_date.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	Ui.tip(_date, _tip)
	add_child(_date)
	_speeds = Segments.new(0)
	_speeds.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	for s: Array in [["0", "pause", Say.t("Pause\n{pause_game}")], [str(Hud.HALF), "slow", Say.t("Half speed\nFor those who like to take their time.")], ["1", "play", Say.t("Normal speed\n1x")], ["2", "fast", Say.t("Fast\n2x")], ["3", "faster", Say.t("Fastest\n3x")]]:
		_speeds.add(str(s[0]), "", str(s[1]), Ui.keyed.bind(str(s[2])), "SpeedButton")
	_speeds.picked.connect(func(id: String) -> void: Game.set_speed(id.to_int()))
	add_child(_speeds)
	var menu := Ui.button("", "menu", func() -> void: _hud.open_menu(), "IconButton")
	menu.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	Ui.tip(menu, Ui.keyed.bind(Say.t("Menu\n<<{back}|{pad_menu}>>")))
	add_child(menu)
	Game.world_updated.connect(refresh)
	Settings.changed.connect(func(key: String) -> void:
		if key == "half_speed":
			refresh())
	Game.players_updated.connect(refresh)
	refresh()


func set_compact(on: bool) -> void:
	_sky.visible = not on
	_date.visible = not on


func refresh() -> void:
	var w: Dictionary = Game.world()
	if w.is_empty():
		return
	_time = float(w["time_of_day"])
	_sky.queue_redraw()
	_season.texture = Ui.icon("season/" + str(w["season"]))
	_date.text = Say.t("{season}\nYear {year}", {season = Db.label("seasons", str(w["season"])), year = str(int(w["year"]))})
	_speeds.visible = Hud.may_set_speed()
	_speeds.button(str(Hud.HALF)).visible = Settings.on("half_speed") or int(w["speed"]) == Hud.HALF
	_speeds.select(str(int(w["speed"])))


func _draw_sky() -> void:
	var s := _sky.size
	_sky.draw_rect(Rect2(Vector2.ZERO, s), Ui.INK)
	var c := Color("1b2040")
	for t: float in SKY:
		if _time >= t:
			c = Color(SKY[t] as String)
	_sky.draw_rect(Rect2(2, 2, s.x - 4, s.y - 4), c)
	var day := _time >= 0.25 and _time < 0.75
	if not day:
		for p: Vector2 in [Vector2(10, 9), Vector2(26, 6), Vector2(40, 12), Vector2(46, 20), Vector2(18, 18)]:
			_sky.draw_rect(Rect2(p, Vector2(2, 2)), Color("cdb6f1"))
	var along := (_time - 0.25) * 2.0 if day else fposmod(_time - 0.75, 1.0) * 2.0
	var at := Vector2(6.0 + along * (s.x - 18.0), 22.0 - sin(along * PI) * 16.0)
	at = (at / 2.0).round() * 2.0
	var orb := Color("fbdf6b") if day else Color("eef6f7")
	_sky.draw_rect(Rect2(at + Vector2(0, 2), Vector2(10, 6)), orb)
	_sky.draw_rect(Rect2(at + Vector2(2, 0), Vector2(6, 10)), orb)
	if not day:
		_sky.draw_rect(Rect2(at + Vector2(4, 2), Vector2(4, 4)), Color("b9cde0"))
	# Rolling hills in front.
	var ground := Color("3b6b43") if day else Color("1f4746")
	for x in range(2, int(s.x) - 2, 2):
		var h := roundf((8.0 + 3.0 * sin(x * 0.13)) / 2.0) * 2.0
		_sky.draw_rect(Rect2(x, s.y - 2.0 - h, 2, h), ground)
	var weather := str(Game.world().get("weather", "clear"))
	if weather != "clear":
		_sky.draw_texture_rect(Ui.icon("weather/" + weather), Rect2(s.x - 20.0, 3, 16, 16), false)


func _tip() -> String:
	var w: Dictionary = Game.world()
	var tick := int(w["tick"])
	var day := tick / 900 % 3 + 1
	var hour := int(float(w["time_of_day"]) * 24.0)
	var t := Say.t("{season}, year {year}\nDay {day} of 3, about {hour}:00", {season = Db.label("seasons", str(w["season"])), year = str(int(w["year"])), day = int(day), hour = hour})
	t += "\n[i weather/%s] %s" % [w["weather"], Db.label("weathers", str(w["weather"]))]
	t += "\n---\n%s\n%s" % [Db.entry("seasons", str(w["season"])).get("desc", ""), Say.t("Next season in {time}", {time = Ui.ticks(2700 - tick % 2700)})]
	var past: Array = (Game.chronicle() as Dictionary)["past"]
	if not past.is_empty():
		var last: Dictionary = past[past.size() - 1]
		t += "\n---\n[i laurel] " + Say.t("After the Era of {realm}", {realm = Ui.plain(str(last["winner_name"]))})
	if int(w["speed"]) == 0:
		t += "\n" + Ui.colored(Say.c("the game", "Paused"), Ui.AMBER)
	return t
