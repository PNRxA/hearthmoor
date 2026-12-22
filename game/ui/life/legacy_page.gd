class_name LegacyPage
extends HBoxContainer
## The saga of our realm, chapter by chapter, and the race for the great deeds.

var _hud: Hud
var _saga: VBoxContainer
var _deeds: VBoxContainer
var _title: Label
var _era: Label
var _key := ""


func _init(hud: Hud) -> void:
	_hud = hud
	size_flags_vertical = Control.SIZE_EXPAND_FILL
	add_theme_constant_override("separation", 16)
	_title = Ui.label("", "Head")
	_saga = Ui.vbox(4)
	_era = Ui.label("", "Head")
	_deeds = Ui.vbox(4)
	for side: Array in [[_title, "Finish a chapter for prestige and gold. The next one opens at once.", _saga], [_era, "Only the first realm to do each of these is remembered for it.", _deeds]]:
		var v := Ui.vbox(4, [side[0] as Control, Ui.para(str(side[1])), Ui.scroll(side[2] as Control)])
		v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		add_child(v)
	refresh()


func refresh() -> void:
	var l := Life.own()
	if l.is_empty():
		return
	var key := str([l["saga"], l["saga_progress"], l["deeds"]])
	if key == _key:
		return
	_key = key
	var at := int(l["saga"])
	var chapters := Db.list("saga")
	_title.text = "Our saga, chapter %d of %d" % [mini(at + 1, chapters.size()), chapters.size()]
	_era.text = "Great deeds of the %s era" % ordinal(int((Game.chronicle() as Dictionary)["era"]))
	HudWin.clear(_saga)
	# The current one first, then what is ahead, then what is written.
	for i in range(at, mini(at + 5, chapters.size())):
		_saga.add_child(_chapter(chapters[i] as Dictionary, i == at, int(l["saga_progress"])))
	if at > 0:
		_saga.add_child(Ui.label("Already written", "Muted"))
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


static func ordinal(n: int) -> String:
	return ["first", "second", "third"][n - 1] if n >= 1 and n <= 3 else "%dth" % n


func _chapter(c: Dictionary, now: bool, progress: int) -> Control:
	var name := Ui.label(str(c["name"]), "" if now else "Muted")
	name.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var top := Ui.hbox(6, [Ui.img(Ui.icon("age/" + str(c["age"])), 16), name, Ui.label("+%d" % int(c["prestige"]), "Good" if now else "Muted"), Ui.img(Ui.icon("prestige"), 16)])
	if not now:
		Ui.tip(top, "%s\n%s" % [c["name"], c["desc"]])
		return Ui.box("CardOffPanel", top)
	var bar := Meter.new(16, "gold")
	bar.set_value(float(progress) / maxf(1.0, float(c["goal"])))
	bar.caption = "%s of %s" % [Ui.num(progress), Ui.num(float(c["goal"]))]
	return Ui.box("CardOnPanel", Ui.vbox(4, [top, Ui.para(str(c["desc"])), bar]))


func _deed(d: Dictionary) -> Control:
	var def := Db.entry("deeds", str(d["deed"]))
	var taken: bool = d["holder"] != null
	var name := Ui.label(str(def["name"]))
	name.clip_text = true
	name.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var v := Ui.vbox(2, [name])
	v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var row := Ui.hbox(8, [Ui.img(Ui.icon("deed/" + str(d["deed"])), 32), v])
	var goal := maxf(1.0, float(d["goal"]))
	if taken:
		var who := _hud.civ(int(d["holder"]))
		var ours: bool = int(d["holder"]) == Game.my_civ()
		v.add_child(Ui.label("Ours!" if ours else "Done by %s" % who.get("name", "somebody"), "Good" if ours else "Muted"))
		var crest := Crest.new(32)
		crest.set_civ(str(who.get("culture", "")), int(who.get("color", 0)))
		row.add_child(crest)
	else:
		var bar := Meter.new(16, "blue")
		bar.set_value(float(d["progress"]) / goal)
		bar.caption = "%d%%" % int(d["progress"]) if str(d["deed"]) == "round_the_world" else "%s of %s" % [Ui.num(float(d["progress"])), Ui.num(goal)]
		v.add_child(bar)
	var card := Ui.box("CardOnPanel" if taken and int(d["holder"]) == Game.my_civ() else ("CardOffPanel" if taken else "CardPanel"), row)
	Ui.tip(card, "%s\n%s\n---\n[i prestige] +%d prestige for the first%s" % [def["name"], def["desc"], int(def["prestige"]),
		"" if bool(def["once"]) else "\nOpens again in every era, and asks for more each time."])
	return card
