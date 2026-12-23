class_name CourtPage
extends VBoxContainer
## The governors of the realm: where they serve, how they are doing, and what they want.
##
## Experience and loyalty creep up all the time. They move the bars on a card; the card itself is only replaced when
## something else about its governor changes, and never while its list of towns is open.

var _hud: Hud
var _list: VBoxContainer
var _title: Label
var _offer: Button
var _none: Label
## By governor: `{key, box, grow, level, mood, heart, days, post, go}`, and `yes`, `price` and `cost` with a plea.
var _cards: Dictionary = {}
## The governor whose dismissal was asked for once.
var _armed := -1


func _init(hud: Hud) -> void:
	_hud = hud
	size_flags_vertical = Control.SIZE_EXPAND_FILL
	add_theme_constant_override("separation", 8)
	_title = Ui.label("", "Head")
	_title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_offer = Ui.button("", "governor", func() -> void: _hud.open_window(GovernorWin.new()))
	_offer.add_theme_constant_override("icon_max_width", 16)
	add_child(Ui.hbox(8, [_title, _offer]))
	add_child(Ui.para(Say.t("A governor changes what one town makes, and how the people who live there feel. There is a chair for every town, and one for somebody in waiting. They learn on the job.")))
	_none = Ui.para(Say.t("Nobody yet. Once a village has a name for itself, people turn up at the hall and offer to help. Some of them do."), "")
	_none.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_list = Ui.vbox(8, [_none])
	add_child(Ui.scroll(_list))


func refresh() -> void:
	var l := Life.own()
	var all: Array = l.get("governors", [])
	_title.text = Say.t("Governors: {n} of {seats} chairs", {n = all.size(), seats = int(l.get("seats", 1))})
	var waiting := not (l.get("candidates", []) as Array).is_empty()
	_offer.visible = waiting
	if waiting:
		Ui.set_text(_offer, Say.t("Three would like to serve ({time})", {time = Ui.ticks(float(l["candidates_ticks"]))}))
	_none.visible = all.is_empty()
	var posts := str((l.get("towns", []) as Array).map(func(t: Dictionary) -> Array:
		return [t["town"], Life.town_name(int(t["town"])), Life.governor_of(int(t["town"])).get("id")]))
	var there: Dictionary = {}
	for i in all.size():
		var g: Dictionary = all[i]
		var id := int(g["id"])
		there[id] = true
		var plea: Variant = g["plea"]
		var key := str([g["level"], g["town"], g["local"], g["realm"], (plea as Dictionary)["plea"] if plea != null else "", posts])
		var old: Dictionary = _cards.get(id, {})
		var choosing: bool = not old.is_empty() and (old["post"] as OptionButton).get_popup().visible
		if old.is_empty() or (str(old["key"]) != key and not choosing):
			var card := _card(g)
			card["key"] = key
			_list.add_child(card["box"] as Control)
			if not old.is_empty():
				_drop(old)
			_cards[id] = card
		_list.move_child(_cards[id]["box"] as Control, i)
		_dress(_cards[id] as Dictionary, g)
	for id: int in _cards.keys():
		if not there.has(id):
			_drop(_cards[id] as Dictionary)
			_cards.erase(id)


func _drop(card: Dictionary) -> void:
	var box: Control = card["box"]
	_list.remove_child(box)
	box.queue_free()


## Brings everything that moves up to date.
func _dress(c: Dictionary, g: Dictionary) -> void:
	(c["grow"] as Meter).set_value(float(g["progress"]))
	var loyalty := int(g["loyalty"])
	var mood: Meter = c["mood"]
	mood.set_value(loyalty / 100.0)
	mood.fill = "green" if loyalty >= 50 else ("gold" if loyalty >= 25 else "red")
	(c["days"] as Label).text = Say.n(int(g["days_served"]), "{n} day served", "{n} days served")
	Ui.set_text(c["go"] as Button, Say.t("Really?") if _armed == int(g["id"]) else Say.t("Dismiss"))
	if c.has("yes") and g["plea"] != null:
		(c["yes"] as Button).disabled = not Game.can_afford(c["cost"] as Dictionary)
		(c["price"] as Tokens).set_cost(c["cost"] as Dictionary)


