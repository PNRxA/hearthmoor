class_name SceneWin
extends Win
## Something happens to a party, and somebody has to say what they do. Afterwards the same page tells how it went.

const FRAME := 82.0

var _trip: int
var _step := -1
var _all: VBoxContainer
var _left: Meter
var _again := 0.0
## An answer is on its way.
var _said := false


func _init(trip: int) -> void:
	_trip = trip
	super("Expedition", Vector2(700, 520))
	# It cannot be taken back, so a button that was meant for the map never answers it.
	Navigator.unasked(self)


## Between the side columns where there is room, like other decisions.
func area() -> Rect2:
	var s := Ui.screen()
	if s.x < 1270.0:
		return super()
	var left := SelectionPanel.WIDTH + Hud.EDGE * 2.0
	return Rect2(left, 18, s.x - left - Notices.WIDTH - Hud.EDGE * 2.0, s.y - 26 - HintBar.room())


func build() -> void:
	_all = Ui.vbox(8)
	body.add_child(Ui.scroll(_all))
	_all.minimum_size_changed.connect(func() -> void: fit.call_deferred())
	Game.heroes_updated.connect(refresh)
	refresh()


func fit() -> void:
	super()
	if _all == null:
		return
	var a := area()
	size.y = minf(_all.get_combined_minimum_size().y + FRAME, a.size.y)
	move_to((a.position + (a.size - size) * 0.5).round())


func _process(delta: float) -> void:
	_again -= delta
	if _again <= 0.0 and _left != null and is_instance_valid(_left):
		_again = 0.25
		_clock()


func trip() -> int:
	return _trip


func refresh() -> void:
	var t := Heroes.find("trips", "id", _trip)
	if t.is_empty():
		# They are home, or nobody is left. The last page stays to be read.
		if _step >= 0 and _left != null:
			close.call_deferred()
		return
	if str(t["stage"]) == "deciding":
		if int(t["step"]) != _step:
			_ask(t)
		else:
			_advise(t)
	elif _step >= 0 and _left != null and (t["pages"] as Array).size() > _step:
		_tell(t)


func _head(scene: Dictionary, text: Control) -> void:
	set_title(str(scene["name"]))
	accessibility_name = title
	HudWin.clear(_all)
	_all.add_child(Ui.hbox(14, [Heroes.vignette(str(scene["id"]), 192.0 if Ui.screen().x >= 800.0 else 144.0), text]))


func _ask(t: Dictionary) -> void:
	_step = int(t["step"])
	_said = false
	var s := Db.entry("scenes", str(t["scene"]))
	var mine: bool = int(t["civ"]) == Game.my_civ()
	var words := Ui.para(str(s["desc"]).replace("{realm}", str(t["other"])), "")
	words.size_flags_vertical = Control.SIZE_EXPAND_FILL
	words.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	_left = Meter.new(16, "gold")
	var side := Ui.vbox(6, [words, Heroes.faces(t["party"] as Array), _left, Ui.para("After that they take the careful way.")])
	side.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_head(s, side)
	if not mine:
		_all.add_child(Ui.para("It is their expedition, and they decide. You can tell them what you would do.", "Amber"))
	var choices: Array = s["choices"]
	for i in choices.size():
		_all.add_child(_choice(i, choices[i] as Dictionary, t))
	_clock()
	_advise(t)
	fit.call_deferred()


func _choice(i: int, c: Dictionary, t: Dictionary) -> Button:
	var odds: Dictionary = (t["odds"] as Array)[i] if i < (t["odds"] as Array).size() else {"chance": 100, "who": "", "why": []}
	var sure: bool = c["craft"] == null
	var label := Ui.para(str(c["label"]), "Head")
	var chance := Ui.label("Safe" if sure else "%d%%" % int(odds["chance"]), "Head")
	chance.add_theme_color_override("font_color", Heroes.odds_color(int(odds["chance"])))
	var top := Ui.hbox(8, [label, chance])
	var why := Ui.para("This needs no luck." if sure else " ".join((odds["why"] as Array).filter(func(w: String) -> bool: return not w.is_empty())))
	var v := Ui.vbox(-2, [top, why])
	v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var friend := Ui.para("Our friends would do this.", "Good")
	friend.visible = false
	v.add_child(friend)
	var icon := Ui.img(Ui.icon("craft/" + str(c["craft"]) if not sure else "home"), 32)
	var b := Heroes.card(Ui.hbox(10, [icon, v]), _say.bind(i))
	b.set_meta("friend", friend)
	b.set_meta("nav_id", "choice %d" % i)
	b.accessibility_name = "%s, %s" % [c["label"], chance.text]
	b.accessibility_description = why.text
	return b


func _say(i: int) -> void:
	_said = true
	Game.command("decide_expedition", {"trip": _trip, "step": _step, "choice": i})
	if int(Heroes.find("trips", "id", _trip).get("civ", -1)) != Game.my_civ():
		close()


func _advise(t: Dictionary) -> void:
	var i := 0
	for c in _all.get_children():
		if c.has_meta("friend"):
			(c.get_meta("friend") as Control).visible = t["advice"] != null and int(t["advice"]) == i
			i += 1


func _clock() -> void:
	var t := Heroes.find("trips", "id", _trip)
	if t.is_empty() or str(t["stage"]) != "deciding":
		return
	var all := maxf(1.0, float(t["until"]) - float(t["since"]))
	var left := maxf(0.0, float(t["until"]) - Heroes.now())
	_left.set_value(left / all)
	_left.caption = Ui.ticks(left)


## How it went.
func _tell(t: Dictionary) -> void:
	var p: Dictionary = (t["pages"] as Array)[_step]
	var s := Db.entry("scenes", str(p["scene"]))
	_left = null
	_said = true
	var v := Ui.vbox(6, [Ui.para(str(((s["choices"] as Array)[int(p["choice"])] as Dictionary)["label"]), "Amber"), Ui.para(str(p["text"]), "")])
	if not str(p["finds"]).is_empty():
		v.add_child(Ui.para(str(p["finds"]), "Good" if bool(p["won"]) else "Muted"))
	v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_head(s, v)
	var on := Ui.button("Go on", "check", close, "PrimaryButton")
	on.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	_all.add_child(on)
	fit.call_deferred()
