class_name TileCard
extends VBoxContainer
## What a piece of land is good for.

var _hud: Hud
var _icon: TextureRect
var _name: Label
var _text: Rich


func _init(hud: Hud) -> void:
	_hud = hud


func _ready() -> void:
	add_theme_constant_override("separation", 4)
	_icon = Ui.img(null, 32)
	_name = Ui.label("", "Head")
	_name.clip_text = true
	_name.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var close := Ui.button("", "close", func() -> void: _hud.view.clear_selection(), "SmallButton")
	close.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	add_child(Ui.hbox(8, [_icon, _name, close]))
	_text = Rich.new().wrap()
	add_child(_text)


func show_tile(sel: Dictionary) -> void:
	var info := _hud.tile_info(sel["tile"] as Vector2i)
	var terrain := str(info.get("terrain", "grass"))
	var feature := str(info.get("feature", "none"))
	var bare := feature == "none" or feature.is_empty()
	_icon.texture = Ui.icon("terrain/" + terrain if bare else "feature/" + feature)
	_name.text = Db.label("terrain", terrain) if bare else Db.label("features", feature)
	var lines: Array[String] = []
	if not bare:
		lines.append(str(Db.entry("features", feature).get("desc", "")))
		lines.append(Db.label("terrain", terrain))
	lines.append(Ui.colored(str(Db.entry("terrain", terrain).get("desc", "")), Ui.MUTED))
	if bool(info.get("road", false)):
		lines.append("[i road] A road runs here. Everyone moves faster on it.")
	var owner_id: Variant = info.get("owner")
	if owner_id == null or int(owner_id) < 0:
		lines.append(Ui.colored("Unclaimed land", Ui.MUTED))
	else:
		var c := _hud.civ(int(owner_id))
		lines.append("Belongs to %s" % Ui.colored(Ui.plain(str(c.get("name", "someone"))), Ui.banner(int(c.get("color", 0)), 3)))
	_text.set_rich("\n".join(lines))
