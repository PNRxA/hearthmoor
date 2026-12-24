class_name LobbyWin
extends Win
## Who lives on this server, and how you would like to enter.

signal chosen(mode: String, civ: int)

# translate "who rules a realm"
const RULER_TEXT := {"human": "Player", "steward": "Steward", "ai": "AI", "fallen": "Fallen"}

var _info: Dictionary
var _pending: Label
var _buttons: Array[Button] = []
var _scroll: ScrollContainer


func _init(info: Dictionary) -> void:
	super(str(info.get("server_name", Say.t("Lobby"))), Vector2(820, 540))
	_info = info


func build() -> void:
	var mine := _yours()
	var head := Ui.hbox(12)
	var text := Ui.vbox(0)
	text.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	text.add_child(Ui.label(Say.t("Year {year}, {season}", {year = int(_info.get("year", 1)), season = Db.label("seasons", str(_info.get("season", "spring")))}), "Head"))
	if _info.get("scenario") != null:
		var d := Db.entry("scenarios", str(_info["scenario"]))
		var what := Ui.label(Say.t("Playing: {name}", {name = d["name"]}), "Gold")
		Ui.tip(what, "%s\n%s\n---\n%s" % [d["name"], d["goal"], d["twist"]])
		text.add_child(what)
		var note := Ui.para(_prospects(d), "Info")
		text.add_child(note)
	var made := _made()
	if not made.is_empty():
		var with := Ui.para(made, "Info")
		var facts: Array[String] = [Say.t("Made by players")]
		for p: Dictionary in _info.get("packs", []):
			facts.append(Say.t("{name}, version {version}, {size}", {name = Ui.plain(str(p["name"])), version = Ui.plain(str(p["version"])), size = size_text(int(p["size"]))}))
		facts.append("---\n" + Say.t("Your game has already fetched all this. Mods are data only and cannot run anything on your computer."))
		Ui.tip(with, "\n".join(facts))
		text.add_child(with)
	text.add_child(Ui.label(Say.t("Players here now: {players} of {max_players}", {players = int(_info.get("players", 0)), max_players = int(_info.get("max_players", 0))}), "Muted"))
	# The first place with time to read it.
	var hidden := OnlineWin.host_hides()
	if not hidden.is_empty():
		text.add_child(Ui.para(hidden, "Muted"))
	head.add_child(text)
	var fresh := Ui.button(Say.t("Found a new realm"), "" if not mine.is_empty() else "flag", _choose.bind("new", -1), "" if not mine.is_empty() else "PrimaryButton")
	fresh.icon = null
	Ui.tip(fresh, Say.t("Found a new realm\nYou get a good site away from strong neighbours, supplies to match the age of the world, and a truce while you settle in."))
	if mine.is_empty() and _info.get("stage") == "open" and _for_two(Db.entry("scenarios", str(_info["scenario"]))):
		fresh.text = Say.t("Rule the other town")
		Ui.tip(fresh, Say.t("Rule the other town\nIt has been kept for you, and it is damp. Your friend can send you what you need."))
	head.add_child(_track(fresh))
	if not mine.is_empty():
		var back := Ui.button(Say.t("Return: {realm}", {realm = mine["name"]}), "", _choose.bind("auto", -1), "PrimaryButton")
		Ui.tip(back, Say.t("Return to your realm\nYour steward has kept the hearth warm."))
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
		list.add_child(Ui.para(Say.t("Nobody lives here yet. The land is yours to shape.")))
	_scroll = Ui.scroll(list)
	body.add_child(_scroll)


## Which map and mods this world uses, or "".
func _made() -> String:
	var mods: Array[String] = []
	for p: Dictionary in _info.get("packs", []):
		if not bool(p["scenario"]):
			mods.append(str(p["name"]))
	var out: Array[String] = []
	if _info.get("map") != null:
		out.append(Say.t("Map: {map}", {map = _info["map"]}))
	if not mods.is_empty():
		out.append(Say.t("Mods: {names}", {names = Say.many(mods)}))
	return "\n".join(out)


