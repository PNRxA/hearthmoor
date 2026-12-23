class_name ResearchWidget
extends PanelContainer
## Current research and progress towards the next age. Click for the technology tree.

var _hud: Hud
var _icon: TextureRect
var _name: Label
var _bar: Meter
var _age: Label
var _age_bar: Meter
var _age_icon: TextureRect


func _init(hud: Hud) -> void:
	_hud = hud


func _ready() -> void:
	mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	var v := Ui.vbox(4)
	add_child(v)
	_icon = Ui.img(null, 32)
	_name = Ui.label("")
	_name.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_name.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_bar = Meter.new(16, "blue")
	var right := Ui.vbox(0, [_name, _bar])
	right.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	v.add_child(Ui.hbox(8, [_icon, right]))
	_age_icon = Ui.img(null, 16)
	_age = Ui.label("", "Muted")
	_age_bar = Meter.new(8, "violet")
	v.add_child(Ui.hbox(6, [_age_icon, _age, _age_bar]))
	Ui.tip(self, _tip)
	Pad.clickable(self, func() -> void: _hud.toggle_panel("tech"))
	Game.own_updated.connect(refresh)
	Game.civs_updated.connect(refresh)
	Pad.changed.connect(refresh)
	refresh()


func _gui_input(event: InputEvent) -> void:
	var b := event as InputEventMouseButton
	if b != null and b.pressed and b.button_index == MOUSE_BUTTON_LEFT:
		_hud.toggle_panel("tech")


func refresh() -> void:
	var own := Db.own()
	if own.is_empty():
		return
	var id: Variant = own.get("researching")
	if id == null:
		_icon.texture = Ui.icon("research")
		_name.text = Say.t("Choose a technology")
		_name.theme_type_variation = "Amber"
		_bar.set_value(0.0)
		_bar.caption = Ui.keyed(Say.t("<<Press {panel_tech}|Pick one>>"))
	else:
		var d := Db.tech(str(id))
		var cost := float(d["cost"])
		var got := float(own["research_points"])
		var rate := float(own["knowledge_rate"])
		_icon.texture = Ui.icon("tech/" + str(id))
		_name.text = str(d["name"])
		_name.theme_type_variation = ""
		_bar.set_value(got / cost)
		_bar.caption = Ui.clock((cost - got) / rate * 60.0) if rate > 0.01 else Say.t("No scholars")
	var at := age_progress()
	_age_icon.texture = Ui.icon("age/" + str(at["age"]))
	_age.text = "%d / %d" % [at["known"], at["goal"]] if int(at["goal"]) > 0 else Say.t("Final age")
	_age_bar.set_value(float(at["value"]))


## The realm's age and how many technologies the next one needs.
static func age_progress() -> Dictionary:
	var known := (Db.own().get("known", []) as Array).size()
	var ages := Db.list("ages")
	var now := 0
	for i in ages.size():
		if known >= int((ages[i] as Dictionary)["techs_needed"]):
			now = i
	var low := int((ages[now] as Dictionary)["techs_needed"])
	var out := {"age": str((ages[now] as Dictionary)["id"]), "known": known, "goal": 0, "value": 1.0, "next": ""}
	if now + 1 < ages.size():
		var next: Dictionary = ages[now + 1]
		out["goal"] = int(next["techs_needed"])
		out["next"] = str(next["name"])
		out["value"] = float(known - low) / float(int(next["techs_needed"]) - low)
	return out


func _tip() -> String:
	var own := Db.own()
	var at := age_progress()
	var t := Say.t("Research") + "\n[i knowledge] " + Say.t("{n} knowledge per minute", {n = Ui.delta(float(own["knowledge_rate"]))})
	if own.get("researching") != null:
		var d := Db.tech(str(own["researching"]))
		t += "\n" + Say.t("{tech}: {points} of {cost}", {tech = d["name"], points = int(own["research_points"]), cost = int(d["cost"])})
	var queue: Array = own["research_queue"]
	if not queue.is_empty():
		t += "\n" + Say.t("Then: {techs}", {techs = Say.many(PackedStringArray(queue.map(func(q: Variant) -> String: return Db.label("techs", str(q)))))})
	t += "\n---\n%s" % Db.label("ages", str(at["age"]))
	if int(at["goal"]) > 0:
		t += "\n" + Say.n(int(at["goal"]) - int(at["known"]), "{n} more technology until the next age: {age}", "{n} more technologies until the next age: {age}", {age = at["next"]})
	return t + "\n" + Ui.colored(Ui.keyed(Say.t("Open technologies ({panel_tech})")), Ui.MUTED)
