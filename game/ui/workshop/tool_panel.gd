class_name ToolPanel
extends PanelContainer
## The tools of the map editor, what the chosen one can put down, and the brush.

signal changed

## `[id, name, what it does]`, in the order of their keys.
# translate
const TOOLS: Array[Array] = [
	["ground", "Paint the ground", "Paints whatever kind of ground you choose."],
	["fill", "Fill", "Changes all the ground of one kind that hangs together."],
	["raise", "Raise the land", "Sea turns into shallows, shallows into beach, then lowland, hills and peaks."],
	["lower", "Lower the land", "Peaks turn into hills, hills into lowland, then beach, shallows and sea."],
	["river", "River", "Runs from where you press to where you let go."],
	["growth", "Woods and deposits", "Plants woods and bushes, and buries stone, clay, ore and gold."],
	["start", "Starting places", "Where realms begin. Press on one to take it away again."],
	["site", "Camps and sites", "Raider camps, ruins and other places. Press on one to take it away again."],
	["herd", "Animals", "Where a herd lives. Press on one to take it away again."],
	["clear", "Clear away", "Takes away what grows, lies or stands there. The ground stays."],
]
const WET: Array[String] = ["deep_water", "water"]
const GROWTH: Array[String] = ["forest", "pine", "palm", "berries", "reeds", "saplings", "stumps", "stone_deposit", "clay_deposit", "ore_deposit", "gold_deposit", "fish"]
# translate
const SYMMETRIES: Array[Array] = [
	["none", "No mirror", "Only where you paint."], ["left_right", "Left and right", "Whatever you do on one side happens on the other."],
	["top_bottom", "Top and bottom", "Whatever you do in one half happens in the other."], ["both", "Both ways", "One quarter of the map is copied into the other three."],
	["turned", "Turned around", "The other half is the same, turned around the middle. Fair for two."],
	["quarters", "Turned four times", "Each quarter is the same, turned around the middle. Fair for four. Only for square maps."],
]
## What the brush can grow to.
const BRUSH := 15
const PER_ROW := 5

var tool := "ground"
## What each tool puts down, by tool.
var what := {"ground": "grass", "growth": "forest", "site": "raider_camp", "herd": "deer"}
var fresh := false
var density := 60
var size_now := 5
var round_brush := true

var _tools: Dictionary = {}
var _name: Label
var _about: Label
var _choices: GridContainer
var _cards: Dictionary = {}
var _brush: Control
var _size: Stepper
var _shape := Segments.new()
var _dense: Control
var _dense_slider: HSlider
var _fresh: CheckBox
var _mirror := Segments.new()
var _mirror_name: Label
var _mirror_all: Button


func _init() -> void:
	theme_type_variation = "TipPanel"
	mouse_filter = Control.MOUSE_FILTER_STOP


func _ready() -> void:
	var v := Ui.vbox(7)
	var grid := _grid()
	for t in TOOLS:
		var id := str(t[0])
		var b := _slot("workshop/" + id if not id in ["growth", "site", "herd"] else {"growth": "feature/forest", "site": "poi/raider_camp", "herd": "beast/deer"}[id], choose.bind(id))
		Ui.tip(b, Ui.keyed.bind("%s ({slot_%d})\n%s" % [Say.known(str(t[1])), _tools.size() + 1, Say.known(str(t[2]))]))
		b.accessibility_name = Say.known(str(t[1]))
		grid.add_child(b)
		_tools[id] = b
	v.add_child(grid)
	_name = Ui.para("", "Head")
	_about = Ui.para("")
	v.add_child(Ui.vbox(-2, [_name, _about]))
	_choices = _grid()
	v.add_child(_choices)
	_fresh = Form.check(Say.t("Fresh water"), false)
	Ui.tip(_fresh, Say.t("Fresh water\nA lake or a river instead of the sea. Where nature is wild, its banks can be flooded."))
	_fresh.toggled.connect(func(on: bool) -> void:
		fresh = on
		take())
	v.add_child(_fresh)
	_dense_slider = Form.slider(density, 5, 100, 5, func(n: float) -> void:
		density = int(n)
		take())
	# The usual groove is made for parchment.
	_dense_slider.add_theme_stylebox_override("slider", ThemeBuilder.flat(Ui.DIM, 3))
	_dense = Form.row(Say.t("Density"), _dense_slider, 58)
	v.add_child(_dense)
	_size = Stepper.new(30)
	_size.stepped.connect(func(dir: int) -> void: set_brush(size_now + dir))
	_shape.add("round", "", "ping", Say.t("Round brush"), "SmallButton")
	_shape.add("square", "", "grid", Say.t("Square brush"), "SmallButton")
	for id: String in ["round", "square"]:
		_shape.button(id).add_theme_constant_override("icon_max_width", 16)
	_shape.select("round")
	_shape.picked.connect(func(id: String) -> void:
		round_brush = id == "round"
		set_brush(size_now))
	_brush = Form.row(Say.t("Brush"), Ui.hbox(6, [_size, _shape]), 58)
	v.add_child(_brush)
	v.add_child(Ui.label(Say.t("Mirror"), "Head"))
	_mirror.add_theme_constant_override("separation", 3)
	for s in SYMMETRIES:
		var b := _mirror.add(str(s[0]), "", "workshop/" + str(s[0]), "%s\n%s" % [Say.known(str(s[1])), Say.known(str(s[2]))], "ToggleButton")
		b.add_theme_constant_override("icon_max_width", 24)
		b.custom_minimum_size = Vector2(35, 36)
		b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_mirror.picked.connect(func(id: String) -> void: Workshop.set_symmetry(id))
	v.add_child(_mirror)
	_mirror_name = Ui.para("")
	v.add_child(_mirror_name)
	_mirror_all = Ui.button(Say.t("Mirror the whole map"), "", _mirror_whole, "SmallButton")
	Ui.tip(_mirror_all, Say.t("Mirror the whole map\nCopies the left or upper part over the rest, starting places and all. It can be undone."))
	v.add_child(_mirror_all)
	add_child(Ui.scroll(v))
	choose(tool)
	set_brush(size_now)


