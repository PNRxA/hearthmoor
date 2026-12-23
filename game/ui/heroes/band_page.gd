class_name BandPage
extends HBoxContainer
## Who takes to the road for us, and one of them in detail.

static var chosen := -1

var _hud: Hud
var _title: Label
var _list: VBoxContainer
var _sheet: VBoxContainer
var _scroll: ScrollContainer
var _list_key := "-"
var _key := "-"
## Labels that count down: `[label, until, a function from the time left to the text]`.
var _clocks: Array[Array] = []
var _sheet_clocks: Array[Array] = []
var _hire: Button
var _armed := false


func _init(hud: Hud) -> void:
	_hud = hud
	add_theme_constant_override("separation", 14)
	_title = Ui.label("", "Head")
	_list = Ui.vbox(6)
	var left := Ui.vbox(6, [_title, Ui.scroll(_list)])
	left.custom_minimum_size.x = 340 if Ui.screen().x >= 1000.0 else 270
	add_child(left)
	_sheet = Ui.vbox(8)
	_scroll = Ui.scroll(_sheet)
	add_child(_scroll)


func refresh() -> void:
	var o := Heroes.own()
	var all: Array = o["heroes"]
	if Heroes.hero(chosen).is_empty():
		chosen = int((all[0] as Dictionary)["id"]) if not all.is_empty() else -1
	_title.text = Say.t("Heroes: {n} of {most}", {n = all.size(), most = int(o["most"])})
	var key := str([all.map(func(h: Dictionary) -> Array: return [h["id"], h["name"], h["level"], h["post"], h["face"], Heroes.hurt(h), (h["offer"] as Array).is_empty()]),
		(o["asking"] as Dictionary)["name"] if o["asking"] != null else "", chosen, o["most"]])
	if key != _list_key:
		_list_key = key
		_fill_list(o)
	var h := Heroes.hero(chosen)
	var store := (o["relics"] as Array).map(func(r: Dictionary) -> Array: return [r["relic"], r["place"], r["with"]])
	key = str([h.get("id"), h.get("xp"), h.get("knacks"), h.get("offer"), h.get("gear"), h.get("post"), h.get("hurt_until"), h.get("age"), h.get("trips"), store, _armed, all.size()])
	if key != _key:
		_key = key
		var at := _scroll.scroll_vertical
		_fill_sheet(h)
		_scroll.set_deferred("scroll_vertical", at)
	tick()


func tick() -> void:
	for c: Array in _clocks + _sheet_clocks:
		(c[0] as Label).text = str((c[2] as Callable).call(Heroes.left(c[1])))
	if _hire != null and is_instance_valid(_hire) and Heroes.own()["asking"] != null:
		_hire.disabled = not Game.can_afford({"gold": float((Heroes.own()["asking"] as Dictionary)["fee"])})


func _fill_list(o: Dictionary) -> void:
	HudWin.clear(_list)
	_clocks.clear()
	_hire = null
	if o["asking"] != null:
		_list.add_child(_asking(o["asking"] as Dictionary))
	for h: Dictionary in o["heroes"]:
		_list.add_child(_row(h))
	var free := int(o["most"]) - (o["heroes"] as Array).size()
	if free > 0 and o["asking"] == null:
		_list.add_child(Ui.para(Say.t("Somebody will ask to take to the road before long, once at least ten people live here.")))
	elif free <= 0:
		_list.add_child(Ui.para(Say.t("There is room for more in a later age, up to four.")  if int(o["most"]) < 4 else Say.t("Four is as many as any realm can keep an eye on.")))


func _asking(a: Dictionary) -> Control:
	var name := Ui.para(str(a["name"]), "Head")
	var what := Ui.para(Say.many([Db.label("callings", str(a["calling"])), Folk.aged(int(a["age"]))]), "Amber")
	var top := Ui.vbox(0, [name, what])
	top.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var clock := Ui.para("")
	_clocks.append([clock, a["until"], func(time: String) -> String: return Say.t("Waits for an answer for another {time}.", {time = time})])
	_hire = Ui.button(Say.t("Welcome, {n} gold", {n = int(a["fee"])}), "check", func() -> void: Game.command("hire_hero", {}), "SmallButton")
	Ui.tip(_hire, Say.t("Take them on\nFor {n} gold, once. They keep their home here, and cost nothing after that.", {n = int(a["fee"])}))
	var no := Ui.button(Say.t("Not now"), "cross", func() -> void: Game.command("turn_away_hero", {}), "SmallButton")
	Ui.tip(no, Say.t("Send them away\nSomebody else will ask in a while."))
	var row := HFlowContainer.new()
	row.add_theme_constant_override("h_separation", 6)
	row.add_theme_constant_override("v_separation", 4)
	row.add_child(_hire)
	row.add_child(no)
	var v := Ui.vbox(4, [Ui.hbox(8, [Folk.portrait(int(a["face"]), 64.0), top]), Ui.para(str(a["story"]), ""), Heroes.crafts(Db.entry("callings", str(a["calling"]))["crafts"] as Dictionary), clock, row])
	return Ui.box("CardOnPanel", v)


