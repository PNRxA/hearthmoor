class_name DiplomacyPanel
extends HudWin
## Other realms, what they think of us, the deals between us, and the agents nobody mentions.

# translate
const DEALS := {
	"peace": ["Make peace", "peace", "End the war."],
	"non_aggression": ["Non-aggression pact", "pact", "Neither side may declare war without breaking the pact first."],
	"trade_pact": ["Trade pact", "trade", "Trade routes between you earn 50% more."],
	"alliance": ["Alliance", "alliance", "Shared sight, open gates and mutual defence."],
}

var _list: VBoxContainer
var _inbox: VBoxContainer
var _detail: VBoxContainer
var _selected := -1
var _key := ""
var _offer_key := ""
var _timers: Array[Array] = []
var _give: Dictionary = {}
var _take: Dictionary = {}
var _war_armed := false
var _drawn_at := 0
var _tabs: Segments
var _realms: Control
var _agents: AgentsPage


func _init(owner_hud: Hud) -> void:
	super(owner_hud, Say.t("Diplomacy"), Vector2(976, 640))


func build() -> void:
	_tabs = tabs([PackedStringArray(["realms", Say.t("Realms"), "diplomacy"]), PackedStringArray(["agents", Say.t("Agents"), "agent"])], show_tab)
	body.add_child(_tabs)
	var cols := Ui.hbox(14)
	cols.size_flags_vertical = Control.SIZE_EXPAND_FILL
	body.add_child(cols)
	_realms = cols
	_agents = AgentsPage.new(hud)
	body.add_child(_agents)
	_list = Ui.vbox(4)
	_inbox = Ui.vbox(4)
	var left := Ui.vbox(6, [_inbox, Ui.scroll(_list)])
	left.custom_minimum_size.x = 370 if Ui.screen().x >= 1000.0 else 300
	cols.add_child(left)
	_detail = Ui.vbox(8)
	cols.add_child(Ui.scroll(_detail))
	Game.civs_updated.connect(refresh)
	Game.own_updated.connect(refresh)
	show_tab("realms")


func show_tab(id: String) -> void:
	_tabs.select(id)
	_realms.visible = id == "realms"
	_agents.visible = id == "agents"
	refresh()


func refresh() -> void:
	if _agents.visible:
		_agents.refresh()
		return
	var others: Array[Dictionary] = []
	for c: Dictionary in Game.civs():
		if int(c["id"]) != Game.my_civ() and str(c["ruler"]) != "fallen":
			others.append(c)
	others.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		return int(a["score"]) > int(b["score"]) if bool(a["met"]) == bool(b["met"]) else bool(a["met"]))
	if _selected < 0 or hud.civ(_selected).is_empty():
		_selected = int(others[0]["id"]) if not others.is_empty() and bool(others[0]["met"]) else -1
	_refresh_offers()
	# Scores tick over all the time. Rebuilding for each would pull buttons away from under the mouse.
	var facts := others.map(func(c: Dictionary) -> Array:
		return [c["id"], c["name"], c["met"], c["relation"], c["trade_pact"], c["ruler"], c["rulers"], c["age"], c["capital"], c["opinion"]])
	var key := str(facts) + str(_selected)
	var now := Time.get_ticks_msec()
	var idle := now - _drawn_at > 8000 and not _war_armed and not Input.is_mouse_button_pressed(MOUSE_BUTTON_LEFT)
	if key == _key and not idle:
		return
	_key = key
	_drawn_at = now
	clear(_list)
	for c in others:
		_list.add_child(_row(c))
	if others.is_empty():
		_list.add_child(Ui.para(Say.t("You are alone in the world. For now.")))
	_show()


