class_name ChroniclePanel
extends HudWin
## Who leads the world, where our score comes from, and the wonders.

const PARTS := {
	"people": ["people", "population"], "land": ["Land", "land"], "knowledge": ["Knowledge", "knowledge"], "culture": ["Culture", "culture"],
	"wealth": ["Wealth", "wealth"], "might": ["Might", "might"], "wonders": ["Wonders", "wonders"],
}

var _ranks: VBoxContainer
var _score: VBoxContainer
var _wonders: VBoxContainer
var _key := ""


func _init(owner_hud: Hud) -> void:
	super(owner_hud, "Chronicle", Vector2(976, 580))


func build() -> void:
	var cols := Ui.hbox(16)
	cols.size_flags_vertical = Control.SIZE_EXPAND_FILL
	body.add_child(cols)
	_ranks = Ui.vbox(4)
	var left := Ui.vbox(6, [Ui.label("Realms", "Head"), Ui.scroll(_ranks)])
	left.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	left.size_flags_stretch_ratio = 1.3
	cols.add_child(left)
	_score = Ui.vbox(4)
	_wonders = Ui.vbox(4)
	var right := Ui.vbox(4, [Ui.label("Our legacy", "Head"), _score, Ui.label("Wonders of the world", "Head"), _wonders])
	var scroll := Ui.scroll(right)
	cols.add_child(scroll)
	Game.civs_updated.connect(refresh)
	Game.own_updated.connect(refresh)
	refresh()


func refresh() -> void:
	var civs: Array[Dictionary] = []
	for c: Dictionary in Game.civs():
		civs.append(c)
	civs.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return int(a["score"]) > int(b["score"]))
	var card: Dictionary = Db.own().get("score", {})
	var key := str(card) + str(civs.map(func(c: Dictionary) -> String: return "%s%s%s%s%s" % [c["id"], c["score"], c["ruler"], c["age"], c["wonders"]]))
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
		var name := Ui.label(p.capitalize())
		name.custom_minimum_size.x = 74
		var value := Ui.label(Ui.num(float(card[p])))
		value.custom_minimum_size.x = 48
		value.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
		_score.add_child(Ui.hbox(8, [Ui.img(Ui.icon(str((PARTS[p] as Array)[1])), 16), name, bar, value]))
	var total := Ui.label("%s in all" % Ui.num(float(card["total"])), "Muted")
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
	if met:
		var kind := Ui.img(Ui.icon(str(c["ruler"])), 16)
		Ui.tip(kind, str(LobbyWin.RULER_TEXT[str(c["ruler"])]))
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
	var state := "Not yet built"
	var look := "Dim"
	if not ours.is_empty():
		var st: Dictionary = Game.building(ours[0]).get("state", {})
		var going := str(st.get("type", "")) == "constructing"
		state = "Rising, %d%%" % int(float(st["value"]) * 100.0) if going else "Ours"
		look = "Amber" if going else "Good"
	else:
		var why: String = Game.building_locked_reason(id)
		if why.contains("nother realm"):
			state = "Built by another realm"
			look = "Bad"
		elif not why.is_empty():
			state = why
	var name := Ui.label(str(b["name"]))
	name.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	name.clip_text = true
	var row := Ui.hbox(8, [Ui.img(Ui.icon("building/" + id), 32), name, Ui.label(state, look)])
	Ui.tip(row, Tips.building.bind(id))
	return row
