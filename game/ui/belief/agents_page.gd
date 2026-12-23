class_name AgentsPage
extends HBoxContainer
## Our agents, the towns they could visit, and what they could do there.
##
## Clocks run and chances shift all the time. They change what is on the cards, never the cards themselves.

# translate "what an agent is doing"
const STATES := {"learning": "Learning the trade", "home": "At home, looking innocent", "away": "On the road: {place}", "working": "Busy: {place}", "settled": "Watching: {place}", "waiting": "Biding their time: {place}",
	"returning": "On the way home", "captive": "In a cell: {place}"}

static var _agent := -1
static var _town := -1

var _hud: Hud
var _title: Label
var _hire: Button
var _note: Label
var _agents: VBoxContainer
## By agent: `{key, box, state, time, act}`.
var _cards: Dictionary = {}
var _captives: VBoxContainer
var _captives_key := "-"
var _clocks: Dictionary = {}
var _towns: VBoxContainer
var _towns_key := "-"
## By town: its button.
var _places: Dictionary = {}
var _where: Label
var _whose: Rich
## By mission: `{button, odds, risk, cost, why}`.
var _missions: Dictionary = {}


func _init(hud: Hud) -> void:
	_hud = hud
	size_flags_vertical = Control.SIZE_EXPAND_FILL
	add_theme_constant_override("separation", 12)
	_title = Ui.label("", "Head")
	_title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_hire = Ui.button("", "agent", func() -> void: Game.command("hire_agent", {}), "SmallButton")
	_hire.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	Ui.tip(_hire, Say.t("Take on an agent\nSomebody the tavern has heard of, and never seen. They learn the trade in under a minute, and get better with every errand that goes well."))
	_note = Ui.para("")
	_agents = Ui.vbox(6)
	_captives = Ui.vbox(4)
	var tight := Ui.screen().x < 1000.0
	var left := Ui.vbox(6, [Ui.hbox(8, [_title, _hire]), _note, Ui.scroll(Ui.vbox(8, [_agents, _captives]))])
	left.custom_minimum_size.x = 262 if tight else 308
	add_child(left)
	_towns = Ui.vbox(4)
	var middle := Ui.vbox(6, [Ui.para(Say.t("Where to?"), "Head"), Ui.scroll(_towns)])
	middle.custom_minimum_size.x = 178 if tight else 226
	add_child(middle)
	_where = Ui.label("", "Head")
	_where.clip_text = true
	_whose = Rich.new().wrap()
	var list := Ui.vbox(5, [_whose])
	for m: Dictionary in Db.list("missions"):
		list.add_child(_mission(m))
	var right := Ui.vbox(4, [_where, Ui.scroll(list)])
	right.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	add_child(right)


static func own() -> Dictionary:
	return Db.own().get("agents", {})


static func _find(list: Array, field: String, id: int) -> Dictionary:
	for e: Dictionary in list:
		if int(e[field]) == id:
			return e
	return {}


## Whoever is at home, or stands guard there, can be sent out.
static func _free(a: Dictionary) -> bool:
	return str(a.get("state", "")) == "home" or (str(a.get("state", "")) == "settled" and str(a["mission"]) == "guard")


func refresh() -> void:
	var o := own()
	if o.is_empty():
		return
	var all: Array = o["agents"]
	if _find(all, "id", _agent).is_empty():
		_agent = int((all[0] as Dictionary)["id"]) if not all.is_empty() else -1
	_title.text = Say.t("Agents: {n} of {most}", {n = all.size(), most = int(o["most"])}) if int(o["most"]) > 0 else Say.t("Agents")
	Ui.set_text(_hire, str(int(o["fee"])))
	var why := str(o["refusal"])
	_hire.disabled = not why.is_empty() or not Game.can_afford({"gold": float(o["fee"])})
	_hire.visible = int(o["most"]) == 0 or all.size() < int(o["most"])
	if int(o["peace"]) > 0:
		_note.text = Say.t("Somebody has been here. Nobody else can harm us for another {time}.", {time = Ui.ticks(float(o["peace"]))})
	elif not why.is_empty() and _hire.visible:
		_note.text = why + "."
	elif all.is_empty():
		_note.text = Say.t("Discreet people for errands abroad. None of it does lasting harm, and most of it is noticed sooner or later.")
	else:
		_note.text = ""
	_note.visible = not _note.text.is_empty()
	_refresh_agents(all)
	_refresh_captives(o["captives"] as Array)
	_refresh_towns(o["targets"] as Array)
	_refresh_missions()


# --- Our people -------------------------------------------------------------------