func _row(c: Dictionary) -> Control:
	var id := int(c["id"])
	var met := bool(c["met"])
	var b := Ui.button("", "", func() -> void:
		_selected = id
		_give.clear()
		_take.clear()
		_war_armed = false
		refresh(), "CardButton")
	b.disabled = not met
	b.toggle_mode = true
	b.set_pressed_no_signal(id == _selected)
	b.custom_minimum_size.y = Ui.em(52.0)
	var crest := Crest.new(32)
	crest.set_civ(str(c["culture"]) if met else "", int(c["color"]) if met else 15)
	var name := Ui.label(str(c["name"]))
	name.clip_text = true
	var who: Array = c["rulers"]
	var sub := Ui.label(Say.t("Not met yet") if not met else (Say.many(who) if not who.is_empty() else LobbyWin.ruler(str(c["ruler"]))), "Muted")
	sub.clip_text = true
	var v := Ui.vbox(-2, [name, sub])
	v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	v.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var h := Ui.hbox(8, [crest, v])
	if met:
		if bool(c["trade_pact"]):
			h.add_child(Ui.img(Ui.icon("trade"), 16))
		h.add_child(Ui.img(Ui.icon("relation/" + str(c["relation"])), 32))
		var s := Ui.label(Ui.num(float(c["score"])))
		s.custom_minimum_size.x = 40
		s.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
		h.add_child(s)
	h.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 8)
	b.add_child(h)
	if not met:
		Ui.tip(b, Say.t("Not met yet\nSend scouts to find them."))
	else:
		Ui.tip(b, "%s\n%s" % [Ui.plain(str(c["name"])), Ui.relation(str(c["relation"]))])
	return b


func _show() -> void:
	clear(_detail)
	var c := hud.civ(_selected)
	if c.is_empty():
		_detail.add_child(Ui.para(Say.t("Explore to meet your neighbours. Scouts travel far and fast.")))
		return
	var culture := Db.entry("cultures", str(c["culture"]))
	var pic := TextureRect.new()
	pic.texture = Ui.sprite("ui", "portrait/" + str(c["culture"]))
	pic.custom_minimum_size = Vector2(96, 96)
	pic.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	var relation := str(c["relation"])
	var facts := Rich.new().wrap()
	var who: Array = c["rulers"]
	facts.set_rich("%s\n[i age/%s] %s   [i population] %s   [i score] %s\n[i relation/%s] %s%s" % [Say.many([Ui.plain(Say.many(who)) if not who.is_empty() else culture["leader"], culture["name"]]), c["age"], Db.label("ages", str(c["age"])),
		Ui.num(float(c["population"])), Ui.num(float(c["score"])), relation, Ui.relation(relation), "   " + Say.t("Trade pact") if bool(c["trade_pact"]) else ""])
	var name := Ui.label(str(c["name"]), "Head")
	name.clip_text = true
	var v := Ui.vbox(2, [name, facts])
	v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var go := Ui.button("", "eye", func() -> void:
		close()
		hud.view.focus_tile(c["capital"]), "IconButton")
	go.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	go.disabled = c.get("capital") == null
	Ui.tip(go, Say.t("Fly to their capital"))
	_detail.add_child(Ui.hbox(12, [pic, v, go]))
	if str(c["ruler"]) == "ai":
		var o := int(c["opinion"])
		var bar := Meter.new(16, "green" if o >= 20 else ("gold" if o > -20 else "red"))
		bar.centered = true
		bar.set_value((o + 100.0) / 200.0)
		var word := "%s (%s)" % [Say.t("Friendly") if o >= 50 else (Say.t("Warm") if o >= 15 else (Say.t("Indifferent") if o > -15 else (Say.t("Cold") if o > -50 else Say.t("Hostile")))), Ui.signed(o)]
		var row := Ui.hbox(8, [Ui.label(Say.t("Opinion"), "Muted"), bar, Ui.label(word)])
		Ui.tip(row, Say.t("Opinion of you\nGifts, trade and shared enemies raise it. Broken pacts and crowding their borders lower it."))
		_detail.add_child(row)
	_detail.add_child(_actions(c, relation))
	_detail.add_child(HSeparator.new())
	_composer(c)


