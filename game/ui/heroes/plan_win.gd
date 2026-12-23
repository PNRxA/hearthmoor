class_name PlanWin
extends Win
## Who goes to a place, and what they take along. Also for joining an expedition of friends, who have packed already.

## A site or a way from `Game.heroes()`, or `{quest, depth, join, party}`.
var _place: Dictionary
var _join := -1
var _party: Array[int] = []
var _kit: Array[String] = []
var _open := true
var _heroes: Dictionary = {}
var _kits: Dictionary = {}
var _cost: Tokens
var _why: Label
var _go: Button
var _band: CardFlow
var _band_key := "-"


func _init(place: Dictionary) -> void:
	_place = place
	_join = int(place.get("join", -1))
	super(Db.label("quests", str(place["quest"])), Vector2(820, 600))


func build() -> void:
	var q := Db.entry("quests", str(_place["quest"]))
	var need := Rich.new().wrap()
	need.set_rich(Say.t("What counts for most there: {crafts}", {crafts = ", ".join((q["crafts"] as Array).map(func(c: String) -> String: return "[i craft/%s] %s" % [c, Db.label("crafts", c)]))}))
	var facts := Ui.hbox(8, [Life.studs(int(_place["depth"]), 3), Ui.para(Heroes.depth(int(_place["depth"])))])
	var words := Ui.vbox(2, [Ui.para(str(q["desc"]), ""), facts, need])
	words.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var all := Ui.vbox(8, [Ui.hbox(12, [Ui.img(Ui.icon("quest/" + str(_place["quest"])), 64), words])])
	if _place.has("way"):
		facts.add_child(Ui.img(Ui.icon("time"), 16))
		var far := Ui.label(Say.t("Time to get there: {time}", {time = Ui.ticks(float(_place["way"]))}), "Muted")
		facts.add_child(far)
	var most := int(Heroes.rules()["party"])
	if _join >= 0:
		most = mini(most, int(Heroes.rules()["joint"]) - (_place["party"] as Array).size())
		all.add_child(Ui.hbox(8, [Ui.label(Say.t("Already going"), "Muted"), Heroes.faces(_place["party"] as Array)]))
	all.add_child(Ui.para(Say.t("Who goes? Up to {n}", {n = int(most)}) if most > 1 else Say.t("Who goes?"), "Head"))
	_band = CardFlow.new(Ui.em(230.0), 3)
	all.add_child(_band)
	if _join < 0:
		all.add_child(Ui.para(Say.t("What do they pack? Up to {n}", {n = int(Heroes.rules()["kit"])}), "Head"))
		var kits := CardFlow.new(Ui.em(230.0), 3)
		for k: Dictionary in Db.list("kits"):
			kits.add_child(_kit_card(k))
		all.add_child(kits)
		if Heroes.has_allies():
			var ask := CheckBox.new()
			ask.text = Say.t("Wait a minute, in case friends want to join")
			ask.button_pressed = _open
			ask.toggled.connect(func(on: bool) -> void: _open = on)
			Ui.tip(ask, Say.t("Company\nHeroes of one allied realm may come along. Both realms get about two thirds of what one would have found alone."))
			all.add_child(ask)
	body.add_child(Ui.scroll(all))
	_cost = Tokens.new(true)
	_why = Ui.para("", "Bad")
	_go = Ui.button(Say.t("Join them") if _join >= 0 else Say.t("Set out"), "expedition", _send, "PrimaryButton")
	body.add_child(Ui.hbox(12, [_cost, _why, _go]))
	Game.heroes_updated.connect(refresh)
	Game.own_updated.connect(refresh)
	refresh()


func _hero_card(h: Dictionary) -> Button:
	var id := int(h["id"])
	var name := Ui.para(str(h["name"]), "")
	var state := Ui.para(Heroes.state(h) if str(h["post"]) != "home" or Heroes.hurt(h) else Heroes.rank(h),
		"Bad" if Heroes.hurt(h) else "Muted")
	var v := Ui.vbox(0, [name, state, Heroes.crafts(h["crafts"] as Dictionary, Db.entry("quests", str(_place["quest"]))["crafts"] as Array)])
	v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var b := Heroes.card(Ui.hbox(8, [Ui.img(Folk.head(int(h["face"])), 48), v]), func() -> void:
		if id in _party:
			_party.erase(id)
		else:
			_party.append(id)
		refresh())
	b.toggle_mode = true
	b.disabled = str(h["post"]) != "home" or Heroes.hurt(h)
	b.accessibility_name = Say.many([h["name"], Heroes.state(h)])
	b.set_meta("nav_id", "goes %d" % id)
	_heroes[id] = b
	return b