func _refresh_agents(all: Array) -> void:
	for i in all.size():
		var a: Dictionary = all[i]
		var id := int(a["id"])
		var key := str([a["level"], a["name"]])
		var old: Dictionary = _cards.get(id, {})
		if old.is_empty() or str(old["key"]) != key:
			var card := _card(a)
			card["key"] = key
			_agents.add_child(card["box"] as Control)
			if not old.is_empty():
				_drop(old)
			_cards[id] = card
		var c: Dictionary = _cards[id]
		_agents.move_child(c["box"] as Control, i)
		_dress(c, a)
	for id: int in _cards.keys():
		if _find(all, "id", id).is_empty():
			_drop(_cards[id] as Dictionary)
			_cards.erase(id)


func _drop(card: Dictionary) -> void:
	var box: Control = card["box"]
	_agents.remove_child(box)
	box.queue_free()


func _card(a: Dictionary) -> Dictionary:
	var id := int(a["id"])
	var b := Ui.button("", "", func() -> void:
		_agent = id
		refresh(), "CardButton")
	b.toggle_mode = true
	b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var name := Ui.label(str(a["name"]))
	name.clip_text = true
	name.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var state := Ui.label("", "Muted")
	state.clip_text = true
	state.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var time := Ui.label("", "Muted")
	var act := Ui.button("", "", _act.bind(id), "SmallButton")
	act.size_flags_horizontal = Control.SIZE_SHRINK_END
	var v := Ui.vbox(2, [Ui.hbox(6, [name, Life.studs(int(a["level"]), 3)]), Ui.hbox(6, [state, time]), act])
	v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	v.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var h := Ui.hbox(8, [portrait(int(a["face"])), v])
	h.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 8)
	b.add_child(h)
	TownsPage._grow(b, h)
	Ui.tip(b, _agent_tip.bind(id))
	return {"box": b, "state": state, "time": time, "act": act}


static func portrait(face: int, px := 48.0) -> Control:
	var pic := TextureRect.new()
	pic.texture = Ui.sprite("ui", "portrait/folk_%d" % (face - 100) if face >= 100 else "portrait/agent_%d" % face)
	pic.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	pic.stretch_mode = TextureRect.STRETCH_SCALE
	pic.custom_minimum_size = Vector2(px, px)
	pic.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	pic.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return pic


func _dress(c: Dictionary, a: Dictionary) -> void:
	(c["box"] as Button).set_pressed_no_signal(int(a["id"]) == _agent)
	var state := str(a["state"])
	var place := {place = Creed.who(_hud, a["by"]) if state == "captive" else str(a["place"])}
	var text := Say.known(str(STATES[state]), place, "what an agent is doing")
	if state == "settled" and str(a["mission"]) == "guard":
		text = Say.t("Guarding: {place}", place)
	var l: Label = c["state"]
	l.text = text
	l.theme_type_variation = "Bad" if state == "captive" else ("Good" if state == "home" else "Muted")
	var left := int(a["ticks_left"])
	(c["time"] as Label).text = Ui.ticks(left) if left > 0 else ""
	var act: Button = c["act"]
	act.visible = state in ["away", "working", "waiting", "settled", "captive"]
	act.disabled = state == "captive" and not Game.can_afford({"gold": float(a["ransom"])})
	Ui.set_text(act, Say.t("Pay {n} gold", {n = int(a["ransom"])}) if state == "captive" else Say.t("Call home"))


func _agent_tip(id: int) -> String:
	var a := _find(own()["agents"] as Array, "id", id)
	if a.is_empty():
		return ""
	var t := "%s\n%s\n---\n%s\n%s" % [a["name"], Ui.colored(str(a["quirk"]), Ui.MUTED), Say.t("Level {n} of 3", {n = int(a["level"])}), Say.n(int(a["done"]), "{n} errand done well", "{n} errands done well")]
	if int(a["lessons"]) > 0:
		t += "\n" + Say.t("{n} more to the next level", {n = int(a["lessons"])})
	if str(a["state"]) == "captive":
		t += "\n---\n" + Say.t("Pay, or wait: they will be let go in {time}.", {time = Ui.ticks(float(a["ticks_left"]))})
	return t


func _act(id: int) -> void:
	var a := _find(own()["agents"] as Array, "id", id)
	if not a.is_empty():
		Game.command("ransom_agent" if str(a["state"]) == "captive" else "recall_agent", {"agent": id})


