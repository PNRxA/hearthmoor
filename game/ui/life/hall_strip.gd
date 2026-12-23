class_name HallStrip
extends VBoxContainer
## The part of a building card that only our own town halls have: focus, works under way, and the way to more.

var _hud: Hud
var _id := -1
var _focus: Button
var _studs: HBoxContainer
var _bar: Meter
var _idle: Label
var _rank := -1


func _init(hud: Hud) -> void:
	_hud = hud
	add_theme_constant_override("separation", 4)
	_focus = Ui.button("", "town", _open, "SmallButton")
	_focus.add_theme_constant_override("icon_max_width", 16)
	Ui.tip(_focus, _tip)
	_studs = Ui.hbox(0)
	_studs.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	_bar = Meter.new(16, "gold")
	add_child(Ui.hbox(8, [_focus, _studs]))
	add_child(_bar)
	_idle = Ui.para(Say.t("The hall has time for a project"), "")
	add_child(_idle)


func show_town(id: int) -> void:
	_id = id
	var t := Life.town(id)
	visible = not t.is_empty()
	if not visible:
		return
	var known: bool = t["focus"] != null
	Ui.set_text(_focus, Say.t("Known for: {focus}", {focus = Db.label("focuses", str(t["focus"]))}) if known else Say.t("Choose a focus"))
	_focus.icon = Ui.icon("focus/" + str(t["focus"]) if known else "star")
	if _rank != int(t["rank"]):
		_rank = int(t["rank"])
		HudWin.clear(_studs)
		_studs.add_child(Life.studs(_rank, 5))
	_studs.visible = known
	var busy: Variant = t["work"]
	_bar.visible = busy != null
	# With large letters on a small screen, the tip says it.
	_idle.visible = busy == null and Ui.screen().y >= Ui.em(400.0)
	if busy != null:
		_bar.set_value(float((busy as Dictionary)["progress"]))
		_bar.caption = Life.work_name(str((busy as Dictionary)["id"]), id)


func _open() -> void:
	TownsPage.chosen = _id
	_hud.open_realm("towns")


func _tip() -> String:
	var g := Life.governor_of(_id)
	var t: String = Say.t("Town affairs\nIts focus, its hall and its works.")
	if (Life.town(_id) as Dictionary).get("work") == null:
		t += "\n---\n" + Say.t("The hall has time for a project")
	return t + ("" if g.is_empty() else "\n---\n[i governor] " + Say.t("{name} governs here.", {name = g["name"]}))