func _row(h: Dictionary) -> Control:
	var id := int(h["id"])
	var what := Ui.para(Db.label("callings", str(h["calling"])), "Amber")
	what.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var studs := Life.studs(int(h["level"]), int(Heroes.rules()["levels"]))
	# With large letters on a small screen, a calling needs a line for itself.
	var rank: BoxContainer = Ui.hbox(6, [what, studs]) if Ui.screen().x >= Ui.em(700.0) else Ui.vbox(0, [what, studs])
	var v := Ui.vbox(-2, [Ui.para(str(h["name"]), "Label"), rank,
		Ui.para(Heroes.state(h), "Bad" if Heroes.hurt(h) else "Muted")])
	v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	v.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var line := Ui.hbox(8, [Ui.img(Folk.head(int(h["face"])), 48), v])
	if not (h["offer"] as Array).is_empty():
		line.add_child(Ui.img(Ui.icon("star"), 16))
	var b := Heroes.card(line, func() -> void:
		chosen = id
		_armed = false
		refresh())
	b.toggle_mode = true
	b.set_pressed_no_signal(id == chosen)
	b.set_meta("nav_id", "hero %d" % id)
	Ui.tip(b, "%s\n%s\n%s%s" % [h["name"], Heroes.rank(h), Heroes.state(h), "" if (h["offer"] as Array).is_empty() else "\n" + Say.t("Has a new knack to choose.")])
	return b


func _fill_sheet(h: Dictionary) -> void:
	HudWin.clear(_sheet)
	_sheet_clocks.clear()
	if h.is_empty():
		_sheet.add_child(Heroes.vignette("other_lanterns"))
		_sheet.add_child(Ui.para(Say.t("Some people cannot stay at home"), "Head"))
		_sheet.add_child(Ui.para(Say.t("Now and then somebody of your realm, or somebody met on the road, asks to be a hero. They can go on expeditions to old places in the wild, lead a squad, and carry the relics they find."), ""))
		return
	var calling := Db.entry("callings", str(h["calling"]))
	var xp := Meter.new(16, "gold")
	var most := int(h["next"]) == 0
	xp.caption = Say.t("Nothing left to learn") if most else Say.t("{n} of {next} to level {level}", {n = int(h["xp"]), next = int(h["next"]), level = int(h["level"]) + 1})
	xp.set_value(1.0 if most else (float(h["xp"]) - float(h["before"])) / maxf(1.0, float(h["next"]) - float(h["before"])))
	var trips := int(h["trips"])
	var been := Say.t("No expedition yet") if trips == 0 else Say.n(trips, "{n} expedition so far", "{n} expeditions so far")
	var facts := Ui.para(Say.many([Heroes.rank(h), Folk.aged(int(h["age"]))]), "Amber")
	Ui.tip(facts, "%s\n%s\n---\n%s" % [calling["name"], Ui.colored(str(calling["desc"]), Ui.MUTED), Say.t("Heroes retire at the age of {n}, and go on living in town.", {n = int(Heroes.rules()["retires"])})])
	var about := Ui.vbox(4, [Ui.para(str(h["name"]), "Head"), facts, Ui.para(been), xp, Heroes.crafts(h["crafts"] as Dictionary)])
	about.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_sheet.add_child(Ui.hbox(12, [Folk.portrait(int(h["face"])), about]))
	_sheet.add_child(Ui.para(str(h["story"]), ""))
	if Heroes.hurt(h):
		var clock := Ui.para("", "Bad")
		_sheet_clocks.append([clock, h["hurt_until"], func(time: String) -> String: return Say.t("Hurt, and back on their feet in {time}.", {time = time})])
		_sheet.add_child(clock)
	_orders(h)
	_knacks(h, calling)
	_gear(h)


func _orders(h: Dictionary) -> void:
	var id := int(h["id"])
	var post := str(h["post"])
	var row := HFlowContainer.new()
	row.add_theme_constant_override("h_separation", 6)
	row.add_theme_constant_override("v_separation", 6)
	if post == "away":
		var see := Ui.button(Say.t("On an expedition"), "expedition", func() -> void: _hud.open_heroes("roads"))
		Ui.tip(see, Say.t("See how they are doing"))
		row.add_child(see)
	elif post == "leading":
		var fly := Ui.button(Say.t("Fly there"), "eye", func() -> void: _fly(h))
		row.add_child(fly)
		var home := Ui.button(Say.t("Hand over the squad"), "home", func() -> void: Game.command("lead_squad", {"hero": id, "unit": null}))
		Ui.tip(home, Say.t("Hand over the squad\nThe squad stays where it is, and goes on without a hero."))
		row.add_child(home)
	else:
		var go := Ui.button(Say.t("Go somewhere"), "expedition", func() -> void: _hud.open_heroes("roads"), "PrimaryButton")
		Ui.tip(go, Say.t("Go somewhere\nChoose a place for an expedition."))
		row.add_child(go)
		var lead := Ui.button(Say.t("Lead a squad"), "captain_star", _lead.bind(id))
		lead.disabled = Heroes.hurt(h)
		Ui.tip(lead, Say.t("Lead a squad\nTheir squad fights a little better, and they learn from every fight. If it is beaten, they are hurt, or worse."))
		row.add_child(lead)
		var end := Ui.button(Say.t("Really retire?") if _armed else Say.t("Retire"), "cross", _retire.bind(id))
		end.set_meta("nav_id", "retire")
		Ui.tip(end, Say.t("Retire\nThey go back to an ordinary life in town, and leave their relics with you. It cannot be undone."))
		row.add_child(end)
	_sheet.add_child(row)


