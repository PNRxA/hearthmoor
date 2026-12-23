class_name RoadsPage
extends VBoxContainer
## Expeditions under way, those of friends that we could join, and every place we know of that is worth the walk.

var _hud: Hud
var _all: VBoxContainer
var _scroll: ScrollContainer
var _key := "-"
var _clocks: Array[Array] = []


func _init(hud: Hud) -> void:
	_hud = hud
	_all = Ui.vbox(8)
	_scroll = Ui.scroll(_all)
	add_child(_scroll)


func refresh() -> void:
	var o := Heroes.own()
	var key := str([(o["trips"] as Array).map(func(t: Dictionary) -> Array: return [t["id"], t["stage"], t["step"], t["haul"], t["until"], (t["party"] as Array).size(), t["advice"]]),
		(o["invites"] as Array).map(func(i: Dictionary) -> int: return int(i["id"])), o["sites"], o["ways"], o["pieces"], o["fire"], (o["past"] as Array).size(), o["done"],
		Heroes.at_home().size()])
	if key != _key:
		_key = key
		var at := _scroll.scroll_vertical
		_fill(o)
		_scroll.set_deferred("scroll_vertical", at)
	tick()


func tick() -> void:
	for c: Array in _clocks:
		(c[0] as Label).text = str((c[2] as Callable).call(Heroes.left(c[1])))


func _fill(o: Dictionary) -> void:
	HudWin.clear(_all)
	_clocks.clear()
	for t: Dictionary in o["trips"]:
		_all.add_child(_trip(t))
	for i: Dictionary in o["invites"]:
		_all.add_child(_invite(i))
	_all.add_child(Ui.para(Say.t("Where to?"), "Head"))
	if (o["heroes"] as Array).is_empty():
		_all.add_child(Ui.para(Say.t("Nobody can go yet. An expedition needs a hero, and somebody will ask to be one before long."), "Amber"))
	elif Heroes.at_home().is_empty():
		_all.add_child(Ui.para(Say.t("All of your heroes are busy."), "Amber"))
	var cards := CardFlow.new(Ui.em(270.0), 3)
	var sites: Array = (o["sites"] as Array).duplicate()
	sites.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		return int(a["way"]) < int(b["way"]) if bool(a["spent"]) == bool(b["spent"]) else not bool(a["spent"]))
	for s: Dictionary in sites:
		if not bool(s["spent"]):
			cards.add_child(_place(s, true))
	for w: Dictionary in o["ways"]:
		cards.add_child(_place(w, false))
	_all.add_child(cards)
	if sites.all(func(s: Dictionary) -> bool: return bool(s["spent"])):
		_all.add_child(Ui.para(Say.t("You know of no old place that anybody has left alone. Scouts find them, and new ones turn up over time.")))
	_map_pieces(o)
	if not (o["past"] as Array).is_empty():
		_all.add_child(Ui.para(Say.t("Expeditions of the past"), "Head"))
		var rows := CardFlow.new(Ui.em(270.0), 3)
		var past: Array = (o["past"] as Array).duplicate()
		past.reverse()
		for p: Dictionary in past:
			rows.add_child(_past(p))
		_all.add_child(rows)


func _trip(t: Dictionary) -> Control:
	var id := int(t["id"])
	var mine: bool = int(t["civ"]) == Game.my_civ()
	var stage := str(t["stage"])
	var clock := Ui.label("", "Muted")
	_clocks.append([clock, t["until"], func(time: String) -> String: return time])
	var state := Ui.para(Heroes.stage(stage) if mine or stage != "deciding" else Say.t("Our friends are making up their minds"), "Bad" if stage == "deciding" and mine else "")
	var words := Ui.vbox(0, [Ui.para(Db.label("quests", str(t["quest"])), "Head"), Ui.hbox(8, [state, clock])])
	if not str(t["haul"]).is_empty():
		words.add_child(Ui.para(Say.t("With them: {things}", {things = t["haul"]})))
	words.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var row := HFlowContainer.new()
	row.add_theme_constant_override("h_separation", 6)
	row.add_theme_constant_override("v_separation", 4)
	row.add_child(Heroes.faces(t["party"] as Array))
	if stage == "deciding":
		row.add_child(_button(Say.t("Decide") if mine else Say.t("Advise them"), "expedition", func() -> void: _hud._road.open_scene(id), "decide %d" % id, "PrimaryButton"))
	if not (t["pages"] as Array).is_empty():
		row.add_child(_button(Say.t("The story so far"), "score", func() -> void: _read(str(t["quest"]), t["pages"] as Array, str(t["haul"])), "story %d" % id))
	if mine and stage != "returning":
		var back := _button(Say.t("Turn back"), "home", Callable(), "back %d" % id)
		back.pressed.connect(func() -> void:
			if back.has_meta("armed"):
				Game.command("recall_expedition", {"trip": id})
				return
			back.set_meta("armed", true)
			Ui.set_text(back, Say.t("Really turn back?")))
		Ui.tip(back, Say.t("Turn back\nThey bring home what they have so far. What was spent on supplies is gone."))
		row.add_child(back)
	return Ui.box("CardOnPanel", Ui.vbox(4, [Ui.hbox(8, [Ui.img(Ui.icon("quest/" + str(t["quest"])), 48), words]), row]))


static func _button(text: String, icon: String, press: Callable, nav: String, look := "SmallButton") -> Button:
	var b := Ui.button(text, icon, press, look)
	b.set_meta("nav_id", nav)
	return b