func _actions(c: Dictionary, relation: String) -> Control:
	var id := int(c["id"])
	var flow := HFlowContainer.new()
	flow.add_theme_constant_override("h_separation", 6)
	flow.add_theme_constant_override("v_separation", 6)
	var wanted: Array[String] = []
	if relation == "war":
		wanted = ["peace"]
	else:
		if relation == "neutral":
			wanted.append("non_aggression")
		if not bool(c["trade_pact"]):
			wanted.append("trade_pact")
		if relation != "allied":
			wanted.append("alliance")
	for d in wanted:
		var spec: Array = DEALS[d]
		var b := Ui.button(Say.known(str(spec[0])), str(spec[1]), func() -> void: _propose(id, {"type": d}))
		Ui.tip(b, "%s\n%s" % [Say.known(str(spec[0])), Say.known(str(spec[2]))])
		flow.add_child(b)
	var trade_only := relation == "neutral" and bool(c["trade_pact"])
	if relation in ["allied", "non_aggression"] or trade_only:
		var b := Ui.button(Say.t("End trade pact") if trade_only else Say.t("Break pact"), "cross", func() -> void: Game.command("break_pact", {"with": id}))
		Ui.tip(b, (Say.t("End the trade pact") if trade_only else Say.t("Break the pact")) + "\n" + Say.t("Others will remember that your word is worth less."))
		flow.add_child(b)
	if relation == "neutral":
		var b := Ui.button(Say.t("Really declare war?") if _war_armed else Say.t("Declare war"), "war", Callable())
		b.pressed.connect(func() -> void:
			if _war_armed:
				Game.command("declare_war", {"on": id})
				_war_armed = false
			else:
				_war_armed = true
				b.text = Say.t("Really declare war?")
				b.get_tree().create_timer(4.0).timeout.connect(func() -> void:
					_war_armed = false
					if is_instance_valid(b):
						b.text = Say.t("Declare war")))
		Ui.tip(b, Say.t("Declare war\nThere is no taking it back until both sides agree to peace."))
		flow.add_child(b)
	return flow


## Pick goods to give and to ask for. Giving without asking is a gift.
func _composer(c: Dictionary) -> void:
	var id := int(c["id"])
	_detail.add_child(Ui.label(Say.t("Exchange goods"), "Head"))
	var send := Ui.button("", "", Callable(), "PrimaryButton")
	send.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	var update := func() -> void:
		var gift := _take.is_empty() and not _give.is_empty()
		send.text = Say.t("Send as a gift") if gift else Say.t("Offer this deal")
		send.disabled = _give.is_empty() and _take.is_empty()
	_detail.add_child(_goods(Say.t("You give"), _give, true, update))
	_detail.add_child(_goods(Say.t("You get"), _take, false, update))
	send.pressed.connect(func() -> void:
		if _take.is_empty():
			for r: String in _give:
				Game.command("send_gift", {"to": id, "resource": r, "amount": int(_give[r])})
			hud.toast(Say.t("Your gift is on its way"), false)
		else:
			_propose(id, {"type": "exchange", "give": _give.duplicate(), "take": _take.duplicate()})
		_give.clear()
		_take.clear()
		_show())
	update.call()
	_detail.add_child(send)


func _goods(title: String, into: Dictionary, mine: bool, update: Callable) -> Control:
	var flow := HFlowContainer.new()
	flow.add_theme_constant_override("h_separation", 3)
	flow.add_theme_constant_override("v_separation", 3)
	flow.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	for d: Dictionary in Db.list("resources"):
		var r := str(d["id"])
		var b := Ui.button(str(into[r]) if into.has(r) else "", "resource/" + r, Callable(), "SmallButton")
		b.custom_minimum_size = Vector2(Ui.em(58.0), Ui.em(30.0))
		b.alignment = HORIZONTAL_ALIGNMENT_LEFT
		var add := func(by: int) -> void:
			var n := int(into.get(r, 0)) + by
			if mine:
				n = mini(n, int((Db.own()["stock"] as Dictionary)[r]))
			if n > 0:
				into[r] = n
			else:
				into.erase(r)
			b.text = str(n) if n > 0 else ""
			update.call()
		b.set_meta("nav_id", "%s %s" % [title, r])
		Pad.clickable(b, add.bind(10))
		Pad.second(b, "10 fewer", add.bind(-10))
		b.gui_input.connect(func(e: InputEvent) -> void:
			var m := e as InputEventMouseButton
			if m != null and m.pressed and m.button_index in [MOUSE_BUTTON_LEFT, MOUSE_BUTTON_RIGHT]:
				add.call((10 if m.button_index == MOUSE_BUTTON_LEFT else -10) * (5 if m.shift_pressed else 1)))
		Ui.tip(b, str(d["name"]) + "\n" + Say.t("<<Click for 10 more, right click for 10 fewer. Hold Shift for 50.|{nav_accept} for 10 more, {nav_second} for 10 fewer.>>"))
		flow.add_child(b)
	var l := Ui.label(title, "Muted")
	l.custom_minimum_size.x = 60
	l.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	return Ui.hbox(8, [l, flow])


