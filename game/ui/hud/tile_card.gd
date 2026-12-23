class_name TileCard
extends VBoxContainer
## What a piece of land is good for.

var _hud: Hud
var _icon: TextureRect
var _name: Label
var _text: Rich
var _plan: Button
var _site: Dictionary = {}
var _sel: Dictionary = {}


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
	_plan = Ui.button(Say.t("Plan an expedition"), "expedition", func() -> void: _hud.open_window(PlanWin.new(_site)), "SmallButton")
	_plan.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	_plan.visible = false
	add_child(_plan)
	Game.heroes_updated.connect(func() -> void:
		if is_visible_in_tree() and not _site.is_empty():
			show_tile(_sel))


func show_tile(sel: Dictionary) -> void:
	_plan.visible = false
	_sel = sel
	_site = {}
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
	var cover := str(info.get("cover", "none"))
	if not cover in ["none", ""]:
		lines.append("[i cover/%s] %s" % [cover, Say.sentences([Say.stop(Db.label("covers", cover)), Db.entry("covers", cover)["desc"]])])
	if bool(info.get("road", false)):
		lines.append("[i road] " + Say.t("A road runs here. Everyone moves faster on it."))
	var owner_id: Variant = info.get("owner")
	if owner_id == null or int(owner_id) < 0:
		lines.append(Ui.colored(Say.t("Unclaimed land"), Ui.MUTED))
	else:
		var c := _hud.civ(int(owner_id))
		# translators: stands where the name of a realm would
		lines.append(Say.t("Belongs to {realm}", {realm = Ui.colored(Ui.plain(str(c.get("name", Say.t("someone")))), Ui.banner(int(c.get("color", 0)), 3))}))
	for s: Dictionary in Folk.own()["stones"]:
		if s["at"] == sel["tile"]:
			_show_stone(s)
			return
	for s: Dictionary in Heroes.own().get("sites", []):
		if s["at"] == sel["tile"]:
			_show_site(s)
			return
	_text.set_rich("\n".join(lines))


## An old place that expeditions go to.
func _show_site(s: Dictionary) -> void:
	var q := Db.entry("quests", str(s["quest"]))
	_site = s
	_icon.texture = Ui.icon("quest/" + str(s["quest"]))
	_name.text = str(q["name"])
	var lines: Array[String] = [str(q["desc"])]
	if bool(s["spent"]):
		lines.append(Ui.colored(Say.t("Somebody has been here. There is nothing left to find."), Ui.MUTED))
	else:
		lines.append(Ui.colored(Say.sentences([Say.stop(Heroes.depth(int(s["depth"]))), Say.t("A party needs {time} to get here.", {time = Ui.ticks(float(s["way"]))})]), Ui.MUTED))
		if not str(s["needs"]).is_empty():
			lines.append(Ui.colored(str(s["needs"]), Ui.BAD))
	_plan.visible = not bool(s["spent"])
	_plan.disabled = not str(s["needs"]).is_empty()
	_text.set_rich("\n".join(lines))


## A grave or a statue. The land under it is no longer the point.
func _show_stone(s: Dictionary) -> void:
	_icon.texture = Ui.icon("statue" if bool(s["statue"]) else "tomb")
	_name.text = str(s["name"])
	var lines: Array[String] = []
	if not str(s["title"]).is_empty():
		lines.append(Ui.colored(Ui.plain(str(s["title"])), Ui.GOLD))
	lines.append(Say.quote(Ui.plain(str(s["words"]))))
	lines.append(Ui.colored(Say.t("Put up: {when}", {when = Timeline.when(int(s["tick"]))}) if bool(s["statue"]) else Say.t("Aged {age}. Here since: {when}", {age = int(s["age"]), when = Timeline.when(int(s["tick"]))}), Ui.MUTED))
	_text.set_rich("\n".join(lines))
