class_name LegacyPage
extends HBoxContainer
## The saga of our realm, chapter by chapter, and the race for the great deeds.

var _hud: Hud
var _saga: VBoxContainer
var _deeds: VBoxContainer
var _title: Label
var _era: Label
var _key := ""
var _bar: Meter
var _bars: Dictionary = {}


func _init(hud: Hud) -> void:
	_hud = hud
	size_flags_vertical = Control.SIZE_EXPAND_FILL
	add_theme_constant_override("separation", 16)
	_title = Ui.para("", "Head")
	_saga = Ui.vbox(4)
	_era = Ui.para("", "Head")
	_deeds = Ui.vbox(4)
	var narrow := Ui.screen().x < Ui.em(640.0)
	var both := Ui.vbox(4)
	for side: Array in [[_title, Say.t("Finish a chapter for prestige and gold. The next one opens at once."), _saga], [_era, Say.t("Only the first realm to do each of these is remembered for it."), _deeds]]:
		if narrow:
			# One below the other, or one of them would leave the window.
			for c: Control in [side[0], Ui.para(str(side[1])), side[2]]:
				both.add_child(c)
			continue
		var v := Ui.vbox(4, [side[0] as Control, Ui.para(str(side[1])), Ui.scroll(side[2] as Control)])
		v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		add_child(v)
	if narrow:
		add_child(Ui.scroll(both))
	refresh()


func refresh() -> void:
	var l := Life.own()
	if l.is_empty():
		return
	var key := str([l["saga"], (l["deeds"] as Array).map(func(d: Dictionary) -> Array: return [d["deed"], d["holder"], d["goal"]])])
	if key != _key:
		_key = key
		_fill(l)
	# Progress moves the bars and leaves the lists where they are.
	if _bar != null:
		var goal := float((Db.list("saga")[int(l["saga"])] as Dictionary)["goal"])
		_bar.set_value(float(l["saga_progress"]) / maxf(1.0, goal))
		_bar.caption = Say.t("{n} of {goal}", {n = Ui.num(float(l["saga_progress"])), goal = Ui.num(goal)})
	for d: Dictionary in l["deeds"]:
		var bar: Meter = _bars.get(d["deed"])
		if bar != null:
			bar.set_value(float(d["progress"]) / maxf(1.0, float(d["goal"])))
			bar.caption = "%d%%" % int(d["progress"]) if str(d["deed"]) == "round_the_world" else Say.t("{n} of {goal}", {n = Ui.num(float(d["progress"])), goal = Ui.num(float(d["goal"]))})


func _fill(l: Dictionary) -> void:
	_bar = null
	_bars.clear()
	var at := int(l["saga"])
	var chapters := Db.list("saga")
	_title.text = Say.t("Our saga, chapter {n} of {chapters}", {n = mini(at + 1, chapters.size()), chapters = chapters.size()})
	_era.text = Say.t("Great deeds, era {n}", {n = (int((Game.chronicle() as Dictionary)["era"]))})
	HudWin.clear(_saga)
	# The current one first, then what is ahead, then what is written.
	for i in range(at, mini(at + 5, chapters.size())):
		_saga.add_child(_chapter(chapters[i] as Dictionary, i == at))
	if at > 0:
		_saga.add_child(Ui.label(Say.t("Already written"), "Muted"))
	for i in range(at - 1, -1, -1):
		var c: Dictionary = chapters[i]
		var name := Ui.label(str(c["name"]), "Muted")
		name.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		var row := Ui.hbox(6, [Ui.img(Ui.icon("check"), 16), name, Ui.label("+%d" % int(c["prestige"]), "Muted"), Ui.img(Ui.icon("prestige"), 16)])
		row.mouse_filter = Control.MOUSE_FILTER_PASS
		Ui.tip(row, "%s\n%s" % [c["name"], c["desc"]])
		_saga.add_child(row)
	HudWin.clear(_deeds)
	for d: Dictionary in l["deeds"]:
		_deeds.add_child(_deed(d))


func _chapter(c: Dictionary, now: bool) -> Control:
	var name := Ui.para(str(c["name"]), "" if now else "Muted")
	var top := Ui.hbox(6, [Ui.img(Ui.icon("age/" + str(c["age"])), 16), name, Ui.label("+%d" % int(c["prestige"]), "Good" if now else "Muted"), Ui.img(Ui.icon("prestige"), 16)])
	if not now:
		Ui.tip(top, "%s\n%s" % [c["name"], c["desc"]])
		return Ui.box("CardOffPanel", top)
	_bar = Meter.new(16, "gold")
	return Ui.box("CardOnPanel", Ui.vbox(4, [top, Ui.para(str(c["desc"])), _bar]))


func _deed(d: Dictionary) -> Control:
	var def := Db.entry("deeds", str(d["deed"]))
	var taken: bool = d["holder"] != null
	var name := Ui.para(str(def["name"]), "")
	var v := Ui.vbox(2, [name])
	v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var row := Ui.hbox(8, [Ui.img(Ui.icon("deed/" + str(d["deed"])), 32), v])
	if taken:
		var who := _hud.civ(int(d["holder"]))
		var ours: bool = int(d["holder"]) == Game.my_civ()
		# translators: who has done a great deed
		v.add_child(Ui.label(Say.t("Ours!") if ours else Say.t("Done by: {realm}", {realm = who.get("name", Say.t("somebody"))}), "Good" if ours else "Muted"))
		var crest := Crest.new(32)
		crest.set_civ(str(who.get("culture", "")), int(who.get("color", 0)))
		row.add_child(crest)
	else:
		var bar := Meter.new(16, "blue")
		_bars[d["deed"]] = bar
		v.add_child(bar)
	var card := Ui.box("CardOnPanel" if taken and int(d["holder"]) == Game.my_civ() else ("CardOffPanel" if taken else "CardPanel"), row)
	Ui.tip(card, "%s\n%s\n---\n[i prestige] %s%s" % [def["name"], def["desc"], Say.t("+{n} prestige for the first", {n = int(def["prestige"])}), "" if bool(def["once"]) else "\n" + Say.t("Opens again in every era, and asks for more each time.")])
	return card
