class_name WildPage
extends HBoxContainer
## The moods of the land and the beasts in it: what is coming, how ready we are, who needs help, and who has been seen in
## the woods.
##
## Clocks run all the time. They move labels and bars; the cards themselves are only made anew when something else changes.

var _hud: Hud
var _dangers: VBoxContainer
var _danger_key := "-"
## By danger: `{clock, note, bar, buttons: [[button, cost]]}`.
var _parts: Dictionary = {}
var _calm: VBoxContainer
var _legends: VBoxContainer
var _legend_key := "-"
var _herds: Tokens
var _record: Rich


func _init(hud: Hud) -> void:
	_hud = hud
	size_flags_vertical = Control.SIZE_EXPAND_FILL
	add_theme_constant_override("separation", 14)
	_dangers = Ui.vbox(8)
	_calm = Ui.vbox(8)
	var left := Ui.vbox(6, [Ui.para(Say.t("What the land is up to"), "Head"), Ui.scroll(Ui.vbox(10, [_dangers, _calm]))])
	left.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	left.size_flags_stretch_ratio = 1.25
	add_child(left)
	_legends = Ui.vbox(6)
	_herds = Tokens.new(true)
	_herds.mouse_filter = Control.MOUSE_FILTER_PASS
	Ui.tip(_herds, _herd_tip)
	_record = Rich.new().wrap()
	var right := Ui.vbox(6, [Ui.para(Say.t("Beasts with names"), "Head"), Ui.scroll(_legends), Ui.para(Say.t("In sight just now"), "Head"), _herds, _record])
	right.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	add_child(right)
	Game.nature_updated.connect(refresh)


func refresh() -> void:
	var n := Wild.own()
	if n.get("wildness") == null:
		return
	_refresh_dangers(n["hazards"] as Array)
	_refresh_legends(n["legends"] as Array)
	var tokens: Array[Array] = []
	for b: Dictionary in Db.list("beasts"):
		var count := int((n["herds"] as Dictionary).get(str(b["id"]), 0))
		if count > 0:
			tokens.append(["beast/" + str(b["id"]), str(count), Ui.INK])
	_herds.visible = not tokens.is_empty()
	_herds.set_items(tokens)
	(_herds.get_parent().get_child(_herds.get_index() - 1) as Control).visible = _herds.visible
	var helped := int(n["helped"])
	_record.set_rich("[i prestige] " + Say.n(int(n["weathered"]), "Come through {n} of these so far.", "Come through {n} of these so far.") + "\n[i aid] " + Say.n(helped, "Sent help to neighbours {n} time.", "Sent help to neighbours {n} times."))


func _herd_tip() -> String:
	var t := Say.t("In sight just now")
	for b: Dictionary in Db.list("beasts"):
		t += "\n[i beast/%s] %s: %s" % [b["id"], b["name"], b["desc"]]
	return t


func _refresh_dangers(list: Array) -> void:
	var shape := list.map(func(h: Dictionary) -> Array:
		return [h["id"], h["stage"], h["ours"], (h["aid"] as Array).map(func(a: Dictionary) -> Array: return [a["to"], a["sent"]])])
	var season := str(Game.world().get("season", ""))
	var key := str([shape, season])
	if key != _danger_key:
		_danger_key = key
		HudWin.clear(_dangers)
		_parts.clear()
		for h: Dictionary in list:
			_dangers.add_child(_card(h))
		HudWin.clear(_calm)
		_fill_calm(list.is_empty(), season)
	for h: Dictionary in list:
		var p: Dictionary = _parts[int(h["id"])]
		var over := str(h["stage"]) == "aftermath"
		var clock: Label = p["clock"]
		if over:
			clock.text = Say.t("Over, and help is still welcome") if Wild.needy(h) != -1 else Say.t("Over")
		else:
			clock.text = Say.many([Wild.stage(h), Wild.when(h)])
		var note: Label = p["note"]
		note.visible = not (over and bool(h["ours"]))
		note.text = Wild.readiness(h) + "." if bool(h["ours"]) else Say.t("Not our trouble, strictly speaking.")
		var bar: Meter = p["bar"]
		var share := float(h["ready"]) / maxf(1.0, float(h["exposed"]))
		bar.visible = bool(h["ours"]) and int(h["exposed"]) > 0 and not over
		bar.set_value(share)
		bar.fill = "green" if share >= 0.7 else ("gold" if share >= 0.35 else "red")
		for b: Array in p["buttons"]:
			(b[0] as Button).disabled = not Game.can_afford(b[1] as Dictionary)


func _card(h: Dictionary) -> Control:
	var d := Wild.def(str(h["kind"]))
	var icon := Ui.img(Ui.icon("hazard/" + str(h["kind"])), 32)
	icon.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	var name := Ui.label("%s (%s)" % [d["name"], Wild.force(h)], "Head")
	name.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	name.clip_text = true
	var clock := Ui.label("", "Bad" if str(h["stage"]) == "raging" else "Muted")
	var show := Ui.button(Say.t("Show"), "eye", func() -> void:
		_hud.close_panels()
		_hud.view.focus_tile(h["at"] as Vector2i), "SmallButton")
	show.set_meta("nav_id", "show%d" % int(h["id"]))
	var bar := Meter.new(8, "green")
	var note := Ui.para("")
	var v := Ui.vbox(4, [Ui.hbox(8, [name, show]), clock, note, bar])
	v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	if bool(h["ours"]) and str(h["stage"]) != "aftermath":
		var advice: Array[String] = []
		for a: String in d["advice"]:
			advice.append("[i info] " + a)
		var text := Rich.new().wrap()
		text.set_rich("\n".join(advice))
		v.add_child(text)
		var helps := Ui.hbox(4)
		for b: String in d["helps"]:
			var img := Ui.img(Ui.icon("building/" + b), 32)
			Ui.tip(img, Tips.building.bind(b))
			helps.add_child(img)
		v.add_child(helps)
	var buttons: Array = []
	for a: Dictionary in h["aid"]:
		v.add_child(_aid_row(h, a, buttons))
	_parts[int(h["id"])] = {"clock": clock, "note": note, "bar": bar, "buttons": buttons}
	return Ui.box("PageInsetPanel", Ui.hbox(10, [icon, v]))