func _kit_card(k: Dictionary) -> Button:
	var id := str(k["id"])
	var v := Ui.vbox(-2, [Ui.para(str(k["name"]), ""), Ui.para(str(k["gain"]))])
	v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var b := Heroes.card(Ui.hbox(8, [Ui.img(Ui.icon("kit/" + id), 32), v]), func() -> void:
		if id in _kit:
			_kit.erase(id)
		elif _kit.size() < int(Heroes.rules()["kit"]):
			_kit.append(id)
		refresh())
	b.toggle_mode = true
	b.set_meta("nav_id", "kit " + id)
	Ui.tip(b, "%s\n%s" % [k["name"], Ui.colored(str(k["desc"]), Ui.MUTED)])
	_kits[id] = b
	return b


func refresh() -> void:
	var o := Heroes.own()
	if _join >= 0 and Heroes.find("invites", "id", _join).is_empty() or _join < 0 and _place.has("at") and Heroes.find("sites", "id", _place["id"]).is_empty():
		# They have left without us, or the place is gone.
		close.call_deferred()
		return
	var all: Array = o["heroes"]
	_party.assign(_party.filter(func(id: int) -> bool:
		var h := Heroes.hero(id)
		return not h.is_empty() and str(h["post"]) == "home" and not Heroes.hurt(h)))
	var key := str(all.map(func(h: Dictionary) -> Array: return [h["id"], h["post"], Heroes.hurt(h), h["crafts"], h["level"]]))
	if key != _band_key:
		_band_key = key
		_heroes.clear()
		HudWin.clear(_band)
		for h: Dictionary in all:
			_band.add_child(_hero_card(h))
	for id: int in _heroes:
		(_heroes[id] as Button).set_pressed_no_signal(id in _party)
	for id: String in _kits:
		var b: Button = _kits[id]
		b.set_pressed_no_signal(id in _kit)
		b.disabled = not id in _kit and _kit.size() >= int(Heroes.rules()["kit"])
	var ids: Array[int] = []
	ids.assign(_party)
	var cost: Dictionary = Game.trip_cost(str(_place["quest"]), int(_place["depth"]), ids, _kit)
	_cost.set_cost(cost if not _party.is_empty() else {})
	_why.text = _refusal(cost)
	_go.disabled = not _why.text.is_empty()


func _refusal(cost: Dictionary) -> String:
	var most := int(Heroes.rules()["party"])
	if _join >= 0:
		most = mini(most, int(Heroes.rules()["joint"]) - (_place["party"] as Array).size())
	if (Heroes.own()["heroes"] as Array).is_empty():
		return Say.t("You have no heroes yet.")
	if _party.is_empty():
		return Say.t("Choose who goes.")
	if _party.size() > most:
		return Say.t("That is one too many.") if _party.size() == most + 1 else Say.t("That is too many.")
	# It takes that many together, and whoever asks for company has seen to it already.
	if _join < 0 and str(_place["quest"]) == "first_fire":
		var level := int(Heroes.rules()["fire_level"])
		if _party.size() < int(Heroes.rules()["fire_party"]):
			return Say.t("It takes {n} heroes to look for the First Fire.", {n = int(Heroes.rules()["fire_party"])})
		if not _party.any(func(id: int) -> bool: return int(Heroes.hero(id)["level"]) >= level):
			return Say.t("One of them must have reached level {n}.", {n = int(level)})
	return "" if Game.can_afford(cost) else Say.t("You cannot pay for that yet.")


func _send() -> void:
	if _join >= 0:
		Game.command("join_expedition", {"trip": _join, "heroes": _party})
	else:
		Game.command("send_expedition", {"quest": str(_place["quest"]), "site": _place.get("id"), "heroes": _party, "kit": _kit, "open": _open and Heroes.has_allies()})
	close()
