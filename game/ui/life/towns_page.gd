class_name TownsPage
extends VBoxContainer
## One town at a time: what it is known for, its hall, and works for the common good.

## The town looked at last, across openings of the window.
static var chosen := -1

var _hud: Hud
var _towns: HBoxContainer
var _sheet: HBoxContainer
var _key := ""
var _work: Meter
var _renown: Meter


func _init(hud: Hud) -> void:
	_hud = hud
	size_flags_vertical = Control.SIZE_EXPAND_FILL
	add_theme_constant_override("separation", 8)
	_towns = Ui.hbox(6)
	add_child(_towns)
	_sheet = Ui.hbox(12)
	_sheet.size_flags_vertical = Control.SIZE_EXPAND_FILL
	add_child(_sheet)


func refresh() -> void:
	var all: Array = Life.own().get("towns", [])
	if all.is_empty():
		return
	var t := Life.town(chosen)
	if t.is_empty():
		t = all[0]
		chosen = int(t["town"])
	var busy: Variant = t["work"]
	var stock: Array = []
	for p: Dictionary in Db.list("projects"):
		stock.append(Game.can_afford(p["cost"] as Dictionary))
	var next := Life.hall(int(t["hall"]) + 1)
	var key := str([chosen, t["focus"], t["rank"], t["weight"], t["hall"], t["done"], (busy as Dictionary)["id"] if busy != null else "", stock,
		not next.is_empty() and Game.can_afford(next["cost"] as Dictionary), Life.hall_refusal(next), Life.governor_of(chosen).get("id"),
		all.map(func(o: Dictionary) -> Array: return [Life.town_name(int(o["town"])), o["focus"], o["rank"], o["work"] == null])])
	if key != _key:
		_key = key
		_fill(all, t)
	if _work != null and busy != null:
		_work.set_value(float((busy as Dictionary)["progress"]))
	if _renown != null:
		_renown.set_value(float(t["progress"]))


func _fill(all: Array, t: Dictionary) -> void:
	HudWin.clear(_towns)
	for o: Dictionary in all:
		var id := int(o["town"])
		var b := Ui.button(Life.town_name(id), "focus/" + str(o["focus"]) if o["focus"] != null else "town", func() -> void:
			chosen = id
			_key = ""
			refresh(), "CardButton")
		b.toggle_mode = true
		b.set_pressed_no_signal(id == chosen)
		b.add_theme_constant_override("icon_max_width", 16)
		_towns.add_child(b)
	HudWin.clear(_sheet)
	_work = null
	_renown = null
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


func _known_for(box: VBoxContainer, t: Dictionary) -> void:
	var town := int(t["town"])
	var none: bool = t["focus"] == null
	box.add_child(Ui.label("What shall it be known for?" if none else "Known for", "Head"))
	if none:
		box.add_child(Ui.para("A town that puts its heart into one thing becomes good at it. The more buildings fit, the faster its name spreads and the higher it can rise. The first choice is free."))
	else:
		box.add_child(_standing(t))
	var grid := GridContainer.new()
	grid.columns = 2
	grid.add_theme_constant_override("h_separation", 6)
	grid.add_theme_constant_override("v_separation", 6)
	for f: Dictionary in Db.list("focuses"):
		var id := str(f["id"])
		var on: bool = not none and str(t["focus"]) == id
		var b := Ui.button("", "", func() -> void:
			if not on:
				Game.command("set_focus", {"town": town, "focus": id})
			_key = "", "CardButton")
		b.toggle_mode = true
		b.set_pressed_no_signal(on)
		b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		var fee := {"gold": float(t["change_fee"])}
		b.disabled = not none and not on and not Game.can_afford(fee)
		var first: Dictionary = (f["ranks"] as Array)[0]
		var does := Rich.new()
		# One line says enough here; the tooltip has the rest.
		does.set_rich(Life.effects((first["local"] as Array) + (first["realm"] as Array)).get_slice("\n", 0))
		var name := Ui.label(str(f["name"]))
		var v := Ui.vbox(0, [name, does])
		v.clip_contents = true
		v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		var icon := Ui.img(Ui.icon("focus/" + id), 32)
		var h := Ui.hbox(8, [icon, v])
		h.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 8)
		b.custom_minimum_size.y = 58
		b.add_child(h)
		var tip := "%s\n%s\n---\n%s make its name.\n---\nAt rank 5\n%s" % [f["name"], Ui.colored(str(f["desc"]), Ui.MUTED), f["wants"], _at_rank(f, 5)]
		if not none and not on:
			tip += "\n---\nChanging a town's mind costs [i resource/gold] %d and all its renown." % int(t["change_fee"])
		Ui.tip(b, tip)
		grid.add_child(b)
	box.add_child(Ui.scroll(grid))


static func _at_rank(f: Dictionary, rank: int) -> String:
	var r: Dictionary = (f["ranks"] as Array)[rank - 1]
	return Life.effects((r["local"] as Array) + (r["realm"] as Array), false)


