class_name EndingWin
extends Win
## The end of an era: who won it, how everyone fared, and what will be told about it. Then the world goes on.

const TELLING := ["era", "wonder", "deed", "conquest", "fallen", "age", "war"]

var hud: Hud
## The chronicle to read from. The latest there is, unless set before opening.
var book: Dictionary = {}
var _graph: LineGraph
var _lines: Dictionary = {}


func _init(owner_hud: Hud) -> void:
	hud = owner_hud
	super(Say.t("The End of an Era"), Vector2(1160, 680))


func build() -> void:
	Sound.sting("ending")
	var c: Dictionary = book if not book.is_empty() else Game.chronicle()
	var past: Array = c["past"]
	if past.is_empty():
		return
	var era: Dictionary = past[past.size() - 1]
	var from := int((past[past.size() - 2] as Dictionary)["ended"]) if past.size() > 1 else 0
	var until := int(era["ended"])
	var winner := hud.civ(int(era["winner"]))
	var ours: bool = int(era["winner"]) == Game.my_civ()

	# Heading: the crest between laurels.
	var crest := Crest.new(64)
	crest.set_civ(str(winner.get("culture", "aldermoor")), int(winner.get("color", 0)))
	var title := Ui.label(Say.t("The Era of {realm}", {realm = era["winner_name"]}), "Title" if str(era["winner_name"]).length() < 22 else "Head")
	var sub := Say.t("Your name is on it. People will argue about the spelling for centuries.") if ours else \
		Say.t("{realm} has given the age its name. Somebody has to do the next one.", {realm = era["winner_name"]})
	var years := (until - from) / 10800
	var words := Ui.vbox(0, [title, Ui.para(Say.sentences([Say.stop(Say.n(years, "{date}, after {n} year", "{date}, after {n} years", {date = Timeline.when(until)})), sub]), "")])
	words.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	words.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	body.add_child(Ui.hbox(14, [Ui.img(Ui.icon("laurel"), 64), crest, Ui.img(Ui.icon("laurel"), 64), words]))

	var cols := Ui.hbox(14)
	cols.size_flags_vertical = Control.SIZE_EXPAND_FILL
	body.add_child(cols)
	var left := Ui.vbox(6)
	left.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	left.size_flags_stretch_ratio = 1.7
	cols.add_child(left)
	_fill_graphs(left, c)
	_fill_lanes(left, c, until)
	var right := Ui.vbox(6)
	right.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	cols.add_child(right)
	_fill_standings(right, c, until)
	_fill_story(right, c, from, until)

	var go := Ui.button(Say.t("On to the next era"), "", close, "PrimaryButton")
	var note := Ui.para(Say.t("The world goes on, and so do you. Great deeds that can be outdone are open again. You can read all of this in the Chronicle."))
	note.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	body.add_child(Ui.hbox(14, [note, go]))


func close() -> void:
	Sound.hush_sting()
	super()


func _fill_graphs(box: VBoxContainer, c: Dictionary) -> void:
	for what: String in ["score", "population"]:
		var lines: Array[Dictionary] = []
		for l: Dictionary in c["lines"]:
			var civ := hud.civ(int(l["civ"]))
			if not civ.is_empty():
				lines.append({"civ": l["civ"], "color": civ["color"], "skip": l["skip"], "points": l[what]})
		_lines[what] = lines
	var seg := Segments.new()
	seg.add("score", Say.t("Score"), "score", "", "SmallButton")
	seg.add("population", Say.t("People"), "population", "", "SmallButton")
	seg.select("score")
	var marks: Array[int] = []
	for e: Dictionary in c["past"]:
		marks.append(int(e["ended"]))
	_graph = LineGraph.new()
	var show := func(id: String) -> void: _graph.set_lines(_lines[id] as Array[Dictionary], int(c["every"]), marks, Game.my_civ())
	seg.picked.connect(show)
	show.call("score")
	var head := Ui.label(Say.t("How everyone fared"), "Head")
	head.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	box.add_child(Ui.hbox(8, [head, seg]))
	var frame := Ui.box("PageInsetPanel", _graph)
	frame.size_flags_vertical = Control.SIZE_EXPAND_FILL
	box.add_child(frame)