func _propose(to: int, deal: Dictionary) -> void:
	Game.command("propose", {"to": to, "deal": deal})
	hud.toast(Say.t("Your envoy is on the way"), false)


func _refresh_offers() -> void:
	var offers: Array = Db.own().get("offers", [])
	var key := str(offers.map(func(o: Dictionary) -> int: return int(o["id"])))
	if key != _offer_key:
		_offer_key = key
		_timers.clear()
		clear(_inbox)
		for o: Dictionary in offers:
			_inbox.add_child(_offer(o))
	for t in _timers:
		for o: Dictionary in offers:
			if int(o["id"]) == int(t[0]):
				(t[1] as Label).text = Ui.ticks(float(o["ticks_left"]))


func _offer(o: Dictionary) -> Control:
	var incoming: bool = int(o["to"]) == Game.my_civ()
	var other := hud.civ(int(o["from"] if incoming else o["to"]))
	var deal: Dictionary = o["deal"]
	var type := str(deal["type"])
	var crest := Crest.new(24)
	if not other.is_empty():
		crest.set_civ(str(other["culture"]), int(other["color"]))
	# translators: stands where the name of a realm would
	var title := Ui.label(Say.t("{realm} offers:", {realm = other.get("name", Say.t("someone"))}) if incoming else Say.t("{realm} is thinking about:", {realm = other.get("name", Say.t("someone"))}))
	title.clip_text = true
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var left := Ui.label("", "Muted")
	_timers.append([int(o["id"]), left])
	var v := Ui.vbox(4, [Ui.hbox(6, [crest, title, left])])
	var row := Ui.hbox(6)
	if type == "exchange":
		var get_goods := Tokens.new(true)
		var give_goods := Tokens.new(true)
		get_goods.set_cost((deal["give"] if incoming else deal["take"]) as Dictionary, false)
		give_goods.set_cost((deal["take"] if incoming else deal["give"]) as Dictionary, incoming)
		row.add_child(get_goods)
		row.add_child(Ui.label(Say.c("between what is given and what is asked in return", "for"), "Muted"))
		row.add_child(give_goods)
	elif type == "relic":
		var thing := Ui.para(Db.label("relics", str(deal["relic"])), "")
		Ui.tip(thing, Heroes.relic_tip(str(deal["relic"])))
		var price := Tokens.new(true)
		price.set_cost({"gold": float(deal["gold"])}, incoming)
		row.add_child(Ui.img(Ui.icon("relic/" + str(deal["relic"])), 32))
		row.add_child(thing)
		row.add_child(Ui.label(Say.c("between what is given and what is asked in return", "for"), "Muted"))
		row.add_child(price)
	else:
		row.add_child(Ui.img(Ui.icon(str((DEALS[type] as Array)[1])), 16))
		row.add_child(Ui.label(Say.known(str((DEALS[type] as Array)[0]))))
	row.add_child(Ui.spacer())
	var id := int(o["id"])
	if incoming:
		row.add_child(Ui.button(Say.t("Accept"), "", func() -> void: Game.command("respond", {"offer": id, "accept": true}), "SmallButton"))
		row.add_child(Ui.button(Say.t("Refuse"), "", func() -> void: Game.command("respond", {"offer": id, "accept": false}), "SmallButton"))
	else:
		row.add_child(Ui.button(Say.t("Withdraw"), "", func() -> void: Game.command("respond", {"offer": id, "accept": false}), "SmallButton"))
	v.add_child(row)
	return Ui.box("CardOnPanel" if incoming else "CardPanel", v)
