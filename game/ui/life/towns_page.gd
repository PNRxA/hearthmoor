class_name TownsPage
extends VBoxContainer
## One town at a time: what it is known for, its hall, and works for the common good.
##
## Stock, renown and work change all the time. They only ever change what is on the cards, never the cards themselves:
## a card that is replaced under the mouse swallows the click.

## The town looked at last, across openings of the window.
static var chosen := -1

var _hud: Hud
var _towns: HFlowContainer
var _sheet: HBoxContainer
var _key := ""
## `{button, tokens, cost, locked, id}` for each project and focus on show.
var _projects: Array[Dictionary] = []
var _focuses: Array[Dictionary] = []
var _standing: VBoxContainer
var _standing_key := ""
var _renown: Meter
var _busy: HBoxContainer
var _work: Meter
var _up: Button
var _up_price: Tokens
var _lists: Array[ScrollContainer] = []
## The focus that was clicked once, and has to be clicked again because the old name would be lost.
var _armed := ""


func _init(hud: Hud) -> void:
	_hud = hud
	size_flags_vertical = Control.SIZE_EXPAND_FILL
	add_theme_constant_override("separation", 8)
	_towns = HFlowContainer.new()
	_towns.add_theme_constant_override("h_separation", 6)
	_towns.add_theme_constant_override("v_separation", 4)
	add_child(_towns)
	_sheet = Ui.hbox(12)
	_sheet.size_flags_vertical = Control.SIZE_EXPAND_FILL
	add_child(_sheet)


func _town() -> Dictionary:
	return Life.town(chosen)


func refresh() -> void:
	var all: Array = Life.own().get("towns", [])
	if all.is_empty():
		return
	var t := _town()
	if t.is_empty():
		t = all[0]
		chosen = int(t["town"])
	# Only what changes which cards there are.
	var key := str([chosen, t["focus"], t["hall"], t["done"], Life.hall_refusal(Life.hall(int(t["hall"]) + 1)), Life.governor_of(chosen).get("id"),
		all.map(func(o: Dictionary) -> Array: return [Life.town_name(int(o["town"])), o["focus"]])])
	if key != _key:
		_key = key
		_fill(all, t)
	_dress(t)


## Brings everything that moves up to date.
func _dress(t: Dictionary) -> void:
	var busy: Variant = t["work"]
	_busy.visible = busy != null
	if busy != null:
		_work.set_value(float((busy as Dictionary)["progress"]))
		_work.caption = Say.t("Under way: {what}", {what = Life.work_name(str((busy as Dictionary)["id"]), chosen)})
	for p in _projects:
		(p["button"] as Button).disabled = bool(p["locked"]) or busy != null or not Game.can_afford(p["cost"] as Dictionary)
		(p["tokens"] as Tokens).set_cost(p["cost"] as Dictionary, not bool(p["locked"]))
	if _up != null:
		var next := Life.hall(int(t["hall"]) + 1)
		_up.disabled = busy != null or not Life.hall_refusal(next).is_empty() or not Game.can_afford(next["cost"] as Dictionary)
		_up_price.set_cost(next["cost"] as Dictionary)
	var known: bool = t["focus"] != null
	for f in _focuses:
		var on: bool = known and str(t["focus"]) == str(f["id"])
		(f["button"] as Button).disabled = known and not on and not Game.can_afford({"gold": float(t["change_fee"])})
		(f["name"] as Label).text = Say.t("Really?") if _armed == str(f["id"]) else str(f["title"])
	if known:
		_stand(t)