func _fill_lanes(box: VBoxContainer, c: Dictionary, until: int) -> void:
	var civs: Array[Dictionary] = []
	for l: Dictionary in c["lines"]:
		var civ := hud.civ(int(l["civ"]))
		if not civ.is_empty():
			civs.append(civ)
	var lanes := Timeline.new()
	lanes.set_events(civs, (c["events"] as Array).filter(func(e: Dictionary) -> bool:
		# New towns are too many to tell apart over a whole era.
		return int(e["tick"]) <= until and e["kind"] != "town"), until)
	var scroll := Ui.scroll(lanes)
	scroll.size_flags_vertical = Control.SIZE_FILL
	# On a low screen the lanes scroll, and the way out stays in sight.
	scroll.custom_minimum_size.y = clampf(Ui.screen().y - 500.0, 2.0 * Timeline.LANE, minf(civs.size(), 6.0) * Timeline.LANE)
	box.add_child(scroll)


func _fill_standings(box: VBoxContainer, c: Dictionary, until: int) -> void:
	box.add_child(Ui.label(Say.t("When the book closed"), "Head"))
	var at := until / int(c["every"]) - 1
	var rows: Array[Dictionary] = []
	for l: Dictionary in c["lines"]:
		var civ := hud.civ(int(l["civ"]))
		var points: PackedFloat32Array = l["score"]
		if civ.is_empty() or points.is_empty():
			continue
		# Not there yet when the book closed. A line that stops before it is that of a fallen realm.
		if at < int(l["skip"]):
			continue
		var i := mini(at - int(l["skip"]), points.size() - 1)
		rows.append({"fallen": at - int(l["skip"]) >= points.size(), "civ": civ, "score": points[i], "people": (l["population"] as PackedFloat32Array)[i]})
	rows.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return float(a["score"]) > float(b["score"]))
	for r in rows.slice(0, 6):
		var civ: Dictionary = r["civ"]
		var crest := Crest.new(32)
		crest.custom_minimum_size = Vector2(24, 24)
		crest.set_civ(str(civ["culture"]), int(civ["color"]), bool(r["fallen"]))
		var name := Ui.label(str(civ["name"]), "" if int(civ["id"]) == Game.my_civ() else "Muted")
		name.clip_text = true
		name.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		box.add_child(Ui.hbox(8, [crest, name, Ui.img(Ui.icon("population"), 16), _number(float(r["people"])), Ui.img(Ui.icon("score"), 16), _number(float(r["score"]))]))


static func _number(v: float) -> Label:
	var l := Ui.label(Ui.num(v))
	l.custom_minimum_size.x = 44
	l.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	return l


## The moments worth telling, in order. Too many of one kind make way for others.
func _fill_story(box: VBoxContainer, c: Dictionary, from: int, until: int) -> void:
	box.add_child(Ui.label(Say.t("What will be told"), "Head"))
	var list := Ui.vbox(4)
	var seen: Dictionary = {}
	var ages: Dictionary = {}
	for e: Dictionary in c["events"]:
		var kind := str(e["kind"])
		if int(e["tick"]) <= from or int(e["tick"]) > until or not TELLING.has(kind):
			continue
		if kind == "age":
			# Only whoever was first.
			var age := Timeline._age_of(str(e["text"]))
			if ages.has(age):
				continue
			ages[age] = true
		seen[kind] = int(seen.get(kind, 0)) + 1
		if kind == "war" and int(seen[kind]) > 4:
			continue
		var date := Ui.label(Say.t("Year {year}", {year = str(int(e["tick"]) / 10800 + 1)}), "Muted")
		date.custom_minimum_size.x = 52
		var icon := Ui.img(Ui.icon(str(StoryPage.KINDS[kind])), 16)
		for c0: Control in [date, icon]:
			c0.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
		list.add_child(Ui.hbox(6, [date, icon, Ui.para(str(e["text"]), "")]))
	box.add_child(Ui.scroll(list))
