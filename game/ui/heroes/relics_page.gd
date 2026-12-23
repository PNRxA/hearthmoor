class_name RelicsPage
extends HBoxContainer
## The relics we have, and what to do with each.

## How much gold one step of the price is.
const STEP := 20

static var chosen := ""

var _hud: Hud
var _title: Label
var _list: VBoxContainer
var _sheet: VBoxContainer
var _key := "-"
var _price := -1
var _armed := -1


func _init(hud: Hud) -> void:
	_hud = hud
	add_theme_constant_override("separation", 14)
	_title = Ui.label("", "Head")
	_list = Ui.vbox(6)
	var left := Ui.vbox(6, [_title, Ui.scroll(_list)])
	left.custom_minimum_size.x = 340 if Ui.screen().x >= 1000.0 else 270
	add_child(left)
	_sheet = Ui.vbox(8)
	add_child(Ui.scroll(_sheet))


func refresh() -> void:
	var o := Heroes.own()
	var all: Array = o["relics"]
	if Heroes.find("relics", "relic", chosen).is_empty():
		chosen = str((all[0] as Dictionary)["relic"]) if not all.is_empty() else ""
	var realms := _realms().map(func(c: Dictionary) -> Array: return [c["id"], c["name"]])
	var band: Array = (o["heroes"] as Array).map(func(h: Dictionary) -> Array: return [h["id"], h["post"], h["face"], h["gear"]])
	var key := str([all, chosen, o["shelves"], realms, band, _armed])
	if key == _key:
		return
	_key = key
	_title.text = Say.t("Relics: {n} of {all}", {n = all.size(), all = Db.list("relics").size()})
	HudWin.clear(_list)
	for r: Dictionary in all:
		_list.add_child(_row(r))
	if all.size() < Db.list("relics").size():
		_list.add_child(Ui.para(Say.t("There is only one of each. The others are lost somewhere in the world, or in somebody else's hands.")))
	_show(Heroes.find("relics", "relic", chosen))


func tick() -> void:
	pass


func _realms() -> Array:
	return (Game.civs() as Array).filter(func(c: Dictionary) -> bool:
		return int(c["id"]) != Game.my_civ() and bool(c["met"]) and str(c["ruler"]) != "fallen" and str(c["relation"]) != "war")


static func _where(r: Dictionary) -> String:
	match str(r["place"]):
		"carried":
			# translators: stands where a name would
			return Say.t("Carried by: {hero}", {hero = Heroes.hero(int(r["with"])).get("name", Say.t("somebody"))})
		"shown":
			return Say.t("On display: {building}", {building = _building(int(r["with"]))})
	return Say.t("In the store room")


## A building by name, and by town where that says more.
static func _building(id: int) -> String:
	var b: Dictionary = Game.building(id)
	if b.is_empty():
		return "somewhere"
	var name: Variant = b.get("name")
	return Say.many([Db.label("buildings", str(b["kind"])), name]) if name != null else Db.label("buildings", str(b["kind"]))


func _row(r: Dictionary) -> Control:
	var id := str(r["relic"])
	var v := Ui.vbox(-2, [Ui.para(Db.label("relics", id), "Label"), Ui.para(_where(r), "Muted")])
	v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	v.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var b := Heroes.card(Ui.hbox(8, [Ui.img(Ui.icon("relic/" + id), 32), v]), func() -> void:
		chosen = id
		_armed = -1
		refresh())
	b.toggle_mode = true
	b.set_pressed_no_signal(id == chosen)
	b.set_meta("nav_id", "relic " + id)
	Ui.tip(b, Heroes.relic_tip(id))
	return b


func _show(r: Dictionary) -> void:
	HudWin.clear(_sheet)
	if r.is_empty():
		_sheet.add_child(Heroes.vignette("table_still_laid"))
		_sheet.add_child(Ui.para(Say.t("Nothing on the shelf yet"), "Head"))
		_sheet.add_child(Ui.para(Say.t("Expeditions sometimes bring home something old. A hero can carry it, a building can show it, and another realm may want it."), ""))
		return
	var id := str(r["relic"])
	var d := Db.entry("relics", id)
	var about := Ui.vbox(4, [Ui.para(str(d["name"]), "Head"), Ui.para(str(d["desc"]), ""), Ui.para(Say.t("How a hero has it: {place}", {place = Db.label("slots", str(d["slot"]))}))])
	about.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_sheet.add_child(Ui.hbox(12, [Ui.box("PageInsetPanel", Ui.img(Ui.icon("relic/" + id), 64)), about]))
	var does := Rich.new().wrap()
	does.set_rich("%s  %s\n%s  %s" % [Ui.colored(Say.t("Carried by a hero"), Ui.INK_MUTED), Ui.colored(str(d["gain"]), Ui.INK_GOOD), Ui.colored(Say.t("On display"), Ui.INK_MUTED), Ui.colored(Say.many(PackedStringArray(d["shown"] as Array)), Ui.INK_GOOD)])
	_sheet.add_child(does)
	if str(r["place"]) == "shown" and not bool(r["works"]):
		_sheet.add_child(Ui.para(Say.t("It does nothing for the realm at the moment. Only the first {n} relics on display do.", {n = int(Heroes.rules()["shelf"])}), "Bad"))
	var by := Heroes.hero(int(r["with"])) if str(r["place"]) == "carried" else {}
	if not by.is_empty() and str(by["post"]) != "home":
		_sheet.add_child(Ui.para(Say.t("It can be put somewhere else once {hero} is at home.", {hero = by["name"]})))
		return
	_places(r, id, str(d["slot"]))
	_deals(id)


