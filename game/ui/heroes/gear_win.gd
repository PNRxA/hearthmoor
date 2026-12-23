class_name GearWin
extends Win
## What somebody could carry in one place.

var _hero: int
var _slot: String


func _init(hero: int, slot: String) -> void:
	_hero = hero
	_slot = slot
	super(Db.label("slots", slot), Vector2(480, 440))


func build() -> void:
	var h := Heroes.hero(_hero)
	if h.is_empty():
		close.call_deferred()
		return
	var list := Ui.vbox(6)
	var has: Variant = (h["gear"] as Dictionary)[_slot]
	if has != null:
		var line := Ui.hbox(8, [Ui.img(Ui.icon("home"), 32), Ui.para(Say.t("Leave it at home: {relic}", {relic = Db.label("relics", str(has))}), "")])
		var leave := Heroes.card(line, _take.bind(str(has), null))
		leave.accessibility_name = Say.t("Leave it at home: {relic}", {relic = Db.label("relics", str(has))})
		leave.set_meta("nav_id", "leave")
		list.add_child(leave)
	for r: Dictionary in Heroes.own()["relics"]:
		var id := str(r["relic"])
		var d := Db.entry("relics", id)
		if str(d["slot"]) != _slot or id == str(has):
			continue
		var by := Heroes.hero(int(r["with"])) if str(r["place"]) == "carried" else {}
		var v := Ui.vbox(-2, [Ui.para(str(d["name"]), ""), Ui.para(str(d["gain"]), "Good")])
		if not by.is_empty():
			v.add_child(Ui.para(Say.t("{hero} has it now.", {hero = by["name"]})))
		elif str(r["place"]) == "shown":
			v.add_child(Ui.para(Say.t("It is on display now.")))
		v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		var c := Heroes.card(Ui.hbox(8, [Ui.img(Ui.icon("relic/" + id), 32), v]), _take.bind(id, _hero))
		c.disabled = not by.is_empty() and str(by["post"]) != "home"
		c.accessibility_name = str(d["name"])
		c.set_meta("nav_id", "relic " + id)
		Ui.tip(c, Heroes.relic_tip(id))
		list.add_child(c)
	if list.get_child_count() == 0:
		list.add_child(Ui.para(Say.t("There is nothing for this place at home. Expeditions sometimes find something.")))
	body.add_child(Ui.para(Say.t("What does {hero} take along?", {hero = h["name"]}), ""))
	body.add_child(Ui.scroll(list))


func _take(relic: String, hero: Variant) -> void:
	Game.command("carry_relic", {"relic": relic, "hero": hero})
	close()
