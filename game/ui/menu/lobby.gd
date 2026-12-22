class_name LobbyWin
extends Win
## Who lives on this server, and how you would like to enter.

signal chosen(mode: String, civ: int)

const RULER_TEXT := {"human": "Player", "steward": "Steward", "ai": "AI", "fallen": "Fallen"}

var _info: Dictionary
var _pending: Label
var _buttons: Array[Button] = []
var _scroll: ScrollContainer


func _init(info: Dictionary) -> void:
	super(str(info.get("server_name", "Lobby")), Vector2(820, 540))
	_info = info


func build() -> void:
	var mine := _yours()
	var head := Ui.hbox(12)
	var text := Ui.vbox(0)
	text.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	text.add_child(Ui.label("Year %d, %s" % [int(_info.get("year", 1)), Db.label("seasons", str(_info.get("season", "spring")))], "Head"))
	if _info.get("scenario") != null:
		var d := Db.entry("scenarios", str(_info["scenario"]))
		var what := Ui.label("Playing %s" % d["name"], "Gold")
		Ui.tip(what, "%s\n%s\n---\n%s" % [d["name"], d["goal"], d["twist"]])
		text.add_child(what)
	text.add_child(Ui.label("%d of %d players here now" % [int(_info.get("players", 0)), int(_info.get("max_players", 0))], "Muted"))
	head.add_child(text)
	var fresh := Ui.button("Found a new realm", "" if not mine.is_empty() else "flag", _choose.bind("new", -1), "" if not mine.is_empty() else "PrimaryButton")
	fresh.icon = null
	Ui.tip(fresh, "Found a new realm\nYou get a good site away from strong neighbours, supplies to match the age of the world, and a truce while you settle in.")
	head.add_child(_track(fresh))
	if not mine.is_empty():
		var back := Ui.button("Return to %s" % mine["name"], "", _choose.bind("auto", -1), "PrimaryButton")
		Ui.tip(back, "Return to your realm\nYour steward has kept the hearth warm.")
		head.add_child(_track(back))
	for c: Control in head.get_children():
		c.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	body.add_child(head)
	_pending = Ui.label("", "Info")
	_pending.visible = false
	body.add_child(_pending)
	var list := Ui.vbox(5)
	var civs: Array = (_info.get("civs", []) as Array).duplicate()
	civs.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return int(a["score"]) > int(b["score"]))
	for c: Dictionary in civs:
		if str(c["ruler"]) != "fallen":
			list.add_child(_row(c))
	if list.get_child_count() == 0:
		list.add_child(Ui.para("Nobody lives here yet. The land is yours to shape."))
	_scroll = Ui.scroll(list)
	body.add_child(_scroll)


## Shows newer facts in place, keeping any message and the scroll position.
func refresh(info: Dictionary) -> void:
	if info == _info or _buttons.any(func(b: Button) -> bool: return b.button_pressed):
		return
	_info = info
	var message := _pending.text
	var bad := _pending.theme_type_variation == &"Bad"
	var at := _scroll.scroll_vertical
	for c in body.get_children():
		body.remove_child(c)
		c.queue_free()
	_buttons.clear()
	build()
	if not message.is_empty():
		show_message(message, bad)
	await get_tree().process_frame
	_scroll.scroll_vertical = at


func _yours() -> Dictionary:
	var id: Variant = _info.get("yours")
	if id != null:
		for c: Dictionary in _info.get("civs", []):
			if int(c["id"]) == int(id):
				return c
	return {}


func _track(b: Button) -> Button:
	_buttons.append(b)
	return b


func _row(c: Dictionary) -> Control:
	var mine := not _yours().is_empty() and int(_yours()["id"]) == int(c["id"])
	var h := Ui.hbox(10)
	var crest := Crest.new(32)
	crest.set_civ(str(c["culture"]), int(c["color"]))
	h.add_child(crest)
	var names := Ui.vbox(0)
	names.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var title := Ui.label(str(c["name"]))
	title.clip_text = true
	names.add_child(title)
	var kind := str(c["ruler"])
	var who: Array = c.get("rulers", [])
	names.add_child(Ui.label(Db.label("cultures", str(c["culture"])) if who.is_empty() else "Ruled by " + ", ".join(who), "Muted"))
	h.add_child(names)
	var ruler := Ui.img(Ui.icon(kind))
	ruler.tooltip_text = ""
	Ui.tip(ruler, str(RULER_TEXT.get(kind, kind)))
	h.add_child(ruler)
	var age := Ui.img(Ui.icon("age/" + str(c["age"])))
	Ui.tip(age, Db.label("ages", str(c["age"])))
	h.add_child(age)
	h.add_child(_stat("population", Ui.num(float(c["population"])), "People"))
	h.add_child(_stat("score", Ui.num(float(c["score"])), "Score"))
	var action: Control
	if mine:
		action = Ui.label("Yours", "Good")
	elif kind == "human":
		var b := Ui.button("Ask to co-rule", "", _choose.bind("co_rule", int(c["id"])), "SmallButton")
		Ui.tip(b, "Rule alongside\nYou share one realm. Its rulers have to accept you first.")
		action = _track(b)
	elif kind == "ai":
		var b := Ui.button("Take over", "", _choose.bind("take_over", int(c["id"])), "SmallButton")
		Ui.tip(b, "Take over this realm\nStep in for its AI ruler, with everything it has built.")
		action = _track(b)
	else:
		action = Ui.label("Owner away", "Muted")
		Ui.tip(action, "A steward is looking after this realm until its player returns.")
	action.custom_minimum_size.x = 118
	if action is Label:
		(action as Label).horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	h.add_child(action)
	return Ui.box("CardOnPanel" if mine else "CardPanel", h)


func _stat(icon_id: String, text: String, tip: String) -> Control:
	var l := Ui.label(text)
	l.custom_minimum_size.x = 46
	var h := Ui.hbox(4, [Ui.img(Ui.icon(icon_id), 16), l])
	h.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	Ui.tip(h, tip)
	return h


func _choose(mode: String, civ: int) -> void:
	chosen.emit(mode, civ)


## Shown while the rulers of `civ` decide.
func show_pending(civ: int) -> void:
	var name := "the realm"
	for c: Dictionary in _info.get("civs", []):
		if int(c["id"]) == civ:
			name = str(c["name"])
	show_message("Waiting for the rulers of %s to answer. You can still choose another way in." % name, false)


func show_message(text: String, bad: bool) -> void:
	_pending.text = text
	_pending.theme_type_variation = "Bad" if bad else "Info"
	_pending.visible = true