func _aid_row(h: Dictionary, a: Dictionary, buttons: Array) -> Control:
	var c := _hud.civ(int(a["to"]))
	var crest := Crest.new(24)
	if not c.is_empty():
		crest.set_civ(str(c["culture"]), int(c["color"]))
	var who := Ui.label(str(c.get("name", Say.t("A neighbour"))))
	who.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	who.clip_text = true
	var row := Ui.hbox(8, [crest, who])
	if bool(a["sent"]):
		row.add_child(Ui.label(Say.t("Help sent"), "Good"))
		return row
	var b := Ui.button(Say.t("Send help"), "aid", Wild.send.bind(h, a), "SmallButton")
	b.set_meta("nav_id", "aid%d_%d" % [int(h["id"]), int(a["to"])])
	Ui.tip(b, "%s\n%s\n---\n%s" % [Say.t("Send help"), Tips.cost_line(a["cost"] as Dictionary), Say.t("It is worth more to them than a gift, because it comes now. Others hear of it too.")])
	row.add_child(b)
	buttons.append([b, a["cost"]])
	return row


## What this time of year may bring, for those who like to be early.
func _fill_calm(quiet: bool, season: String) -> void:
	if quiet:
		_calm.add_child(Ui.para(Say.t("Quiet, for now. The river is in its bed, the woods are where they were, and nobody has smelled anything.")))
	var flow := HFlowContainer.new()
	flow.add_theme_constant_override("h_separation", 12)
	flow.add_theme_constant_override("v_separation", 4)
	for d: Dictionary in Db.list("hazards"):
		if season in (d["seasons"] as Array):
			var row := Ui.hbox(4, [Ui.img(Ui.icon("hazard/" + str(d["id"])), 32), Ui.label(str(d["name"]))])
			Ui.tip(row, Wild.kind_tip.bind(str(d["id"])))
			flow.add_child(row)
	_calm.add_child(Ui.label(Say.t("What this season can bring: {season}", {season = Db.label("seasons", season)}) if not season.is_empty() else Say.t("What may come"), "Gold"))
	_calm.add_child(flow)


func _refresh_legends(list: Array) -> void:
	var key := str(list.map(func(l: Dictionary) -> Array: return [l["legend"], l["fate"], l["seen"], l["last"], l["here"]]))
	if key == _legend_key:
		return
	_legend_key = key
	HudWin.clear(_legends)
	if list.is_empty():
		_legends.add_child(Ui.para(Say.t("There is something out there. Scouts, towers and people who get up early see it first.")))
	for l: Dictionary in list:
		_legends.add_child(_legend(l))


func _legend(l: Dictionary) -> Control:
	var d := Db.entry("legends", str(l["legend"]))
	var icon := Ui.img(Ui.icon("legend/" + str(l["legend"])), 32)
	icon.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	var name := Ui.label(str(d["name"]), "Head")
	name.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	name.clip_text = true
	var head := Ui.hbox(8, [name])
	var said := ""
	var signs := Ui.hbox(4)
	var fate := str(l["fate"])
	if fate == "wild":
		var seen := clampi(int(l["seen"]), 0, 3)
		for i in 3:
			var dot := Ui.img(Ui.icon("tracks"), 16)
			dot.modulate.a = 1.0 if i < seen else 0.25
			signs.add_child(dot)
		said = Say.sentences([Say.t("Not seen yet.") if seen == 0 else Say.n(seen, "Seen {n} time.", "Seen {n} times."), Say.t("Your people know where to find it.") if seen >= 3 else Say.t("At three it can be found.")])
	else:
		var by := int(l["by"]) if l["by"] != null else -1
		# translators: stands where the name of a realm would
		var who := Say.t("your realm") if by == Game.my_civ() else str(_hud.civ(by).get("name", Say.t("somebody")))
		said = Say.t("{fate}: {realm}", {fate = Db.label("legend_fates", fate), realm = who})
		signs.add_child(Ui.img(Ui.icon("legend_fate/" + fate), 16))
	if l["last"] != null and fate != "hunted":
		var show := Ui.button("", "eye", func() -> void:
			_hud.close_panels()
			_hud.view.focus_tile(l["last"] as Vector2i), "SmallButton")
		show.set_meta("nav_id", "legend_" + str(l["legend"]))
		Ui.tip(show, Say.t("Where it was last seen"))
		head.add_child(show)
	var last := Ui.para(said)
	last.theme_type_variation = "Gold"
	last.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	signs.add_child(last)
	var v := Ui.vbox(2, [head, Ui.para(str(d["desc"])), signs])
	v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var box := Ui.box("PageInsetPanel", Ui.hbox(10, [icon, v]))
	Ui.tip(box, Wild.legend_tip.bind(l))
	return box
