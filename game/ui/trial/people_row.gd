class_name PeopleRow
extends HBoxContainer
## The six peoples as a row of small banners. Remembers the choice in Settings, like the larger picker.

var _buttons: Dictionary = {}


func _ready() -> void:
	add_theme_constant_override("separation", 3)
	var i := 0
	for c: Dictionary in Db.list("cultures"):
		var id := str(c["id"])
		var b := Ui.button("", "", _pick.bind(id), "CardButton")
		b.toggle_mode = true
		b.custom_minimum_size = Vector2(44, 44)
		var crest := Crest.new(32)
		crest.set_civ(id, i)
		b.add_child(crest)
		Ui.center(crest)
		Ui.tip(b, "%s\n%s\n---\n%s" % [c["name"], c["desc"], "\n".join((c["effects"] as Array).map(func(e: Dictionary) -> String: return Ui.colored(str(e["text"]), Ui.GOOD)))])
		add_child(b)
		_buttons[id] = b
		i += 1
	_pick(Settings.text("culture"))


func _pick(id: String) -> void:
	Settings.put("culture", id)
	for k: String in _buttons:
		(_buttons[k] as Button).set_pressed_no_signal(k == id)
