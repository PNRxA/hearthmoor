class_name WildStrip
extends PanelContainer
## What is coming or already here, at a glance: how long, and how ready we are. Opens the page about the wild.

const MOST := 2

var _hud: Hud
var _rows: VBoxContainer
var _key := ""
## By place in the list: `{icon, name, clock, bar, note}`.
var _parts: Array[Dictionary] = []
var _list: Array[Dictionary] = []


func _init(hud: Hud) -> void:
	_hud = hud


func _ready() -> void:
	size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	_rows = Ui.vbox(8)
	add_child(_rows)


func show_list(list: Array[Dictionary]) -> void:
	_list = list.slice(0, MOST)
	visible = not _list.is_empty()
	if not visible:
		return
	custom_minimum_size.x = _hud._research.custom_minimum_size.x
	var key := str(_list.map(func(h: Dictionary) -> int: return int(h["id"])))
	if key != _key:
		_key = key
		_build()
	for i in _list.size():
		_fill(_parts[i], _list[i])
	reset_size()


func _build() -> void:
	HudWin.clear(_rows)
	_parts.clear()
	for i in _list.size():
		var icon := Ui.img(null, 32)
		var name := Ui.label("", "Gold")
		name.clip_text = true
		name.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		var clock := Ui.label("")
		var note := Ui.para("")
		var bar := Meter.new(8, "green")
		var words := Ui.vbox(0, [Ui.hbox(6, [name, clock]), note, bar])
		words.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		var row := Ui.hbox(8, [icon, words])
		row.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
		row.set_meta("nav_id", "wild%d" % int(_list[i]["id"]))
		Ui.tip(row, _tip.bind(i))
		row.gui_input.connect(func(event: InputEvent) -> void:
			var b := event as InputEventMouseButton
			if b != null and b.pressed and b.button_index == MOUSE_BUTTON_LEFT:
				_open())
		Pad.clickable(row, _open)
		_rows.add_child(row)
		_parts.append({"icon": icon, "name": name, "clock": clock, "note": note, "bar": bar})


func _fill(p: Dictionary, h: Dictionary) -> void:
	(p["icon"] as TextureRect).texture = Ui.icon("hazard/" + str(h["kind"]))
	(p["name"] as Label).text = Db.label("hazards", str(h["kind"]))
	var raging := str(h["stage"]) == "raging"
	var clock: Label = p["clock"]
	clock.text = Wild.when(h)
	clock.theme_type_variation = "Bad" if raging and bool(h["ours"]) else "Muted"
	var note: Label = p["note"]
	var n := int(h["exposed"])
	# Once it is over, only a neighbour's trouble keeps it here.
	var mine := bool(h["ours"]) and str(h["stage"]) != "aftermath"
	if mine:
		note.text = Wild.readiness(h)
	else:
		var to := _hud.civ(Wild.needy(h))
		note.text = Say.t("{realm} could use help", {realm = str(to.get("name", Say.t("A neighbour")))})
	var bar: Meter = p["bar"]
	bar.visible = mine and n > 0
	var share := float(h["ready"]) / maxf(1.0, n)
	bar.set_value(share)
	bar.fill = "green" if share >= 0.7 else ("gold" if share >= 0.35 else "red")


func _tip(i: int) -> String:
	if i >= _list.size():
		return ""
	return Wild.tip(_list[i]) + "\n---\n" + Ui.colored(Say.t("<<Click|Press>> for all of it."), Ui.MUTED)


func _open() -> void:
	if not _hud._must_answer():
		_hud.open_realm("wild")