func _invite(i: Dictionary) -> Control:
	var id := int(i["id"])
	var clock := Ui.para("")
	_clocks.append([clock, i["until"], func(time: String) -> String: return Say.t("They leave in {time}.", {time = time})])
	var who := str(_hud.civ(int(i["civ"])).get("name", Say.t("A friend")))
	var words := Ui.vbox(0, [Ui.para(Db.label("quests", str(i["quest"])), "Head"), Ui.para(Say.t("{who} would be glad of company.", {who = who}), ""), clock])
	words.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var go := _button(Say.t("Join them"), "expedition", func() -> void: _hud.open_window(PlanWin.new({"quest": i["quest"], "depth": i["depth"], "join": id, "party": i["party"]})), "join %d" % id, "PrimaryButton")
	go.disabled = Heroes.at_home().is_empty()
	go.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	Ui.tip(go, Say.t("Join them\nChoose who goes along. They share what is found, and your friends decide on the way. You can tell them what you would do."))
	return Ui.box("CardOnPanel", Ui.vbox(4, [Ui.hbox(8, [Ui.img(Ui.icon("quest/" + str(i["quest"])), 48), words, go]), Heroes.faces(i["party"] as Array)]))


func _place(s: Dictionary, on_map: bool) -> Control:
	var q := Db.entry("quests", str(s["quest"]))
	var name := Ui.para(str(q["name"]), "Head")
	var far := Ui.label(Ui.ticks(float(s["way"])), "Muted")
	var v := Ui.vbox(0, [name, Ui.hbox(8, [Life.studs(int(s["depth"]), 3), Ui.img(Ui.icon("time"), 16), far])])
	v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var all := Ui.vbox(4, [Ui.hbox(8, [Ui.img(Ui.icon("quest/" + str(s["quest"])), 48), v])])
	var resting: bool = not on_map and int(s["rests_until"]) > Heroes.now()
	if resting:
		var clock := Ui.para("")
		_clocks.append([clock, s["rests_until"], func(time: String) -> String: return Say.t("The way is open again in {time}.", {time = time})])
		all.add_child(clock)
	elif not str(s["needs"]).is_empty():
		all.add_child(Ui.para(str(s["needs"]), "Bad"))
	all.add_child(Ui.spacer())
	var row := Ui.hbox(6)
	var tag := "%s %s" % [s["quest"], s.get("id", "")]
	var plan := _button(Say.t("Plan"), "expedition", func() -> void: _hud.open_window(PlanWin.new(s)), "plan " + tag)
	plan.disabled = resting or not str(s["needs"]).is_empty()
	row.add_child(plan)
	if on_map:
		var fly := _button("", "eye", func() -> void:
			_hud.close_panels()
			_hud.view.focus_tile(s["at"] as Vector2i), "fly " + tag)
		Ui.tip(fly, Say.t("Fly there"))
		row.add_child(fly)
	all.add_child(row)
	var c := Ui.box("CardOnPanel", all)
	Ui.tip(c, place_tip(s))
	return c


static func place_tip(s: Dictionary) -> String:
	var q := Db.entry("quests", str(s["quest"]))
	var names := (q["crafts"] as Array).map(func(c: String) -> String: return "[i craft/%s] %s" % [c, Db.label("crafts", c)])
	return "%s\n%s\n---\n%s\n%s" % [q["name"], Ui.colored(str(q["desc"]), Ui.MUTED), Say.sentences([Say.stop(Heroes.depth(int(s["depth"]))), Say.t("The further out, the harder it is, and the more there is to find.")]), Say.t("What counts for most there: {crafts}", {crafts = Say.many(names)})]


## The old map, the pieces of which show the way to the first fire.
func _map_pieces(o: Dictionary) -> void:
	var most := int(Heroes.rules()["pieces"])
	var row := Ui.hbox(4)
	for i in most:
		var p := Ui.img(Ui.icon("map_piece"), 32)
		p.modulate = Color.WHITE if i < int(o["pieces"]) else Color(0.25, 0.2, 0.25, 0.35)
		row.add_child(p)
	var text := Say.t("An old map was torn into {n} pieces. Remote places and the ways off the map have them. Together they show the way to the First Fire, once an age has come that can read them.", {n = int(most)})
	if int(o["pieces"]) >= most:
		text = Say.t("The old map is whole. It takes {n} heroes to look for the First Fire, one of them of level {level} or more, and an age that can read the map: {age}.", {n = int(Heroes.rules()["fire_party"]), level = int(Heroes.rules()["fire_level"]), age = Db.label("ages", str(Heroes.rules()["fire_age"]))})
	if not str(o["fire"]).is_empty():
		text = str(o["fire"])
	_all.add_child(Ui.para(Say.t("The old map"), "Head"))
	var words := Ui.para(text, "")
	_all.add_child(Ui.hbox(12, [row, words]))
	Ui.tip(row, Say.t("Pieces: {n} of {most}", {n = int(o["pieces"]), most = int(most)}))


func _past(p: Dictionary) -> Control:
	var v := Ui.vbox(-2, [Ui.para(Db.label("quests", str(p["quest"])), ""), Ui.para(Say.many([p["names"], Timeline.when(int(p["tick"]))]))])
	v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var c := Heroes.card(Ui.hbox(8, [Ui.img(Ui.icon("quest/" + str(p["quest"])), 32), v]), func() -> void: _read(str(p["quest"]), p["pages"] as Array, str(p["haul"]), bool(p["lost"])))
	c.set_meta("nav_id", "past %d" % int(p["tick"]))
	# translators: instead of a list of things
	var end := Say.t("They brought home: {things}", {things = (p["haul"] if not str(p["haul"]).is_empty() else Say.t("stories"))})
	Ui.tip(c, "%s\n%s" % [Db.label("quests", str(p["quest"])), Say.t("Nobody came home from this expedition.") if bool(p["lost"]) else end])
	return c


func _read(quest: String, pages: Array, haul: String, lost := false) -> void:
	_hud.open_window(TaleWin.new(quest, pages, haul, lost))