func _standing(t: Dictionary) -> Control:
	var f := Db.entry("focuses", str(t["focus"]))
	var rank := int(t["rank"])
	var name := Ui.label(str(f["name"]), "Gold")
	var top := Ui.hbox(8, [Ui.img(Ui.icon("focus/" + str(t["focus"])), 32), name, Life.studs(rank, 5)])
	var v := Ui.vbox(4, [top])
	var does := Rich.new().wrap()
	if rank > 0:
		var now: Dictionary = (f["ranks"] as Array)[rank - 1]
		does.set_rich("  ".join(PackedStringArray(Array(Life.effects((now["local"] as Array) + (now["realm"] as Array)).split("\n")))))
		v.add_child(does)
	if rank < 5:
		_renown = Meter.new(16, "violet")
		_renown.caption = "On the way to rank %d" % (rank + 1)
		v.add_child(_renown)
		var have := int(t["weight"])
		var need := int(t["needed"])
		var line := Ui.para("%d of the %d points in fitting buildings that rank %d needs. %s count." % [have, need, rank + 1, f["wants"]], "Muted" if have >= need else "Bad")
		v.add_child(line)
	return Ui.box("PageInsetPanel", v)


func _hall(box: VBoxContainer, t: Dictionary) -> void:
	var level := int(t["hall"])
	var town := int(t["town"])
	var now := Life.hall(level)
	var next := Life.hall(level + 1)
	var title := Ui.label(str(now["name"]), "Head")
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var gov := Life.governor_of(town)
	var who := Ui.button(str(gov["name"]) if not gov.is_empty() else "No governor", "governor", func() -> void: _hud.open_realm("court"), "SmallButton")
	box.add_child(Ui.hbox(8, [title, who]))
	var busy: Variant = t["work"]
	if busy != null:
		var id := str((busy as Dictionary)["id"])
		_work = Meter.new(16, "gold")
		_work.caption = "Under way: %s" % Life.work_name(id, town)
		var stop := Ui.button("", "close", func() -> void: Game.command("cancel_project", {"town": town}), "SmallButton")
		Ui.tip(stop, "Give up\nYou get everything back.")
		box.add_child(Ui.hbox(8, [_work, stop]))
	if next.is_empty():
		return
	var why := Life.hall_refusal(next)
	var up := Ui.button("Raise a %s" % next["name"], "arrow_up", func() -> void: Game.command("upgrade_hall", {"town": town}))
	up.disabled = busy != null or not why.is_empty() or not Game.can_afford(next["cost"] as Dictionary)
	up.add_theme_constant_override("icon_max_width", 16)
	Ui.tip(up, "%s\n%s\n---\n[i housing] Beds for %d more\n[i storage] +%d storage\n[i culture] +%s culture per minute\nOpens the next row of works.\n---\n%s   [i time] %s" % [next["name"],
		Ui.colored(str(next["desc"]), Ui.MUTED), int(next["beds"]), int(next["storage"]), Ui.trim(float(next["culture"])), Tips.cost_line(next["cost"] as Dictionary), Ui.about(float(next["secs"]))])
	var price := Tokens.new(true)
	price.set_cost(next["cost"] as Dictionary)
	box.add_child(Ui.hbox(8, [up, price, Ui.label(why, "Bad")]))


func _works(box: VBoxContainer, t: Dictionary) -> void:
	box.add_child(Ui.label("Works of the town", "Head"))
	var grid := GridContainer.new()
	grid.columns = 2
	grid.add_theme_constant_override("h_separation", 6)
	grid.add_theme_constant_override("v_separation", 6)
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
	box.add_child(Ui.scroll(grid))
	if not done.is_empty():
		var names: Array[String] = []
		for id: String in done:
			names.append(Db.label("projects", id))
		box.add_child(Ui.para("Done: %s." % ", ".join(names)))


func _project(p: Dictionary, t: Dictionary) -> Control:
	var id := str(p["id"])
	var town := int(t["town"])
	var locked := int(p["hall"]) > int(t["hall"])
	var b := Ui.button("", "", func() -> void: Game.command("start_project", {"town": town, "project": id}), "CardButton")
	b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	b.disabled = locked or t["work"] != null or not Game.can_afford(p["cost"] as Dictionary)
	var name := Ui.label(str(p["name"]))
	name.clip_text = true
	var does := Rich.new().wrap()
	does.set_rich(Ui.colored("+%d culture, +%d prestige" % [int(p["culture"]), int(p["prestige"])], Ui.INK_GOOD) if bool(p["again"]) else Life.reach(p))
	var price := Tokens.new(true).compact()
	price.set_cost(p["cost"] as Dictionary, not locked)
	var v := Ui.vbox(1, [name, does, price])
	v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	v.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var icon := Ui.img(Ui.icon("project/" + id), 32)
	icon.modulate.a = 0.5 if locked else 1.0
	var h := Ui.hbox(8, [icon, v])
	h.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 8)
	b.custom_minimum_size.y = 74 if (p["local"] as Array).size() + (p["realm"] as Array).size() < 2 else 90
	if (p["local"] as Array).size() + (p["realm"] as Array).size() > 2:
		b.custom_minimum_size.y = 106
	b.add_child(h)
	var tip := "%s\n%s%s\n---\n%s   [i time] %s" % [p["name"], Ui.colored(str(p["desc"]), Ui.MUTED), Life.reach_tip(p), Tips.cost_line(p["cost"] as Dictionary), Ui.about(float(p["secs"]))]
	if bool(p["again"]):
		tip += "\nCan be done again and again."
	if locked:
		tip += "\n" + Ui.colored("Needs a %s" % Life.hall(int(p["hall"]))["name"], Ui.BAD)
	elif t["work"] != null:
		tip += "\n" + Ui.colored("The hall is busy", Ui.BAD)
	Ui.tip(b, tip)
	return b