func _fill(all: Array, t: Dictionary) -> void:
	var at: Array = _lists.map(func(s: ScrollContainer) -> int: return s.scroll_vertical)
	HudWin.clear(_towns)
	for o: Dictionary in all:
		var id := int(o["town"])
		var b := Ui.button(Life.town_name(id), "focus/" + str(o["focus"]) if o["focus"] != null else "town", func() -> void:
			chosen = id
			_armed = ""
			_lists.clear()
			_key = ""
			refresh(), "CardButton")
		b.toggle_mode = true
		b.set_pressed_no_signal(id == chosen)
		b.add_theme_constant_override("icon_max_width", 16)
		_towns.add_child(b)
	HudWin.clear(_sheet)
	_lists.clear()
	_projects.clear()
	_focuses.clear()
	_standing_key = ""
	_up = null
	var left := Ui.vbox(6)
	left.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	left.size_flags_stretch_ratio = 1.16
	_known_for(left, t)
	_sheet.add_child(left)
	var right := Ui.vbox(6)
	right.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	right.size_flags_stretch_ratio = 1.04
	_hall(right, t)
	_works(right, t)
	_sheet.add_child(right)
	for i in mini(at.size(), _lists.size()):
		_return_to(_lists[i], int(at[i]))


## Scrolls a new list to where the old one was, once it knows how long it is.
static func _return_to(list: ScrollContainer, y: int) -> void:
	if y > 0:
		list.get_v_scroll_bar().changed.connect(func() -> void: list.scroll_vertical = y, CONNECT_ONE_SHOT)


## Makes a card as high as what is on it, however its text wraps.
static func _grow(card: Button, content: Control) -> void:
	var fit := func() -> void: card.custom_minimum_size.y = content.get_combined_minimum_size().y + 16.0
	content.minimum_size_changed.connect(fit)
	fit.call()


## What a screen reader calls a card: its heading, and then the rest of it. The tooltip only says so once it is shown.
static func _name(card: Button, title: String, about: String) -> void:
	card.accessibility_name = title
	card.accessibility_description = Ui.spoken(about)


func _known_for(box: VBoxContainer, t: Dictionary) -> void:
	var none: bool = t["focus"] == null
	box.add_child(Ui.para(Say.t("What shall it be known for?") if none else Say.t("Known for"), "Head"))
	_standing = Ui.vbox(0)
	var page := Ui.vbox(6, [_standing])
	if none:
		page.add_child(Ui.para(Say.t("A town that puts its heart into one thing becomes good at it. The more buildings fit, the faster its name spreads and the higher it can rise. The first choice is free.")))
	var grid := CardFlow.new(Ui.em(170.0), 2)
	for f: Dictionary in Db.list("focuses"):
		var id := str(f["id"])
		var on: bool = not none and str(t["focus"]) == id
		var b := Ui.button("", "", _pick_focus.bind(id), "CardButton")
		b.toggle_mode = true
		b.set_pressed_no_signal(on)
		b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		var first: Dictionary = (f["ranks"] as Array)[0]
		# One line says enough here; the tooltip has the rest.
		var does := Rich.new().wrap()
		does.set_rich(Life.effects((first["local"] as Array) + (first["realm"] as Array)).get_slice("\n", 0))
		var name := Ui.para(str(f["name"]), "")
		var v := Ui.vbox(0, [name, does])
		v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		var h := Ui.hbox(8, [Ui.img(Ui.icon("focus/" + id), 32), v])
		h.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 8)
		b.add_child(h)
		_grow(b, h)
		_name(b, str(f["name"]), Life.effects((first["local"] as Array) + (first["realm"] as Array)))
		Ui.tip(b, _focus_tip.bind(f))
		grid.add_child(b)
		_focuses.append({"button": b, "name": name, "id": id, "title": f["name"]})
	page.add_child(grid)
	var list := Ui.scroll(page)
	_lists.append(list)
	box.add_child(list)


func _pick_focus(id: String) -> void:
	var t := _town()
	var known: bool = t["focus"] != null
	for f in _focuses:
		(f["button"] as Button).set_pressed_no_signal(known and str(t["focus"]) == str(f["id"]))
	if known and str(t["focus"]) == id:
		return
	if known and (int(t["rank"]) > 0 or float(t["renown"]) >= 1.0) and _armed != id:
		_armed = id
		_dress(t)
		get_tree().create_timer(3.0).timeout.connect(func() -> void:
			if _armed == id:
				_armed = ""
				_dress(_town()))
		return
	_armed = ""
	Game.command("set_focus", {"town": chosen, "focus": id})
	_dress(t)


