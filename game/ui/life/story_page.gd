class_name StoryPage
extends VBoxContainer
## The chronicle of the world: graphs, a timeline, and what was written down.

const KINDS := {"founded": "home", "town": "town", "age": "time", "wonder": "wonders", "war": "war", "peace": "peace", "conquest": "attack", "fallen": "fallen",
	"deed": "laurel", "governor": "governor", "feast": "festival", "era": "crown", "faith": "faith", "agent": "agent", "people": "folk", "wild": "wild"}
## Written lines shown at most, latest first.
const LINES := 120

var _hud: Hud
var _what := "score"
var _graph: LineGraph
var _legend: HFlowContainer
var _lanes: Timeline
var _text: VBoxContainer
var _seg: Segments
var _written := "-"


func _init(hud: Hud) -> void:
	_hud = hud
	size_flags_vertical = Control.SIZE_EXPAND_FILL
	add_theme_constant_override("separation", 6)
	_seg = Segments.new()
	_seg.add("score", Say.t("Score"), "score", "", "SmallButton")
	_seg.add("population", Say.t("People"), "population", "", "SmallButton")
	_seg.select(_what)
	_seg.picked.connect(func(id: String) -> void:
		_what = id
		refresh())
	_legend = HFlowContainer.new()
	_legend.add_theme_constant_override("h_separation", 12)
	_legend.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_legend.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	add_child(Ui.hbox(12, [_seg, _legend]))
	_graph = LineGraph.new()
	_graph.size_flags_stretch_ratio = 1.1
	var frame := Ui.box("PageInsetPanel", _graph)
	frame.size_flags_vertical = Control.SIZE_EXPAND_FILL
	frame.size_flags_stretch_ratio = 1.1
	add_child(frame)
	_lanes = Timeline.new()
	_text = Ui.vbox(2)
	add_child(Ui.scroll(Ui.vbox(8, [_lanes, _text])))
	Game.chronicle_updated.connect(refresh)
	refresh()


func refresh() -> void:
	var c: Dictionary = Game.chronicle()
	var mine: int = Game.my_civ()
	var shown: Array[Dictionary] = []
	var lines: Array[Dictionary] = []
	for l: Dictionary in c["lines"]:
		var civ := _hud.civ(int(l["civ"]))
		if civ.is_empty():
			continue
		shown.append(civ)
		lines.append({"civ": l["civ"], "color": civ["color"], "skip": l["skip"], "points": l[_what]})
	var marks: Array[int] = []
	for e: Dictionary in c["past"]:
		marks.append(int(e["ended"]))
	_graph.set_lines(lines, int(c["every"]), marks, mine)
	HudWin.clear(_legend)
	for civ in shown:
		var chip := ColorRect.new()
		chip.color = Ui.banner(int(civ["color"]), 2)
		chip.custom_minimum_size = Vector2(12, 12)
		chip.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		_legend.add_child(Ui.hbox(4, [chip, Ui.label(str(civ["name"]), "" if int(civ["id"]) == mine else "Muted")]))
	var events: Array = c["events"]
	_lanes.set_events(shown, events, int(Game.world().get("tick", 1)))
	var written := "%d %s" % [events.size(), str((events[events.size() - 1] as Dictionary)["tick"]) if not events.is_empty() else ""]
	if written == _written:
		return
	_written = written
	HudWin.clear(_text)
	var n := 0
	for i in range(events.size() - 1, -1, -1):
		var e: Dictionary = events[i]
		var date := Ui.label(Timeline.when(int(e["tick"])), "Muted")
		date.custom_minimum_size.x = 150
		_text.add_child(Ui.hbox(8, [date, Ui.img(Ui.icon(str(KINDS.get(e["kind"], "info"))), 16), Ui.para(str(e["text"]), "")]))
		n += 1
		if n >= LINES:
			break
	if events.is_empty():
		_text.add_child(Ui.para(Say.t("Nothing has been written down yet.")))
