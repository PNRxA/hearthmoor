class_name TrialStrip
extends PanelContainer
## The scenario at a glance: the tally, the marks on the way to each medal, and the clock. Click it to read the rules again.

var _hud: Hud
var _icon: TextureRect
var _name: Label
var _medal: TextureRect
var _value: Label
var _clock: Label
var _bar: Control
var _note: Label
var _t: Dictionary = {}
var _d: Dictionary = {}


func _init(hud: Hud) -> void:
	_hud = hud


func _ready() -> void:
	mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	_icon = Ui.img(null, 32)
	_medal = Ui.img(null, 32)
	_name = Ui.label("", "Gold")
	_name.clip_text = true
	_name.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	_clock = Ui.label("", "Muted")
	_name.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_value = Ui.label("")
	_value.clip_text = true
	_value.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var words := Ui.vbox(-2, [_name, Ui.hbox(4, [_value, _clock])])
	words.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_bar = Control.new()
	_bar.custom_minimum_size = Vector2(0, 24)
	_bar.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_bar.draw.connect(_draw_bar)
	_note = Ui.para("")
	add_child(Ui.vbox(4, [Ui.hbox(8, [_icon, words, _medal]), _bar, _note]))
	Ui.tip(self, _tip)
	Pad.clickable(self, _open_rules)


func _gui_input(event: InputEvent) -> void:
	var b := event as InputEventMouseButton
	if b != null and b.pressed and b.button_index == MOUSE_BUTTON_LEFT:
		_open_rules()


func _open_rules() -> void:
	if _hud._must_answer():
		return
	# A second click puts the rules away again.
	for w in _hud._windows:
		if w is TrialRules:
			w.close()
			return
	_hud.open_window(TrialRules.new(_t))


func refresh(t: Dictionary) -> void:
	_t = t
	_d = Trials.def(str(t["scenario"]))
	custom_minimum_size.x = 210.0 if Ui.screen().x < 1000.0 else 250.0
	_icon.texture = Ui.icon("workshop/scenario" if str(t["scenario"]) == Trials.ADDED else "scenario/" + str(t["scenario"]))
	_name.text = str(_d["name"])
	_value.text = Trials.short_tally(_d, int(t["value"]))
	# A story without a contest has nothing to count.
	var open_end := str(_d["contest"]) == "none"
	_value.text = "" if open_end else _value.text
	(_value.get_parent() as Control).visible = not open_end
	_bar.visible = not open_end
	_medal.texture = Ui.icon("medal/" + str(t["medal"])) if t["medal"] != null else null
	_medal.visible = t["medal"] != null
	var end := int(_d["minutes"]) * 600
	_clock.visible = end > 0
	_clock.text = Ui.ticks(maxi(0, end - int(t["elapsed"])))
	_clock.theme_type_variation = "Bad" if end - int(t["elapsed"]) < 1200 else "Muted"
	_note.text = _side_note()
	_note.visible = not _note.text.is_empty()
	_bar.queue_redraw()
	reset_size()


func _side_note() -> String:
	if int(_t["next_wave"]) > 0:
		return Say.t("Attack {n} in {time}", {n = int(_t["waves"]) + 1, time = Ui.ticks(float(_t["next_wave"]))})
	if str(_d["contest"]) == "siege":
		return Say.t("The last attack is on its way") if int(_t["waves"]) >= 12 else ""
	var other: Variant = _t["other"]
	if other is Dictionary:
		var o: Dictionary = other
		if str(_d["tally"]) == "least_people":
			return Say.pair(o["name"], Say.n(int(o["value"]), "{n} citizen", "{n} citizens"))
		return Say.pair(o["name"], Ui.num(int(o["value"])))
	return ""


## Where the tally stands between nothing and gold, 0..1. In a race it is the clock that runs along the marks.
func _along(v: float) -> float:
	var marks: PackedInt32Array = _d["marks"]
	if str(_d["contest"]) == "race":
		return clampf(v / float(marks[0]), 0.0, 1.0)
	if str(_d["tally"]) == "rank":
		var last := float(int(_d["rivals"]) + 1)
		return clampf((last - v) / (last - 1.0), 0.0, 1.0) if v > 0.0 else 0.0
	return clampf(v / (float(marks[2]) * 1.06), 0.0, 1.0)


func _draw_bar() -> void:
	if _d.is_empty():
		return
	var w := _bar.size.x
	var race := str(_d["contest"]) == "race"
	_bar.draw_style_box(Ui.panel("bar_bg"), Rect2(0, 0, w, 16))
	var at := float(_t["elapsed"]) / 600.0 if race else float(_t["value"])
	var fill := roundf(w * _along(at))
	if fill >= 12.0:
		_bar.draw_style_box(Ui.panel("bar_fill_blue" if race else "bar_fill_gold"), Rect2(0, 0, fill, 16))
	for i in 3:
		var x := roundf(clampf(w * _along(float((_d["marks"] as PackedInt32Array)[i])), 9.0, w - 9.0))
		_bar.draw_rect(Rect2(x - 1, 0, 2, 18), Ui.INK)
		_bar.draw_texture_rect(Ui.icon("medal/" + Trials.MEDALS[i]), Rect2(x - 8, 8, 16, 16), false)


func _tip() -> String:
	var t := "%s\n%s\n---" % [Ui.plain(str(_d["name"])), Ui.plain(str(_d["goal"]))]
	if str(_d["contest"]) == "none":
		return t + "\n" + Ui.colored(Say.t("<<Click|Press>> to read the rules again."), Ui.MUTED)
	var beaten := bool(_t["beaten"])
	for i in 3:
		# With a rival in front, the time for gold is worth silver and the time for silver is worth bronze, as is all the rest.
		var time := i if not beaten or i == 0 else i + 1
		t += "\n[i medal/%s] %s" % [Trials.MEDALS[i], Trials.mark(_d, time) if time < 3 else Say.t("Gone to a rival")]
	if beaten:
		t += "\n---\n" + Ui.colored(Say.t("A rival was first. What would have been gold is now silver, and silver is bronze."), Ui.AMBER)
	return t + "\n---\n" + Ui.colored(Say.t("<<Click|Press>> to read the rules again."), Ui.MUTED)