func _fly(h: Dictionary) -> void:
	var u: Dictionary = Game.unit(int(h["with"]))
	if not u.is_empty():
		_hud.close_panels()
		_hud.view.focus_tile(Vector2i(u["pos"] as Vector2))


func _lead(id: int) -> void:
	_hud.close_panels()
	_hud.pick_target("lead", "[i captain_star] " + Say.t("<<Click|Pick>> one of your squads, on your own land."), func(_tile: Vector2i, unit: int, _b: int) -> void:
		if unit < 0:
			_hud.toast(Say.t("There is no squad here"))
			return
		Game.command("lead_squad", {"hero": id, "unit": unit}))


func _retire(id: int) -> void:
	if _armed:
		_armed = false
		Game.command("retire_hero", {"hero": id})
		return
	_armed = true
	refresh()
	get_tree().create_timer(4.0).timeout.connect(func() -> void:
		_armed = false
		if is_inside_tree() and is_visible_in_tree():
			refresh())


## What they know, and the two they may choose from after a new level.
func _knacks(h: Dictionary, calling: Dictionary) -> void:
	var offer: Array = h["offer"]
	if not offer.is_empty():
		_sheet.add_child(Ui.para(Say.t("Choose a new knack"), "Head"))
		var two := CardFlow.new(Ui.em(190.0), 2)
		for i in offer.size():
			two.add_child(_knack(str(offer[i]), true, func() -> void: Game.command("learn_knack", {"hero": int(h["id"]), "second": i == 1})))
		_sheet.add_child(two)
	var known: Array = h["knacks"]
	_sheet.add_child(Ui.para(Say.t("Knacks"), "Head"))
	var row := CardFlow.new(Ui.em(190.0), 2)
	for id: String in known:
		row.add_child(_knack(id, false))
	if not known.is_empty():
		_sheet.add_child(row)
	var next := known.size() + (1 if not offer.is_empty() else 0)
	var rungs: Array = calling["knacks"]
	if next < rungs.size():
		var pair: Array = rungs[next]
		_sheet.add_child(Ui.para(Say.t("At level {n} they choose one of these: {one} or {other}.", {n = int(next + 2), one = Db.label("knacks", str(pair[0])), other = Db.label("knacks", str(pair[1]))})))


func _knack(id: String, choose: bool, press := Callable()) -> Control:
	var k := Db.entry("knacks", id)
	var v := Ui.vbox(-2, [Ui.para(str(k["name"]), ""), Ui.para(str(k["gain"]), "Good")])
	v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	v.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var line := Ui.hbox(8, [Ui.img(Ui.icon("knack/" + id), 32), v])
	var c: Control = Heroes.card(line, press) if choose else Ui.box("PageInsetPanel", line)
	c.set_meta("nav_id", "knack " + id)
	Ui.tip(c, Heroes.knack_tip(id))
	return c


func _gear(h: Dictionary) -> void:
	_sheet.add_child(Ui.para(Say.t("What they carry"), "Head"))
	var home := str(h["post"]) == "home"
	var gear: Dictionary = h["gear"]
	var row := CardFlow.new(Ui.em(150.0), 3)
	for s: Dictionary in Db.list("slots"):
		var slot := str(s["id"])
		var has: Variant = gear[slot]
		var name := Ui.para(Db.label("relics", str(has)) if has != null else Say.t("Nothing"), "" if has != null else "Muted")
		var v := Ui.vbox(-2, [Ui.para(str(s["name"])), name])
		v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		var line := Ui.hbox(8, [Ui.img(Ui.icon("relic/" + str(has) if has != null else "slot/" + slot), 32), v])
		var c := Heroes.card(line, func() -> void: _pick(h, slot))
		c.disabled = not home
		c.set_meta("nav_id", "slot " + slot)
		Ui.tip(c, (Heroes.relic_tip(str(has)) if has != null else str(s["name"]) + "\n" + Say.t("Nothing in this place yet.")) + ("\n---\n" + Ui.colored(Say.t("<<Click|Press>> to change it."), Ui.MUTED) if home else ""))
		row.add_child(c)
	_sheet.add_child(row)
	if not home:
		_sheet.add_child(Ui.para(Say.t("Relics can only change hands at home.")))


func _pick(h: Dictionary, slot: String) -> void:
	_hud.open_window(GearWin.new(int(h["id"]), slot))