## People of other realms in our cells.
func _refresh_captives(all: Array) -> void:
	var key := str(all.map(func(c: Dictionary) -> int: return int(c["agent"])))
	if key != _captives_key:
		_captives_key = key
		_clocks.clear()
		HudWin.clear(_captives)
		if not all.is_empty():
			_captives.add_child(Ui.para(Say.t("In our cells"), "Head"))
		for c: Dictionary in all:
			_captives.add_child(_captive(c))
	for c: Dictionary in all:
		(_clocks[int(c["agent"])] as Label).text = Say.many([Creed.who(_hud, c["from"]), Ui.ticks(float(c["ticks_left"]))])


func _captive(c: Dictionary) -> Control:
	var id := int(c["agent"])
	var name := Ui.label(str(c["name"]))
	name.clip_text = true
	var from := Ui.label("", "Muted")
	from.clip_text = true
	_clocks[id] = from
	var v := Ui.vbox(0, [name, from])
	v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	v.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var go := Ui.button(Say.t("Let go"), "", func() -> void: Game.command("free_captive", {"agent": id}), "SmallButton")
	go.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	Ui.tip(go, Say.t("Let them go\nTheir realm will think better of you for it."))
	var box := Ui.box("PageInsetPanel", Ui.hbox(8, [portrait(int(c["face"])), v, go]))
	Ui.tip(box, str(c["name"]) + "\n" + Say.t("Their realm can have them back for {n} gold. If nobody pays, they leave when the food runs out.", {n = int(c["ransom"])}))
	return box


# --- Places -----------------------------------------------------------------------

func _refresh_towns(targets: Array) -> void:
	var ours: Array = (Life.own().get("towns", []) as Array).map(func(t: Dictionary) -> Array: return [int(t["town"]), Life.town_name(int(t["town"]))])
	var key := str([targets.map(func(t: Dictionary) -> Array: return [t["town"], t["name"], t["owner"], str(t["refusal"]).is_empty()]), ours, own()["agents"].is_empty()])
	if key != _towns_key:
		_towns_key = key
		_places.clear()
		HudWin.clear(_towns)
		for t: Dictionary in targets:
			_towns.add_child(_place(int(t["town"]), str(t["name"]), int(t["owner"]), not str(t["refusal"]).is_empty()))
		if targets.is_empty():
			_towns.add_child(Ui.para(Say.t("No foreign town has been seen yet. Send scouts first.") if not (own()["agents"] as Array).is_empty() else Say.t("First find somebody to send.")))
		_towns.add_child(Ui.label(Say.t("At home"), "Muted"))
		for t: Array in ours:
			_towns.add_child(_place(int(t[0]), str(t[1]), Game.my_civ(), false))
	if not _places.has(_town):
		_town = int((targets[0] as Dictionary)["town"]) if not targets.is_empty() else (int((ours[0] as Array)[0]) if not ours.is_empty() else -1)
	for id: int in _places:
		(_places[id] as Button).set_pressed_no_signal(id == _town)


func _place(id: int, title: String, owner: int, shut: bool) -> Button:
	var b := Ui.button("", "", func() -> void:
		_town = id
		refresh(), "CardButton")
	b.toggle_mode = true
	b.custom_minimum_size.y = Ui.em(42.0)
	b.modulate.a = 0.65 if shut else 1.0
	var who := _hud.civ(owner)
	var crest := Crest.new(24)
	if not who.is_empty():
		crest.set_civ(str(who["culture"]), int(who["color"]))
	var name := Ui.label(title)
	name.clip_text = true
	name.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var h := Ui.hbox(6, [crest, name])
	h.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 8)
	b.add_child(h)
	Ui.tip(b, "%s\n%s" % [Ui.plain(title), Say.t("One of ours") if owner == Game.my_civ() else Ui.plain(str(who.get("name", "")))])
	_places[id] = b
	return b


# --- Errands ----------------------------------------------------------------------

func _mission(m: Dictionary) -> Button:
	var id := str(m["id"])
	var b := Ui.button("", "", func() -> void:
		Game.command("send_agent", {"agent": _agent, "town": _town, "mission": id}), "CardButton")
	b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var name := Ui.label(str(m["name"]))
	name.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	name.clip_text = true
	var odds := Ui.label("", "Head")
	odds.visible = bool(m["abroad"])
	var cost := Tokens.new(true)
	var why := Ui.para("")
	var top := Ui.hbox(8, [name, cost, odds])
	var v := Ui.vbox(-2, [top, why])
	v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	v.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var h := Ui.hbox(8, [Ui.img(Ui.icon("mission/" + id), 32), v])
	h.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 8)
	b.add_child(h)
	TownsPage._grow(b, h)
	Ui.tip(b, _mission_tip.bind(m))
	_missions[id] = {"button": b, "odds": odds, "cost": cost, "why": why}
	return b


