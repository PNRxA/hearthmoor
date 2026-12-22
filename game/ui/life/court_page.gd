class_name CourtPage
extends VBoxContainer
## The governors of the realm: where they serve, how they are doing, and what they want.

var _hud: Hud
var _list: VBoxContainer
var _head: HBoxContainer
var _title: Label
var _offer: Button
var _key := ""
## The governor whose dismissal was asked for once.
var _armed := -1


func _init(hud: Hud) -> void:
	_hud = hud
	size_flags_vertical = Control.SIZE_EXPAND_FILL
	add_theme_constant_override("separation", 8)
	_title = Ui.label("", "Head")
	_title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_offer = Ui.button("", "governor", func() -> void: _hud.open_window(GovernorWin.new()))
	_offer.add_theme_constant_override("icon_max_width", 16)
	_head = Ui.hbox(8, [_title, _offer])
	add_child(_head)
	add_child(Ui.para("A governor changes what one town makes, and how the people who live there feel. There is a chair for every town, and one for somebody in waiting. They learn on the job."))
	_list = Ui.vbox(8)
	add_child(Ui.scroll(_list))


func refresh() -> void:
	var l := Life.own()
	var all: Array = l.get("governors", [])
	_title.text = "Governors, %d of %d chairs" % [all.size(), int(l.get("seats", 1))]
	var waiting := not (l.get("candidates", []) as Array).is_empty()
	_offer.visible = waiting
	if waiting:
		Ui.set_text(_offer, "Three would like to serve, %s" % Ui.ticks(float(l["candidates_ticks"])))
	# Everything that is drawn, but not how the clocks run.
	var key := str(all.map(func(g: Dictionary) -> Array:
		var p: Variant = g["plea"]
		return [g["id"], g["level"], g["town"], int(g["loyalty"]) / 4, roundi(float(g["progress"]) * 20.0), (p as Dictionary)["plea"] if p != null else "", _armed]))
	key += str(Game.my_buildings("town_center")) + str((l.get("towns", []) as Array).size())
	for g: Dictionary in all:
		if g["plea"] != null:
			key += str(Game.can_afford(Db.entry("pleas", str((g["plea"] as Dictionary)["plea"]))["cost"] as Dictionary))
	if key == _key:
		return
	_key = key
	HudWin.clear(_list)
	for g: Dictionary in all:
		_list.add_child(_card(g))
	if all.is_empty():
		var none := Ui.para("Nobody yet. Once a village has a name for itself, people turn up at the hall and offer to help. Some of them do.", "")
		none.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		_list.add_child(none)


func _card(g: Dictionary) -> Control:
	var id := int(g["id"])
	var about := Db.entry("governor_traits", str(g["trait"]))
	var kind := Ui.hbox(6, [Ui.img(Ui.icon("trait/" + str(g["trait"])), 16), Ui.label(str(about["name"]), "Gold")])
	Ui.tip(kind, "%s\n%s%s" % [about["name"], Ui.colored(str(about["desc"]), Ui.MUTED), Life.reach_tip(g)])
	var grow := Meter.new(8, "blue")
	grow.set_value(float(g["progress"]))
	grow.custom_minimum_size.x = 60
	var level := Ui.hbox(6, [Life.studs(int(g["level"]), 5), grow])
	level.mouse_filter = Control.MOUSE_FILTER_PASS
	Ui.tip(level, "Level %d of 5\nTime in office brings the next one. What a governor is good at grows with it." % int(g["level"]))
	var who := Ui.vbox(2, [Ui.label(str(g["name"]), "Head"), Ui.hbox(12, [kind, level]), Ui.para(str(g["quirk"]))])
	who.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	who.size_flags_stretch_ratio = 1.5
	var does := Rich.new().wrap()
	does.set_rich(Life.reach(g))
	does.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	# Where they serve.
	var post := OptionButton.new()
	post.focus_mode = Control.FOCUS_NONE
	post.add_item("In waiting", 0)
	var towns: Array = Life.own().get("towns", [])
	for i in towns.size():
		var t: Dictionary = towns[i]
		var name := Life.town_name(int(t["town"]))
		var other := Life.governor_of(int(t["town"]))
		if not other.is_empty() and int(other["id"]) != id:
			name += " (swap)"
		post.add_item(name, i + 1)
		if g["town"] != null and int(g["town"]) == int(t["town"]):
			post.select(i + 1)
	post.item_selected.connect(func(n: int) -> void:
		Game.command("assign_governor", {"governor": id, "town": null if n == 0 else int((towns[n - 1] as Dictionary)["town"])}))
	var mood := Meter.new(8, "green" if int(g["loyalty"]) >= 50 else ("gold" if int(g["loyalty"]) >= 25 else "red"))
	mood.set_value(float(g["loyalty"]) / 100.0)
	var heart := Ui.hbox(6, [Ui.img(Ui.icon("happiness"), 16), mood])
	heart.mouse_filter = Control.MOUSE_FILTER_PASS
	Ui.tip(heart, "Loyalty %d\nRises when you listen, falls when you do not. A governor with none left resigns." % int(g["loyalty"]))
	var go := Ui.button("Really?" if _armed == id else "Dismiss", "", func() -> void: _dismiss(id), "SmallButton")
	var duty := Ui.vbox(5, [post, heart, Ui.hbox(8, [Ui.label("%d days served" % int(g["days_served"]), "Muted"), Ui.spacer(), go])])
	duty.custom_minimum_size.x = 210
	var row := Ui.hbox(12, [Life.portrait(int(g["face"]), 96), who, does, duty])
	var v := Ui.vbox(6, [row])
	if g["plea"] != null:
		v.add_child(_plea(id, g["plea"] as Dictionary))
	return Ui.box("CardPanel", v)


func _plea(id: int, p: Dictionary) -> Control:
	var plea := Db.entry("pleas", str(p["plea"]))
	var cost: Dictionary = plea["cost"]
	var text := Ui.para("\"%s\"" % plea["desc"], "")
	text.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var price := Tokens.new(true)
	price.set_cost(cost)
	var yes := Ui.button("Grant it", "check", func() -> void: Game.command("answer_plea", {"governor": id, "grant": true}), "SmallButton")
	yes.disabled = not Game.can_afford(cost)
	var no := Ui.button("Refuse", "cross", func() -> void: Game.command("answer_plea", {"governor": id, "grant": false}), "SmallButton")
	var title := Ui.label("Asks for %s" % str(plea["name"]).to_lower(), "Amber")
	return Ui.box("PageInsetPanel", Ui.hbox(8, [Ui.img(Ui.icon("plea/" + str(p["plea"])), 16), title, text, price, yes, no]))


func _dismiss(id: int) -> void:
	if _armed == id:
		_armed = -1
		Game.command("dismiss_governor", {"governor": id})
		return
	_armed = id
	refresh()
	get_tree().create_timer(3.0).timeout.connect(func() -> void:
		if _armed == id:
			_armed = -1
			refresh())
