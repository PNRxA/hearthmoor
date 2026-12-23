class_name CulturePicker
extends VBoxContainer
## Six crests and the details of the chosen people. Remembers the choice in Settings.

var _buttons: Dictionary = {}
var _portrait: TextureRect
var _name: Label
var _leader: Label
var _desc: Label
var _effects: Rich


func _ready() -> void:
	add_theme_constant_override("separation", 8)
	var row := Ui.hbox(2)
	row.alignment = BoxContainer.ALIGNMENT_CENTER
	add_child(row)
	var i := 0
	for c: Dictionary in Db.list("cultures"):
		var id := str(c["id"])
		var b := Ui.button("", "", _pick.bind(id), "CardButton")
		b.toggle_mode = true
		b.custom_minimum_size = Vector2(64, 76)
		b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		var crest := Crest.new(64)
		crest.set_civ(id, i)
		b.add_child(crest)
		Ui.center(crest)
		Ui.tip(b, "%s\n%s" % [c["name"], c["motto"]])
		row.add_child(b)
		_buttons[id] = b
		i += 1
	var card := Ui.box("PageInsetPanel")
	card.size_flags_vertical = Control.SIZE_EXPAND_FILL
	add_child(card)
	var h := Ui.hbox(12)
	card.add_child(h)
	_portrait = Ui.img(null, 96)
	_portrait.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	h.add_child(_portrait)
	var v := Ui.vbox(2)
	v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	h.add_child(v)
	_name = Ui.label("", "Head")
	_leader = Ui.label("", "Muted")
	_desc = Ui.para("", "")
	_effects = Rich.new().wrap()
	for c: Control in [_name, _leader, _desc, _effects]:
		v.add_child(c)
	_pick(Settings.text("culture"))


func _pick(id: String) -> void:
	if Db.entry("cultures", id).is_empty():
		id = "aldermoor"
	Settings.put("culture", id)
	for k: String in _buttons:
		(_buttons[k] as Button).set_pressed_no_signal(k == id)
	var c := Db.entry("cultures", id)
	_portrait.texture = Ui.sprite("ui", "portrait/" + id)
	_name.text = str(c["name"])
	_leader.text = Say.sentences([Say.stop(str(c["leader"])), Say.quote(str(c["motto"]))])
	_desc.text = str(c["desc"])
	var lines: Array[String] = []
	for e: Dictionary in c["effects"]:
		lines.append(Ui.colored(str(e["text"]), Ui.INK_GOOD))
	_effects.set_rich("\n".join(lines))