func _refresh_missions() -> void:
	var a := _find(own()["agents"] as Array, "id", _agent)
	var t := _find(own()["targets"] as Array, "town", _town)
	var home := t.is_empty()
	_where.text = Life.town_name(_town) if home else str(t["name"])
	_where.visible = _town >= 0
	var about := Say.t("One of our own towns.") if home else Say.t("A town of this realm: {realm}", {realm = Ui.plain(Creed.who(_hud, t["owner"]))})
	var shut := "" if home else str(t["refusal"])
	if not shut.is_empty():
		about += "\n" + Ui.colored(shut + ".", Ui.INK_BAD)
	elif not home:
		for f: Dictionary in t["factors"]:
			var n := int(f["value"])
			about += "\n%s  %s" % [Ui.colored("%+d%%" % n, Ui.INK_GOOD if n > 0 else Ui.INK_BAD), f["text"]]
		if not bool(t["fresh"]):
			about += "\n" + Ui.colored(Say.t("As it was when last seen. Much may have changed."), Ui.INK_MUTED)
		if int(t["wait"]) > 0:
			about += "\n" + Ui.colored(Say.t("Everyone is on their guard. Whoever means harm will wait there for {time}, and for those with an older quarrel.", {time = Ui.ticks(float(t["wait"]))}), Ui.INK_BAD)
	_whose.set_rich(about)
	_whose.visible = _town >= 0
	for m: Dictionary in Db.list("missions"):
		var id := str(m["id"])
		var c: Dictionary = _missions[id]
		var b: Button = c["button"]
		b.visible = _town >= 0 and bool(m["abroad"]) != home
		if not b.visible:
			continue
		var why := ""
		if a.is_empty():
			why = Say.t("Nobody to send")
		elif not home and bool(m["harmful"]) and not str(t["harm_refusal"]).is_empty():
			why = str(t["harm_refusal"])
		elif not _free(a):
			why = Say.t("{name} is busy", {name = a["name"]})
		elif home and str(a["state"]) == "settled" and int(a["town"]) == _town:
			why = Say.t("{name} is there already", {name = a["name"]})
		b.disabled = not why.is_empty() or not shut.is_empty() or not Game.can_afford({"gold": float(m["cost"])})
		var l: Label = c["why"]
		l.text = why if not why.is_empty() else str(m["gain"])
		l.theme_type_variation = "Bad" if not why.is_empty() else "Muted"
		(c["cost"] as Tokens).set_cost({"gold": float(m["cost"])} if float(m["cost"]) > 0.0 else {})
		if home:
			continue
		var level := clampi(int(a.get("level", 1)), 1, 3) - 1
		var odds := int(((t["odds"] as Dictionary)[id] as PackedInt32Array)[level])
		var o: Label = c["odds"]
		o.text = "%d%%" % odds
		o.theme_type_variation = "Head"
		o.modulate = Ui.INK_GOOD if odds >= 60 else (Color("8c4a24") if odds >= 40 else Ui.INK_BAD)


func _mission_tip(m: Dictionary) -> String:
	var t := "%s\n%s\n---\n%s" % [m["name"], Ui.colored(str(m["desc"]), Ui.MUTED), m["gain"]]
	var target := _find(own().get("targets", []) as Array, "town", _town)
	if not bool(m["abroad"]) or target.is_empty():
		return t
	var a := _find(own()["agents"] as Array, "id", _agent)
	var level := clampi(int(a.get("level", 1)), 1, 3) - 1
	var id := str(m["id"])
	var odds := int(((target["odds"] as Dictionary)[id] as PackedInt32Array)[level])
	var risk := int(((target["risk"] as Dictionary)[id] as PackedInt32Array)[level])
	t += "\n---\n" + Say.t("Chance that it works: {odds}\nChance that they end up in a cell: {risk}", {odds = Ui.colored("%d%%" % odds, Ui.GOOD), risk = Ui.colored("%d%%" % risk, Ui.BAD)})
	if int(m["secs"]) > 0:
		t += "\n[i time] " + Say.t("Work once there: {time}", {time = Ui.about(float(m["secs"]))})
	t += "\n" + Ui.colored(Say.t("They may be recognised even so, and nobody likes that."), Ui.MUTED)
	if bool(m["harmful"]):
		t += "\n" + Ui.colored(Say.t("After any harm the victim is left in peace by everyone for eight minutes. Those who come in that time wait for a turn. Enemies go first, and friends last."), Ui.MUTED)
	return t
