class_name ExtrasPage
extends VBoxContainer
## The part of a new world that players have made themselves: a map to play on, and mods.

signal map_picked(id: String)

var map := ""
var _maps: Array[Dictionary] = []
var _list := OptionButton.new()
var _picture := TextureRect.new()
var _about: Label
var _boxes: Dictionary = {}


func _init() -> void:
	add_theme_constant_override("separation", 8)


## Reads what there is. Done only when somebody turns to this page, because every map is a file to be read.
func fill() -> void:
	if _about != null:
		return
	for e: Dictionary in Workshop.list("map"):
		if (e["problems"] as Array).is_empty():
			_maps.append(e)
	var mods: Array[Dictionary] = []
	for e: Dictionary in Workshop.list("mod"):
		if (e["problems"] as Array).is_empty():
			mods.append(e)
			for m: Dictionary in e["maps"]:
				_maps.append({"id": m["id"], "name": m["name"], "about": Say.t("From the mod {name}.", {name = e["name"]}), "starts": Workshop.starts_of(str(m["id"]))})
	_list.focus_mode = Control.FOCUS_ACCESSIBILITY
	_list.clip_text = true
	_list.add_item(Say.t("Made by chance"))
	for e in _maps:
		_list.add_item(str(e["name"]))
	_list.item_selected.connect(_pick)
	add_child(Form.row(Say.t("Map"), _list, 58))
	_picture.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	_picture.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	_picture.custom_minimum_size = Vector2(110, 110)
	_picture.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_picture.visible = false
	_about = Ui.para("")
	add_child(Ui.hbox(10, [_picture, _about]))
	add_child(Ui.label(Say.t("Mods"), "Head"))
	for e in mods:
		var box := Form.check(str(e["name"]), false)
		box.clip_text = true
		Ui.tip(box, "%s\n%s" % [Ui.plain(str(e["name"])), Ui.plain(str(e["about"]))])
		_boxes[str(e["id"])] = box
		add_child(box)
	if mods.is_empty():
		add_child(Ui.para(Say.t("There are no mods here yet.")))
	_pick(0)


func _pick(i: int) -> void:
	var e: Dictionary = _maps[i - 1] if i > 0 else {}
	map = str(e.get("id", ""))
	_picture.visible = not e.is_empty()
	if e.is_empty():
		_about.text = Say.t("The world is made by chance, as you chose under World. The Workshop on the title screen is where you make or take in maps and mods.")
	else:
		_picture.texture = Workshop.picture(map)
		_about.text = (str(e["about"]) + "\n" + Say.n(int(e["starts"]), "It has a place for {n} realm.", "It has places for {n} realms.")).strip_edges()
	map_picked.emit(map)


func mods() -> Array[String]:
	var out: Array[String] = []
	for id: String in _boxes:
		if (_boxes[id] as CheckBox).button_pressed:
			out.append(id)
	return out


## Why these cannot be played together, or "".
func trouble() -> String:
	return "" if map.is_empty() and mods().is_empty() else Workshop.try_out(opts())


## The part of `start_solo`'s options that is chosen here.
func opts() -> Dictionary:
	var out := {}
	if not map.is_empty():
		out["custom_map"] = map
	if not mods().is_empty():
		out["mods"] = mods()
	return out