func _places(r: Dictionary, id: String, slot: String) -> void:
	_sheet.add_child(Ui.para(Say.t("Where should it be?"), "Head"))
	var flow := HFlowContainer.new()
	flow.add_theme_constant_override("h_separation", 6)
	flow.add_theme_constant_override("v_separation", 6)
	if str(r["place"]) != "stored":
		var b := Ui.button(Say.t("Store room"), "home", func() -> void: Game.command("carry_relic", {"relic": id, "hero": null}))
		Ui.tip(b, Say.t("Into the store room\nSafe, and of no use to anybody."))
		flow.add_child(b)
	for h in Heroes.at_home():
		if str(r["place"]) == "carried" and int(r["with"]) == int(h["id"]):
			continue
		var old: Variant = (h["gear"] as Dictionary)[slot]
		var b := Ui.button(str(h["name"]), "", func() -> void: Game.command("carry_relic", {"relic": id, "hero": int(h["id"])}))
		b.icon = Folk.head(int(h["face"]))
		b.add_theme_constant_override("icon_max_width", 24)
		b.set_meta("nav_id", "to hero %d" % int(h["id"]))
		Ui.tip(b, Say.t("{hero} carries it", {hero = h["name"]}) + ("\n" + Say.t("In place of: {relic}", {relic = Db.label("relics", str(old))}) if old != null else ""))
		flow.add_child(b)
	var shelves: Array = Heroes.own()["shelves"]
	var seen: Array[String] = []
	for at: int in shelves:
		# Any library is as good as the next one.
		if str(r["place"]) == "shown" and int(r["with"]) == at or Game.building(at).is_empty() or _building(at) in seen:
			continue
		seen.append(_building(at))
		var b := Ui.button(_building(at), "building/" + str(Game.building(at)["kind"]), func() -> void: Game.command("show_relic", {"relic": id, "building": at}))
		b.add_theme_constant_override("icon_max_width", 24)
		b.set_meta("nav_id", "to building %d" % at)
		Ui.tip(b, Say.t("Put it on display here\nThe first {n} relics on display help the realm. If the building is lost, so is the relic.", {n = int(Heroes.rules()["shelf"])}))
		flow.add_child(b)
	_sheet.add_child(flow)
	if shelves.is_empty():
		_sheet.add_child(Ui.para(Say.t("Every shelf is taken. Town Halls show two relics. Libraries, universities, temples, theatres, shrines, monuments and wonders show one.")))


## To another realm, for gold or for nothing.
func _deals(id: String) -> void:
	var all := _realms()
	if all.is_empty():
		return
	if _price < 0:
		_price = int(Heroes.rules()["worth"])
	_sheet.add_child(Ui.para(Say.t("Let another realm have it"), "Head"))
	var step := Stepper.new(Ui.em(76.0))
	var say := func() -> void: step.set_text(Say.t("{n} gold", {n = int(_price)}) if _price > 0 else Say.t("A gift"))
	step.stepped.connect(func(dir: int) -> void:
		_price = clampi(_price + dir * STEP, 0, 2000)
		say.call())
	step.minus.accessibility_name = Say.t("Ask for less")
	step.plus.accessibility_name = Say.t("Ask for more")
	say.call()
	_sheet.add_child(Ui.hbox(8, [Ui.label(Say.t("In return for"), "Muted"), step]))
	var flow := HFlowContainer.new()
	flow.add_theme_constant_override("h_separation", 6)
	flow.add_theme_constant_override("v_separation", 6)
	for c: Dictionary in all:
		var to := int(c["id"])
		var b := Ui.button(Say.t("Really give it away?") if _armed == to else str(c["name"]), "", _hand.bind(id, to))
		b.icon = Ui.crest(str(c["culture"]), int(c["color"]))
		b.add_theme_constant_override("icon_max_width", 24)
		b.set_meta("nav_id", "to realm %d" % to)
		Ui.tip(b, Ui.plain(str(c["name"])) + "\n" + Say.t("Ask them to buy it for this price. For no gold at all it is a present, and they will think better of you."))
		flow.add_child(b)
	_sheet.add_child(flow)


func _hand(id: String, to: int) -> void:
	if _price > 0:
		Game.command("propose", {"to": to, "deal": {"type": "relic", "relic": id, "gold": _price}})
		_hud.toast(Say.t("Your envoy is on the way"), false)
	elif _armed == to:
		_armed = -1
		Game.command("give_relic", {"relic": id, "to": to})
	else:
		_armed = to
		refresh()