static func _grid() -> GridContainer:
	var g := GridContainer.new()
	g.columns = PER_ROW
	g.add_theme_constant_override("h_separation", 3)
	g.add_theme_constant_override("v_separation", 3)
	g.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return g


static func _slot(icon_id: String, action: Callable) -> Button:
	var b := Ui.button("", icon_id, action, "ToggleButton")
	b.toggle_mode = true
	b.custom_minimum_size = Vector2(43, 42)
	return b


static func spec(id: String) -> Array:
	for t in TOOLS:
		if t[0] == id:
			return t
	return []


## `[list of the catalogue, front of the icon, ids]` of what a tool can put down.
static func things(id: String) -> Array:
	match id:
		"ground", "fill":
			return ["terrain", "terrain/", Db.list("terrain").map(func(d: Dictionary) -> String: return str(d["id"]))]
		"growth":
			return ["features", "feature/", GROWTH]
		"site":
			return ["pois", "poi/", Db.list("pois").map(func(d: Dictionary) -> String: return str(d["id"]))]
		"herd":
			return ["beasts", "beast/", Db.list("beasts").map(func(d: Dictionary) -> String: return str(d["id"]))]
	return ["", "", []]


# --- Choosing ---------------------------------------------------------------------

func choose(id: String) -> void:
	tool = id
	for k: String in _tools:
		(_tools[k] as Button).set_pressed_no_signal(k == id)
	_name.text = Say.known(str(spec(id)[1]))
	_about.text = Say.known(str(spec(id)[2]))
	var list := things(id)
	HudWin.clear(_choices)
	_cards.clear()
	for k: String in list[2]:
		var b := _slot(str(list[1]) + k, pick.bind(k))
		b.set_meta("nav_id", k)
		Ui.tip(b, "%s\n%s" % [Db.label(str(list[0]), k), Db.entry(str(list[0]), k).get("desc", "")])
		_choices.add_child(b)
		_cards[k] = b
	_choices.visible = not _cards.is_empty()
	_dense.visible = id == "growth"
	_brush.visible = id in ["ground", "raise", "lower", "growth", "clear", "river"]
	take()


## Chooses what the tool puts down.
func pick(k: String) -> void:
	what[_kind()] = k
	take()


func _kind() -> String:
	return "ground" if tool == "fill" else tool


func chosen() -> String:
	return str(what.get(_kind(), ""))


## Tells the desk what we hold.
func take() -> void:
	var k := chosen()
	for c: String in _cards:
		(_cards[c] as Button).set_pressed_no_signal(c == k)
	_fresh.visible = _kind() == "ground" and k in WET
	Workshop.take_tool({"tool": tool, "what": k, "fresh": fresh and k in WET, "density": density})
	changed.emit()


func set_brush(size: int) -> void:
	size_now = clampi(size, 1, BRUSH)
	_size.set_text(str(size_now))
	_size.minus.disabled = size_now == 1
	_size.plus.disabled = size_now == BRUSH
	_shape.select("round" if round_brush else "square")
	Workshop.set_brush(size_now, round_brush)
	changed.emit()


## Takes up whatever lies under the pointer, to put down more of it.
func pick_up(at: Vector2i) -> String:
	var t: Dictionary = Workshop.look_at(at)
	if t.is_empty():
		return ""
	var found: Array = ["ground", str(t["terrain"]), "terrain"]
	if int(t["start"]) > 0:
		found = ["start", "", ""]
	elif t["site"] != null:
		found = ["site", str(t["site"]), "pois"]
	elif t["herd"] != null:
		found = ["herd", str(t["herd"]), "beasts"]
	elif str(t["feature"]) in GROWTH:
		found = ["growth", str(t["feature"]), "features"]
	what[found[0]] = found[1]
	if found[0] == "ground":
		fresh = bool(t["fresh"])
		_fresh.set_pressed_no_signal(fresh)
	choose(str(found[0]))
	return Db.label(str(found[2]), str(found[1])) if not str(found[2]).is_empty() else str(spec("start")[1])


## Shows what the desk says, which may have changed by a wheel.
func refresh(state: Dictionary) -> void:
	var s := str(state["symmetry"])
	if _mirror.selected != s:
		_mirror.select(s)
	_mirror.button("quarters").disabled = int(state["w"]) != int(state["h"])
	for e in SYMMETRIES:
		if e[0] == s:
			_mirror_name.text = Say.sentences([Say.stop(Say.known(str(e[1]))), Say.known(str(e[2]))])
	_mirror_all.disabled = s == "none"


func _mirror_whole() -> void:
	Workshop.mirror_map()
