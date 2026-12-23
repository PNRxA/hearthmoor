class_name OverlayMenu
extends PanelContainer
## Map overlays: fertility, borders, workers, faiths and the reach of each service.

var current := ""
var _hud: Hud
var _picks: Dictionary = {}


func _init(hud: Hud) -> void:
	_hud = hud


func _ready() -> void:
	var grid := GridContainer.new()
	grid.columns = 5
	grid.add_theme_constant_override("h_separation", 2)
	grid.add_theme_constant_override("v_separation", 2)
	add_child(grid)
	_add(grid, "fertility", "fertility", Say.t("Fertility\nWhere farms and pastures do best."))
	_add(grid, "borders", "land", Say.t("Borders\nWho claims which land."))
	_add(grid, "workers", "workers", Say.t("Workers\nWhich workplaces are short of hands."))
	_add(grid, "faith", "faith", _faith_tip)
	for s: Dictionary in Db.list("services"):
		_add(grid, "service:" + str(s["id"]), "service/" + str(s["id"]), "%s\n%s" % [s["name"], Say.sentences([Say.t("Which houses it reaches."), s["desc"]])])
	visible = false


func _add(grid: Control, id: String, icon_id: String, tip: Variant) -> void:
	var b := Ui.button("", icon_id, func() -> void: choose("" if current == id else id), "IconButton")
	b.toggle_mode = true
	Ui.tip(b, tip)
	grid.add_child(b)
	_picks[id] = b


func choose(id: String) -> void:
	current = id
	for k: String in _picks:
		(_picks[k] as Button).set_pressed_no_signal(k == id)
	_hud.view.set_overlay(id)


## Doubles as the key to the colours.
func _faith_tip() -> String:
	var t := Say.t("Faiths\nWhat the towns you have seen believe.")
	for c: Dictionary in Creed.own().get("creeds", []):
		var id := str(c["faith"])
		t += "\n[i faith/%s] %s" % [id, Ui.colored(Db.label("faiths", id), Creed.color(id).lightened(0.15))]
	return t