## Who rules a realm, by its kind in `Game.civs()`.
static func ruler(kind: String) -> String:
	return Say.known(str(RULER_TEXT.get(kind, kind)), {}, "who rules a realm")


static func size_text(bytes: int) -> String:
	return Say.num(maxi(1, ceili(bytes / 1024.0))) + " KB" if bytes < 1024 * 1024 else Say.num(bytes / 1048576.0, 1) + " MB"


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


## What a scenario holds for somebody who comes in now.
func _prospects(d: Dictionary) -> String:
	if bool(d["lesson"]):
		return Say.t("Somebody is learning to play here. Be nice.")
	if not _yours().is_empty() and str(_info["stage"]) != "over":
		return Say.t("It is still going on.")
	var two := _for_two(d)
	match str(_info["stage"]):
		"waiting":
			return Say.sentences([Say.t("The clock starts when you found a realm."), Say.t("The next player gets the other town.") if two else Say.t("Others can take part if they come within two minutes.")])
		"open":
			return Say.t("The other town is waiting for you. Its medal will be yours too.") if two else Say.t("It has only just begun. Found a realm now and you take part.")
		"running":
			return Say.t("It began without you. You can play along, but not for a medal, and you count in nobody's result.")
	return Say.t("It is over. The world goes on as an ordinary one.")


func _for_two(d: Dictionary) -> bool:
	return str(d["tally"]) == "least_people"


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
	Ui.clip(title)
	names.add_child(title)
	var kind := str(c["ruler"])
	var who: Array = c.get("rulers", [])
	names.add_child(Ui.label(Db.label("cultures", str(c["culture"])) if who.is_empty() else Say.t("Ruled by: {names}", {names = Say.many(who)}), "Muted"))
	h.add_child(names)
	var ruler := Ui.img(Ui.icon(kind))
	ruler.tooltip_text = ""
	Ui.tip(ruler, LobbyWin.ruler(kind))
	h.add_child(ruler)
	var age := Ui.img(Ui.icon("age/" + str(c["age"])))
	Ui.tip(age, Db.label("ages", str(c["age"])))
	h.add_child(age)
	h.add_child(_stat("population", Ui.num(float(c["population"])), Say.t("People")))
	h.add_child(_stat("score", Ui.num(float(c["score"])), Say.t("Score")))
	var action: Control
	if mine:
		# translators: beside a realm
		action = Ui.label(Say.t("Yours"), "Good")
	elif kind == "human":
		var b := Ui.button(Say.t("Ask to co-rule"), "", _choose.bind("co_rule", int(c["id"])), "SmallButton")
		Ui.tip(b, Say.t("Rule alongside\nYou share one realm. Its rulers have to accept you first."))
		action = _track(b)
	elif kind == "ai" and _info.get("stage") == "waiting":
		action = Ui.label(Say.t("Not yet"), "Muted")
		Ui.tip(action, Say.t("The scenario begins with a new realm. Found one to start it."))
	elif kind == "ai":
		var b := Ui.button(Say.c("a realm of the computer", "Take over"), "", _choose.bind("take_over", int(c["id"])), "SmallButton")
		var rival: bool = _info.get("stage") in ["open", "running"] and not _for_two(Db.entry("scenarios", str(_info["scenario"])))
		Ui.tip(b, Say.sentences([Say.t("Take over this realm\nStep in for its AI ruler, with everything it has built."), Say.t("It stays a rival in the scenario, so there is no medal in it for you.") if rival else ""]))
		action = _track(b)
	else:
		action = Ui.label(Say.t("Owner away"), "Muted")
		Ui.tip(action, Say.t("A steward is looking after this realm until its player returns."))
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
	var name := Say.t("The realm")
	for c: Dictionary in _info.get("civs", []):
		if int(c["id"]) == civ:
			name = str(c["name"])
	show_message(Say.t("{name}: waiting for the rulers to answer. You can still choose another way in.", {name = name}), false)


func show_message(text: String, bad: bool) -> void:
	_pending.text = text
	_pending.theme_type_variation = "Bad" if bad else "Info"
	_pending.visible = true