func _focus_tip(f: Dictionary) -> String:
	var t := _town()
	var tip := "%s\n%s\n---\n%s\n---\n%s\n%s" % [f["name"], Ui.colored(str(f["desc"]), Ui.MUTED), Say.t("What counts: {buildings}", {buildings = f["wants"]}), Say.t("At rank {n}", {n = 5}), _at_rank(f, 5)]
	if t.get("focus") != null and str(t["focus"]) != str(f["id"]):
		tip += "\n---\n" + Say.t("Changing a town's mind costs [i resource/gold] {n} and all its renown.", {n = int(t["change_fee"])})
	return tip


static func _at_rank(f: Dictionary, rank: int) -> String:
	var r: Dictionary = (f["ranks"] as Array)[rank - 1]
	return Life.effects((r["local"] as Array) + (r["realm"] as Array), false)


## How far the town's name has spread. Holds nothing to click, so it may be redone at any time.
func _stand(t: Dictionary) -> void:
	var key := str([t["rank"], t["weight"], t["needed"]])
	if key != _standing_key:
		_standing_key = key
		HudWin.clear(_standing)
		_renown = null
		_standing.add_child(_standing_box(t))
	if _renown != null:
		_renown.set_value(float(t["progress"]))


func _standing_box(t: Dictionary) -> Control:
	var f := Db.entry("focuses", str(t["focus"]))
	var rank := int(t["rank"])
	var v := Ui.vbox(4, [Ui.hbox(8, [Ui.img(Ui.icon("focus/" + str(t["focus"])), 32), Ui.label(str(f["name"]), "Gold"), Life.studs(rank, 5)])])
	if rank > 0:
		var now: Dictionary = (f["ranks"] as Array)[rank - 1]
		var does := Rich.new().wrap()
		does.set_rich("  ".join(Life.effects((now["local"] as Array) + (now["realm"] as Array)).split("\n")))
		v.add_child(does)
	if rank < 5:
		_renown = Meter.new(16, "violet")
		_renown.caption = Say.t("On the way to rank {n}", {n = int((rank + 1))})
		v.add_child(_renown)
		var have := int(t["weight"])
		var need := int(t["needed"])
		v.add_child(Ui.para(Say.t("Points in fitting buildings: {have} of the {need} that rank {rank} needs. What counts: {buildings}", {have = int(have), need = int(need), rank = int(rank + 1), buildings = f["wants"]}), "Muted" if have >= need else "Bad"))
	return Ui.box("PageInsetPanel", v)


func _hall(box: VBoxContainer, t: Dictionary) -> void:
	var level := int(t["hall"])
	var town := int(t["town"])
	var next := Life.hall(level + 1)
	var title := Ui.para(str(Life.hall(level)["name"]), "Head")
	var gov := Life.governor_of(town)
	var who := Ui.button(str(gov["name"]) if not gov.is_empty() else Say.t("No governor"), "governor", func() -> void: _hud.open_realm("court"), "SmallButton")
	box.add_child(Ui.hbox(8, [title, who]))
	_work = Meter.new(16, "gold")
	var stop := Ui.button("", "close", func() -> void: Game.command("cancel_project", {"town": town}), "SmallButton")
	Ui.tip(stop, Say.t("Give up\nYou get everything back."))
	_busy = Ui.hbox(8, [_work, stop])
	box.add_child(_busy)
	if next.is_empty():
		return
	var why := Life.hall_refusal(next)
	_up = Ui.button(Say.t("Raise: {hall}", {hall = next["name"]}), "arrow_up", func() -> void: Game.command("upgrade_hall", {"town": town}))
	_up.add_theme_constant_override("icon_max_width", 16)
	Ui.tip(_up, func() -> String:
		return "%s\n%s\n---\n[i housing] %s\n[i storage] %s\n[i culture] %s\n%s\n---\n%s   [i time] %s" % [next["name"], Ui.colored(str(next["desc"]), Ui.MUTED),
			Say.n(int(next["beds"]), "Beds for {n} more", "Beds for {n} more"), Say.t("+{n} storage", {n = int(next["storage"])}), Say.t("{n} culture per minute", {n = "+" + Ui.trim(float(next["culture"]))}),
			Say.t("Opens the next row of works."), Tips.cost_line(next["cost"] as Dictionary), Ui.about(float(next["secs"]))])
	_up_price = Tokens.new(true)
	var row := HFlowContainer.new()
	row.add_theme_constant_override("h_separation", 8)
	for c: Control in [_up, _up_price, Ui.label(why, "Bad")]:
		c.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		row.add_child(c)
	box.add_child(row)


