class_name Objectives
extends PanelContainer
## Guiding goals. The first shows its hint; click any to read more.

## Set while something else needs the room.
var crowded := false:
	set(v):
		if v != crowded:
			crowded = v
			refresh()
## How high the list may get. Whatever does not fit has to be scrolled to.
var room := 1000.0:
	set(v):
		if v != room:
			room = v
			_resize.call_deferred()
var _scroll: ScrollContainer
var _rows: Array[Button] = []
var _list: VBoxContainer
var _open := ""
var _known: Dictionary = {}
var _first := true


func _ready() -> void:
	_list = Ui.vbox(2)
	_scroll = Ui.scroll(_list)
	add_child(_scroll)
	_list.minimum_size_changed.connect(func() -> void: _resize.call_deferred())
	Game.own_updated.connect(refresh)
	Settings.changed.connect(func(k: String) -> void:
		if k == "hints":
			refresh())
	refresh()


func refresh() -> void:
	var goals: Array = (Db.own().get("objectives", []) as Array).duplicate()
	_add_saga(goals)
	visible = not goals.is_empty() and not crowded
	while _rows.size() < goals.size():
		_rows.append(_make_row())
	var now: Dictionary = {}
	for i in _rows.size():
		var b := _rows[i]
		b.visible = i < goals.size()
		if not b.visible:
			continue
		var g: Dictionary = goals[i]
		var id := str(g["id"])
		now[id] = str(g["title"])
		var done := int(g["progress"]) >= int(g["goal"])
		var open := _open == id or (_open.is_empty() and i == 0 and Settings.on("hints"))
		b.set_meta("id", id)
		var title: Label = b.get_meta("title")
		title.text = str(g["title"])
		title.theme_type_variation = "Good" if done else ""
		(b.get_meta("count") as Label).text = "%d / %d" % [int(g["progress"]), int(g["goal"])] if int(g["goal"]) > 1 else ""
		var hint: Label = b.get_meta("hint")
		hint.text = str(g["hint"])
		var reward: Label = b.get_meta("reward")
		reward.text = str(g["reward"])
		(b.get_meta("more") as Control).visible = open
		b.accessibility_name = "%s %s" % [title.text, (b.get_meta("count") as Label).text]
		b.accessibility_description = "%s %s" % [hint.text, reward.text]
		(b.get_meta("icon") as TextureRect).texture = Ui.icon("check" if done else ("laurel" if g.has("saga") else "objectives"))
	if not _first:
		for id: String in _known:
			if not now.has(id):
				Sound.play("notice_good")
	_first = false
	_known = now
	_resize.call_deferred()


## The chapter of the saga that is being written goes last: it is the longest road.
func _add_saga(goals: Array) -> void:
	var l := Life.own()
	var chapters := Db.list("saga")
	var at := int(l.get("saga", chapters.size()))
	if goals.is_empty() or at >= chapters.size():
		return
	var c: Dictionary = chapters[at]
	goals.append({"id": c["id"], "title": c["name"], "hint": c["desc"], "progress": int(l["saga_progress"]), "goal": int(c["goal"]),
		"reward": Say.t("+{prestige} prestige, +{gold} gold", {prestige = int(c["prestige"]), gold = int(c["prestige"]) * 6}), "saga": true})


func _resize() -> void:
	for b in _rows:
		b.custom_minimum_size.y = (b.get_meta("box") as Control).get_combined_minimum_size().y + 4.0
	_scroll.custom_minimum_size.y = minf(_list.get_combined_minimum_size().y, maxf(room, Ui.em(40.0)))
	reset_size()


func _make_row() -> Button:
	var b := Ui.button("", "", Callable(), "GhostButton")
	b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var icon := Ui.img(null, 16)
	var title := Ui.para("", "")
	var count := Ui.label("", "Gold")
	var hint := Ui.para("", "Muted")
	count.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	icon.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	var reward := Ui.para("", "Good")
	var more := Ui.vbox(0, [hint, reward])
	var box := Ui.vbox(0, [Ui.hbox(6, [icon, title, count]), more])
	box.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	box.offset_top = 2
	b.add_child(box)
	for pair: Array in [["icon", icon], ["title", title], ["count", count], ["hint", hint], ["reward", reward], ["more", more], ["box", box]]:
		b.set_meta(str(pair[0]), pair[1])
	b.pressed.connect(func() -> void:
		var id := str(b.get_meta("id"))
		_open = "-" if (more.visible) else id
		refresh())
	_list.add_child(b)
	# Titles and hints wrap once they know how wide they are.
	box.minimum_size_changed.connect(func() -> void: _resize.call_deferred())
	return b
