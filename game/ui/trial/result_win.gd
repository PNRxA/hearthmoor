class_name ResultWin
extends Win
## How a scenario ended: the medal, the numbers behind it, and what to do now. The world goes on underneath.

var hud: Hud
var _t: Dictionary
var _record: bool
## The best there was before this game.
var _before: Dictionary
## Our last town is gone, so there is nothing to play on with.
var _fallen := false


func _init(owner_hud: Hud, t: Dictionary, record: bool, before: Dictionary) -> void:
	hud = owner_hud
	_t = t
	_record = record
	_before = before
	_fallen = owner_hud._fallen
	super(str(Trials.def(str(t["scenario"]))["name"]), Vector2(940, 640))
	closable = not _fallen


func build() -> void:
	var id := str(_t["scenario"])
	var d := Trials.def(id)
	var open_end := str(d["contest"]) == "none"
	var got := Trials.MEDALS.find(str(_t["medal"]))
	Sound.play("victory" if got == 2 else ("deed" if got >= 0 else "notice_warning"))
	var all := Ui.vbox(12)

	# The verdict.
	var title := Ui.label("%s!" % Db.label("medals", str(_t["medal"])) if got >= 0 else (Say.t("The story is told") if open_end else Say.t("No medal this time")), "Title")
	var verdict := Ui.vbox(4, [title, Ui.para(str((d["endings"] as Array)[got + 1]), "")])
	if _fallen:
		verdict.add_child(Ui.para(Say.t("Your last town is gone and your people have taken to the roads.")))
	verdict.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	verdict.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var head := Ui.hbox(16, [Trials.picture(id)])
	if got >= 0:
		head.add_child(Ui.img(Ui.icon("medal/" + Trials.MEDALS[got]), 64))
	head.add_child(verdict)
	all.add_child(head)

	var narrow := Ui.screen().x < Ui.em(800.0)
	var cols: BoxContainer = Ui.vbox(16) if narrow else Ui.hbox(16)
	cols.size_flags_vertical = Control.SIZE_EXPAND_FILL
	var left := Ui.vbox(6)
	left.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	left.add_child(Ui.label(Say.t("The reckoning"), "Head"))
	for line: Array in _facts(d):
		var value := Ui.para(str(line[2]), "Label")
		value.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
		value.size_flags_stretch_ratio = 1.6
		left.add_child(Ui.hbox(8, [Ui.img(Ui.icon(str(line[0])), 16), Ui.para(str(line[1])), value]))
	left.add_child(Ui.spacer())
	left.add_child(ScenarioWin.medals(d, got))
	cols.add_child(left)
	var right := Ui.vbox(6)
	right.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	right.size_flags_stretch_ratio = 1.2
	_graph(right, d)
	cols.add_child(right)
	all.add_child(cols)
	body.add_child(Ui.scroll(all))

	var row := Ui.hbox(10)
	row.alignment = BoxContainer.ALIGNMENT_CENTER
	if not _fallen:
		row.add_child(Ui.button(Say.t("Play on"), "play", close, "PrimaryButton"))
	if Game.is_hosting() and not hud.trial_run:
		row.add_child(Ui.button(Say.t("Try again"), "rotate", func() -> void:
			Trials.again = id if id != Trials.ADDED else ScenarioWin.MADE + "?" + str(d["name"])
			hud.leave_requested.emit(), "PrimaryButton" if _fallen else ""))
	if _fallen:
		var stay := Ui.button(Say.t("Start afresh here"), "town", func() -> void: hud.afresh_requested.emit(), "" if Game.is_hosting() else "PrimaryButton")
		Ui.tip(stay, Say.t("Start afresh here\nFound a new realm in this world and play along. The scenario is over for you."))
		row.add_child(stay)
	row.add_child(Ui.button(Say.t("Leave"), "exit", func() -> void: hud.leave_requested.emit()))
	body.add_child(row)
	if hud.trial_run:
		var trying := Ui.para(Say.t("This was only a trial, so the result does not count."))
		trying.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		body.add_child(trying)
	if Game.is_hosting() and Game.players().size() > 1:
		var note := Ui.para(Say.t("Trying again or leaving closes this world for everyone. It is saved for next time."))
		note.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		body.add_child(note)


## `[icon, what, how much]`
func _facts(d: Dictionary) -> Array[Array]:
	var own := Db.own()
	# translators: above a time
	var out: Array[Array] = [["time", Say.t("It took"), Ui.ticks(float(_t["elapsed"]))]]
	if str(d["contest"]) != "none":
		# translators: above a number, such as "120 gold from trade"
		out.push_front(["objectives", Say.t("You reached"), Trials.tally(d, int(_t["value"]))])
	if _t["other"] is Dictionary:
		var o: Dictionary = _t["other"]
		out.append(["players", str(o["name"]), Trials.tally(d, int(o["value"]), true)])
	if str(d["tally"]) != "people":
		out.append(["population", Say.t("Your people"), str(int(own["population"]))])
	out.append(["score", Say.t("Score of your realm"), Ui.num(float((own["score"] as Dictionary)["total"]))])
	if _record and not _before.is_empty():
		out.append(["laurel", Say.t("Better than ever before"), Say.t("before: {result}", {result = Trials.best_text(d, _before)})])
	elif _record:
		out.append(["laurel", Say.t("First time to the end"), Say.t("Well done") if _t["medal"] != null else Say.t("A beginning")])
	elif not _before.is_empty():
		out.append(["laurel", Say.t("Your best"), Trials.best_text(d, _before)])
	return out


func _graph(box: VBoxContainer, d: Dictionary) -> void:
	var people := str(d["tally"]) in ["people", "least_people"]
	box.add_child(Ui.label(Say.t("People over time") if people else Say.t("How everyone fared"), "Head"))
	var c: Dictionary = Game.chronicle()
	var lines: Array[Dictionary] = []
	for l: Dictionary in c["lines"]:
		var civ := hud.civ(int(l["civ"]))
		if not civ.is_empty():
			lines.append({"civ": l["civ"], "color": civ["color"], "skip": l["skip"], "points": l["population" if people else "score"]})
	var graph := LineGraph.new()
	graph.custom_minimum_size.y = 170
	graph.set_lines(lines, int(c["every"]), [] as Array[int], Game.my_civ())
	var frame := Ui.box("PageInsetPanel", graph)
	frame.size_flags_vertical = Control.SIZE_EXPAND_FILL
	box.add_child(frame)