func _card(g: Dictionary) -> Dictionary:
	var id := int(g["id"])
	var about := Db.entry("governor_traits", str(g["trait"]))
	var kind := Ui.hbox(6, [Ui.img(Ui.icon("trait/" + str(g["trait"])), 16), Ui.label(str(about["name"]), "Gold")])
	Ui.tip(kind, "%s\n%s%s" % [about["name"], Ui.colored(str(about["desc"]), Ui.MUTED), Life.reach_tip(g)])
	var grow := Meter.new(8, "blue")
	grow.custom_minimum_size.x = 60
	var level := Ui.hbox(6, [Life.studs(int(g["level"]), 5), grow])
	Ui.tip(level, Say.t("Level {level} of 5\nTime in office brings the next one. What a governor is good at grows with it.", {level = int(g["level"])}))
	var who := Ui.vbox(2, [Ui.label(str(g["name"]), "Head"), Ui.hbox(12, [kind, level]), Ui.para(str(g["quirk"]))])
	who.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	who.size_flags_stretch_ratio = 1.5
	var does := Rich.new().wrap()
	does.set_rich(Life.reach(g))
	does.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var post := _post(id, g["town"])
	var mood := Meter.new(8, "green")
	var heart := Ui.hbox(6, [Ui.img(Ui.icon("happiness"), 16), mood])
	Ui.tip(heart, func() -> String:
		var now := (Life.own().get("governors", []) as Array).filter(func(o: Dictionary) -> bool: return int(o["id"]) == id)
		return Say.t("Loyalty: {n}\nRises when you listen, falls when you do not. A governor with none left resigns.", {n = int((int((now[0] as Dictionary)["loyalty"]) if not now.is_empty() else 0))}))
	var go := Ui.button(Say.t("Dismiss"), "", _dismiss.bind(id), "SmallButton")
	var days := Ui.label("", "Muted")
	var duty := Ui.vbox(5, [post, heart, Ui.hbox(8, [days, Ui.spacer(), go])])
	duty.custom_minimum_size.x = 210
	var px := 96.0 if Ui.screen().x >= 1000.0 else 64.0
	var v := Ui.vbox(6, [Ui.hbox(12, [Life.portrait(int(g["face"]), px), who, does, duty])])
	var card := {"box": Ui.box("CardPanel", v), "grow": grow, "mood": mood, "days": days, "post": post, "go": go}
	if g["plea"] != null:
		_plea(v, card, id, str((g["plea"] as Dictionary)["plea"]))
	return card


## Where they serve.
func _post(id: int, now: Variant) -> OptionButton:
	var post := OptionButton.new()
	post.focus_mode = Control.FOCUS_ACCESSIBILITY
	post.accessibility_name = Say.t("Where they serve")
	post.set_meta("nav_id", "post %d" % id)
	Ui.clip(post)
	post.add_item(Say.t("In waiting"), 0)
	var towns: Array = Life.own().get("towns", [])
	for i in towns.size():
		var town := int((towns[i] as Dictionary)["town"])
		var other := Life.governor_of(town)
		var taken: bool = not other.is_empty() and int(other["id"]) != id
		var name := Life.town_name(town)
		# translators: Whoever governs this town already changes places with the one who is sent there.
		post.add_item(Say.t("{town} (swap)", {town = name}) if taken else name, i + 1)
		if now != null and int(now) == town:
			post.select(i + 1)
	post.item_selected.connect(func(n: int) -> void:
		Game.command("assign_governor", {"governor": id, "town": null if n == 0 else int((towns[n - 1] as Dictionary)["town"])}))
	return post


func _plea(box: VBoxContainer, card: Dictionary, id: int, plea_id: String) -> void:
	var plea := Db.entry("pleas", plea_id)
	var text := Ui.para(Say.quote(str(plea["desc"])), "")
	var price := Tokens.new(true)
	var yes := Ui.button(Say.t("Grant it"), "check", func() -> void: Game.command("answer_plea", {"governor": id, "grant": true}), "SmallButton")
	var no := Ui.button(Say.t("Refuse"), "cross", func() -> void: Game.command("answer_plea", {"governor": id, "grant": false}), "SmallButton")
	for b: Button in [yes, no]:
		b.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var words := Ui.vbox(0, [Ui.para(Say.t("Asks for: {what}", {what = plea["name"]}), "Amber"), text])
	words.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	box.add_child(Ui.box("PageInsetPanel", Ui.hbox(8, [Ui.img(Ui.icon("plea/" + plea_id), 16), words, price, yes, no])))
	card["yes"] = yes
	card["price"] = price
	card["cost"] = plea["cost"]


func _dismiss(id: int) -> void:
	if _armed == id:
		_armed = -1
		Game.command("dismiss_governor", {"governor": id})
		return
	_armed = id
	refresh()
	get_tree().create_timer(3.0).timeout.connect(func() -> void:
		if _armed == id:
			_armed = -1
			refresh())