func _works(box: VBoxContainer, t: Dictionary) -> void:
	box.add_child(Ui.para(Say.t("Works of the town"), "Head"))
	var grid := CardFlow.new(Ui.em(170.0), 2)
	var level := int(t["hall"])
	var done: Array = t["done"]
	var open: Array[Dictionary] = []
	var again: Array[Dictionary] = []
	var later: Array[Dictionary] = []
	for p: Dictionary in Db.list("projects"):
		if done.has(p["id"]):
			continue
		(later if int(p["hall"]) > level else (again if bool(p["again"]) else open)).append(p)
	# Only the row that the next hall opens, so that the list ends somewhere.
	for p in open + again + later.filter(func(q: Dictionary) -> bool: return int(q["hall"]) == level + 1):
		grid.add_child(_project(p, t))
	var page := Ui.vbox(6, [grid])
	if not done.is_empty():
		var names: Array[String] = []
		for id: String in done:
			names.append(Db.label("projects", id))
		page.add_child(Ui.para(Say.t("Done: {works}", {works = ", ".join(names)})))
	var list := Ui.scroll(page)
	_lists.append(list)
	box.add_child(list)


func _project(p: Dictionary, t: Dictionary) -> Control:
	var id := str(p["id"])
	var town := int(t["town"])
	var locked := int(p["hall"]) > int(t["hall"])
	var b := Ui.button("", "", func() -> void: Game.command("start_project", {"town": town, "project": id}), "CardButton")
	b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	b.size_flags_vertical = Control.SIZE_FILL
	var name := Ui.para(str(p["name"]), "")
	var does := Rich.new().wrap()
	does.set_rich(Ui.colored(Say.t("+{culture} culture, +{prestige} prestige", {culture = int(p["culture"]), prestige = int(p["prestige"])}), Ui.INK_GOOD) if bool(p["again"]) else Life.reach(p))
	var price := Tokens.new(true).compact()
	var v := Ui.vbox(1, [name, does, price])
	v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	v.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var icon := Ui.img(Ui.icon("project/" + id), 32)
	icon.modulate.a = 0.5 if locked else 1.0
	var h := Ui.hbox(8, [icon, v])
	h.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 8)
	b.add_child(h)
	_grow(b, h)
	_name(b, str(p["name"]), str(p["desc"]))
	Ui.tip(b, _project_tip.bind(p, locked))
	_projects.append({"button": b, "tokens": price, "cost": p["cost"], "locked": locked, "id": id})
	return b


func _project_tip(p: Dictionary, locked: bool) -> String:
	var tip := "%s\n%s%s\n---\n%s   [i time] %s" % [p["name"], Ui.colored(str(p["desc"]), Ui.MUTED), Life.reach_tip(p), Tips.cost_line(p["cost"] as Dictionary), Ui.about(float(p["secs"]))]
	if bool(p["again"]):
		tip += "\n" + Say.t("Can be done again and again.")
	if locked:
		tip += "\n" + Ui.colored(Say.t("Needs: {what}", {what = Life.hall(int(p["hall"]))["name"]}), Ui.BAD)
	elif _town().get("work") != null:
		tip += "\n" + Ui.colored(Say.t("The hall is busy"), Ui.BAD)
	return tip
