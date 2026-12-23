class_name ChroniclePanel
extends HudWin
## Who leads the world, where our score comes from, the wonders, our saga and the story of it all.

# translate "part of the score of a realm"
const PARTS := {
	"people": ["People", "population"], "land": ["Land", "land"], "knowledge": ["Knowledge", "knowledge"], "culture": ["Culture", "culture"],
	"wealth": ["Wealth", "wealth"], "might": ["Might", "might"], "wonders": ["Wonders", "wonders"], "prestige": ["Prestige", "prestige"],
}

var _ranks: VBoxContainer
var _score: VBoxContainer
var _wonders: VBoxContainer
var _key := ""
var _page: VBoxContainer
var _tabs: Segments
var _update := Callable()


func _init(owner_hud: Hud) -> void:
	super(owner_hud, Say.t("Chronicle"), Vector2(976, 640))


func build() -> void:
	_tabs = tabs([PackedStringArray(["realms", Say.t("Realms"), "score"]), PackedStringArray(["legacy", Say.t("Legacy"), "laurel"]),
		PackedStringArray(["story", Say.t("The story so far"), "chronicle"]), PackedStringArray(["gazette", Say.t("The gazette"), "gazette"])], open_page)
	body.add_child(_tabs)
	_page = Ui.vbox(8)
	_page.size_flags_vertical = Control.SIZE_EXPAND_FILL
	body.add_child(_page)
	Game.civs_updated.connect(refresh)
	Game.own_updated.connect(refresh)
	open_page("realms")


func open_page(id: String) -> void:
	clear(_page)
	_tabs.select(id)
	_key = ""
	match id:
		"realms":
			_realms()
			_update = _refresh_realms
		"legacy":
			var page := LegacyPage.new(hud)
			_page.add_child(page)
			_update = page.refresh
		"story":
			_page.add_child(StoryPage.new(hud))
			if not ((Game.chronicle() as Dictionary)["past"] as Array).is_empty():
				var again := Ui.button(Say.t("How the last era ended"), "crown", func() -> void: hud.open_window(EndingWin.new(hud)))
				again.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
				_page.add_child(again)
			_update = Callable()
		"gazette":
			var sheet := GazettePage.new()
			_page.add_child(sheet)
			_update = sheet.refresh
	refresh()


func refresh() -> void:
	if _update.is_valid():
		_update.call()


func _realms() -> void:
	var cols := Ui.hbox(16)
	cols.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_page.add_child(cols)
	_ranks = Ui.vbox(4)
	var left := Ui.vbox(6, [Ui.label(Say.t("Realms"), "Head"), Ui.scroll(_ranks)])
	left.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	left.size_flags_stretch_ratio = 1.3
	cols.add_child(left)
	_score = Ui.vbox(4)
	_wonders = Ui.vbox(4)
	var right := Ui.vbox(4, [Ui.label(Say.t("Our legacy"), "Head"), _score, Ui.label(Say.t("Wonders of the world"), "Head"), _wonders])
	var scroll := Ui.scroll(right)
	cols.add_child(scroll)


func _refresh_realms() -> void:
	var civs: Array[Dictionary] = []
	for c: Dictionary in Game.civs():
		civs.append(c)
	civs.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return int(a["score"]) > int(b["score"]))
	var card: Dictionary = Db.own().get("score", {})
	var key := str(card) + str(civs.map(func(c: Dictionary) -> String: return "%s%s%s%s%s" % [c["id"], c["score"], c["ruler"], c["age"], str(c["wonders"]) + str(c["laurels"])]))
	if key == _key or card.is_empty():
		return
	_key = key
	clear(_ranks)
	var best := maxf(1.0, float(civs[0]["score"])) if not civs.is_empty() else 1.0
	for i in civs.size():
		_ranks.add_child(_rank(i + 1, civs[i], best))
	clear(_score)
	var top := 1.0
	for p: String in PARTS:
		top = maxf(top, float(card[p]))
	for p: String in PARTS:
		var bar := Meter.new(8, "gold")
		bar.set_value(float(card[p]) / top)
		var name := Ui.label(Say.known(str((PARTS[p] as Array)[0]), {}, "part of the score of a realm"))
		name.custom_minimum_size.x = 74
		var value := Ui.label(Ui.num(float(card[p])))
		value.custom_minimum_size.x = 48
		value.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
		_score.add_child(Ui.hbox(8, [Ui.img(Ui.icon(str((PARTS[p] as Array)[1])), 16), name, bar, value]))
	var total := Ui.label(Say.t("In all: {n}", {n = Ui.num(float(card["total"]))}), "Muted")
	total.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	_score.add_child(total)
	clear(_wonders)
	for b: Dictionary in Db.list("buildings"):
		if str(b["category"]) == "wonder":
			_wonders.add_child(_wonder(b))


func _rank(place: int, c: Dictionary, best: float) -> Control:
	var met: bool = bool(c["met"]) or int(c["id"]) == Game.my_civ()
	var crest := Crest.new(32)
	crest.set_civ(str(c["culture"]) if met else "", int(c["color"]) if met else 15, str(c["ruler"]) == "fallen")
	var n := Ui.label(str(place), "Head")
	n.custom_minimum_size.x = 24
	n.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	var name := Ui.label(str(c["name"]))
	name.clip_text = true
	name.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var bar := Meter.new(8, "gold")
	bar.set_value(float(c["score"]) / best)
	var v := Ui.vbox(2, [name, bar])
	v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var h := Ui.hbox(8, [n, crest, v])
	if int(c["laurels"]) > 0:
		var wreath := Ui.img(Ui.icon("laurel"), 32)
		Ui.tip(wreath, Say.n(int(c["laurels"]), "{n} era bears their name", "{n} eras bear their name"))
		h.add_child(wreath)
	if met:
		var kind := Ui.img(Ui.icon(str(c["ruler"])), 16)
		Ui.tip(kind, LobbyWin.ruler(str(c["ruler"])))
		h.add_child(kind)
		var age := Ui.img(Ui.icon("age/" + str(c["age"])), 32)
		Ui.tip(age, Db.label("ages", str(c["age"])))
		h.add_child(age)
	var s := Ui.label(Ui.num(float(c["score"])) if met else "?")
	s.custom_minimum_size.x = 48
	s.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	h.add_child(s)
	return Ui.box("CardOnPanel" if int(c["id"]) == Game.my_civ() else "CardPanel", h)


func _wonder(b: Dictionary) -> Control:
	var id := str(b["id"])
	var ours: PackedInt32Array = Game.my_buildings(id)
	var state := Say.t("Not yet built")
	var look := "Dim"
	if not ours.is_empty():
		var st: Dictionary = Game.building(ours[0]).get("state", {})
		var going := str(st.get("type", "")) == "constructing"
		state = Say.t("Rising, {n}%", {n = int(float(st["value"]) * 100.0)}) if going else Say.c("a wonder", "Ours")
		look = "Amber" if going else "Good"
	else:
		var why: String = Game.building_locked_reason(id)
		if Game.civs().any(func(c: Dictionary) -> bool: return id in (c["wonders"] as Array)):
			state = Say.t("Built by another realm")
			look = "Bad"
		elif not why.is_empty():
			state = why
	# The name above its state, so that neither has to be cut.
	var words := Ui.vbox(-2, [Ui.para(str(b["name"]), ""), Ui.para(state, look)])
	words.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var row := Ui.hbox(8, [Ui.img(Ui.icon("building/" + id), 32), words])
	Ui.tip(row, Tips.building.bind(id))
	return row
