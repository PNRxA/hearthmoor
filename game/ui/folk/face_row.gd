class_name FaceRow
extends VBoxContainer
## Who lives or works in a building, face by face.

const ASK_SECS := 4.0

var _hud: Hud
var _title: Label
var _faces: HFlowContainer
var _id := -1
var _wait := 0.0
var _key := ""


func _init(hud: Hud) -> void:
	_hud = hud
	add_theme_constant_override("separation", 2)
	_title = Ui.label("", "Muted")
	_faces = HFlowContainer.new()
	_faces.add_theme_constant_override("h_separation", 2)
	_faces.add_theme_constant_override("v_separation", 2)
	add_child(_title)
	add_child(_faces)
	visible = false


## Called several times a second. `id` is -1 for places without people.
func show_place(id: int, home: bool) -> void:
	if id != _id:
		_id = id
		_wait = 0.0
		_key = ""
	if id < 0:
		visible = false
		return
	_wait -= 0.2
	if _wait <= 0.0:
		_wait = ASK_SECS
		Game.ask_people(id)
	var all: Array = Game.people_at(id)
	visible = not all.is_empty()
	var key := str(all.map(func(p: Dictionary) -> Array: return [p["id"], p["face"]])) + str(home)
	if key == _key:
		return
	_key = key
	_title.text = "Look inside" if home else "At work here"
	HudWin.clear(_faces)
	for p: Dictionary in all:
		_faces.add_child(Folk.face(_hud, p, "%s\n%s" % [p["name"], "Aged %d" % int(p["age"]) if int(p["age"]) > 0 else "Not a year old"]))
	_hud.layout.call_deferred()
