class_name ControlsPage
extends VBoxContainer
## Every action with its keys and its button. Press one to give it another. What clashes is said at once, and allowed.

const NAME := 210.0
const CELL := 104.0

var _rows: Dictionary = {}
var _waiting := ""
## The action whose last change would have left the player without a way through windows.
var _stuck := ""


func _ready() -> void:
	add_theme_constant_override("separation", 4)
	add_child(Ui.label(Say.t("Gamepad"), "Head"))
	var kinds := Segments.new()
	kinds.add("auto", Say.t("Automatic"), "", Say.t("Automatic\nWhatever is plugged in."))
	for b: String in Pad.BRANDS:
		kinds.add(b, str(Pad.BRANDS[b]))
	for b in kinds.get_children():
		(b as Control).size_flags_horizontal = Control.SIZE_EXPAND_FILL
		(b as Button).theme_type_variation = "SmallButton"
	kinds.vertical = _narrow()
	kinds.select(Settings.text("pad_glyphs"))
	kinds.picked.connect(func(id: String) -> void: Settings.put("pad_glyphs", id))
	add_child(Form.row(Say.t("Buttons"), kinds, SettingsWin.LABEL))
	add_child(Form.row(Say.t("Cursor speed"), Form.slider(Settings.num("cursor_speed"), 0.5, 1.6, 0.1, func(v: float) -> void: Settings.put("cursor_speed", v)), SettingsWin.LABEL))
	var grid := SettingsWin.grid()
	SettingsWin.toggle(grid, "vibration", Say.t("Vibration"), "")
	SettingsWin.toggle(grid, "hold_wheels", Say.t("Hold to keep wheels open"), Say.t("Hold to keep wheels open\nLet go to choose. A quick tap leaves a wheel open. Without this, wheels always stay open until you choose."))
	SettingsWin.toggle(grid, "swap_sticks", Say.t("Swap the sticks"), Say.t("Swap the sticks\nThe right one moves, the left one zooms and scrolls."))
	SettingsWin.toggle(grid, "invert_zoom", Say.t("Pull to look closer"), "")
	add_child(grid)
	add_child(Ui.label(Say.t("Keyboard"), "Head"))
	var keys := SettingsWin.grid()
	SettingsWin.toggle(keys, "key_focus", Say.t("Arrow keys and Tab walk through windows"),
		Say.t("Arrow keys and Tab walk through windows\nEnter presses, Shift + Enter does what a right click would. Always on while a screen reader is running."))
	add_child(keys)
	var head := Ui.hbox(4, [Ui.para("")])
	for t: String in [Say.t("Key"), Say.t("Another key"), Say.t("Gamepad")]:
		var l := Ui.label(t, "Muted")
		l.custom_minimum_size.x = _cell()
		l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		l.vertical_alignment = VERTICAL_ALIGNMENT_BOTTOM
		l.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		head.add_child(l)
	var gap := Control.new()
	gap.custom_minimum_size.x = Ui.em(36.0)
	head.add_child(gap)
	add_child(head)
	for group in Bindings.ACTIONS:
		add_child(Ui.label(Say.known(str(group[0]), {}, "what a key or button does"), "Head"))
		for a: Array in group[1]:
			_add(str(a[0]))
	var all := Ui.button(Say.t("Reset everything"), "repair", func() -> void:
		Bindings.reset()
		refresh())
	all.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	add_child(all)
	Pad.changed.connect(refresh)
	refresh()


## Large letters on a small screen: things go below one another, and the cells for keys get by with less.
static func _narrow() -> bool:
	return Ui.screen().x < Ui.em(640.0)


static func _cell() -> float:
	return Ui.em(80.0 if _narrow() else CELL)


func _add(id: String) -> void:
	var name := Ui.label(Bindings.title(id), "")
	name.custom_minimum_size.x = Ui.em(110.0 if _narrow() else NAME)
	name.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	name.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	name.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var cells: Array[Button] = []
	for i in Bindings.LIMIT:
		var b := Ui.button("", "", _ask.bind(id, i), "SmallButton")
		b.set_meta("nav_id", "%s key %d" % [id, i])
		b.disabled = not Bindings.on_keys(id)
		Ui.tip(b, Bindings.title(id) + "\n" + Say.t("<<Click|Press>> it, and then the new key. {back} leaves it as it was.") if Bindings.on_keys(id) else Bindings.title(id) + "\n" + Say.t("Only for gamepads."))
		if Bindings.on_keys(id):
			# translators: a button that takes the rally point or the key away
			Pad.second(b, Say.t("Clear"), _clear.bind(id))
		cells.append(b)
	var pad := Ui.button("", "", _ask.bind(id, -1), "SmallButton")
	pad.set_meta("nav_id", id + " pad")
	pad.disabled = not Bindings.on_pad(id)
	pad.icon_alignment = HORIZONTAL_ALIGNMENT_CENTER
	Ui.tip(pad, Bindings.title(id) + "\n" + Say.t("<<Click|Press>> it, and then the new button. {back} leaves it as it was.") if Bindings.on_pad(id) else Bindings.title(id) + "\n" + Say.t("The sticks do this, or a wheel."))
	if Bindings.on_pad(id):
		if Bindings.can_clear(id):
			# translators: a button that takes the rally point or the key away
			Pad.second(pad, Say.t("Clear"), func() -> void:
				_set_button(id, "")
				refresh())
	cells.append(pad)
	for b in cells:
		b.custom_minimum_size = Vector2(_cell(), Ui.em(30.0))
		b.clip_text = true
	var undo := Ui.button("", "repair", func() -> void:
		Bindings.reset(id)
		refresh(), "SmallButton")
	undo.set_meta("nav_id", id + " undo")
	Ui.tip(undo, Say.t("As it was\nGoes back to the usual keys and button."))
	var row := Ui.hbox(4, [name])
	for b in cells:
		row.add_child(b)
	var place := Ui.box("BarePanel", undo)
	place.custom_minimum_size.x = Ui.em(36.0)
	place.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_child(place)
	var clash := Ui.para("", "Amber")
	clash.visible = false
	add_child(Ui.vbox(0, [row, clash]))
	_rows[id] = {"cells": cells, "undo": undo, "clash": clash}


func _clear(id: String) -> void:
	Bindings.clear_keys(id)
	refresh()


func _ask(id: String, place: int) -> void:
	_waiting = "%s %d" % [id, place]
	refresh()
	# The press that asked is still going on.
	await get_tree().create_timer(0.15).timeout
	if not is_inside_tree():
		return
	Pad.catch_next(func(kind: String, what: String) -> void:
		_waiting = ""
		if kind == "key" and Bindings.on_keys(id):
			Bindings.set_key(id, maxi(0, place), what)
		elif kind == "pad" and Bindings.on_pad(id):
			_set_button(id, what)
		elif not kind.is_empty():
			Sound.play("ui_error")
		if is_inside_tree():
			refresh())


## Some buttons are not to be given away. The row says so until something else is tried.
func _set_button(id: String, button: String) -> void:
	_stuck = "" if Bindings.set_button(id, button) else id
	if not _stuck.is_empty():
		Sound.play("ui_error")


func _exit_tree() -> void:
	if not _waiting.is_empty():
		Pad.catch_next(Callable())


func refresh() -> void:
	for id: String in _rows:
		var r: Dictionary = _rows[id]
		var cells: Array[Button] = r["cells"]
		var keys := Bindings.keys_of(id)
		for i in Bindings.LIMIT:
			cells[i].text = "..." if _waiting == "%s %d" % [id, i] else (Bindings.key_name(keys[i]) if i < keys.size() else "")
			cells[i].accessibility_name = Say.pair(Bindings.title(id), cells[i].text if not cells[i].text.is_empty() else Say.t("no key"))
		var pad := cells[Bindings.LIMIT]
		var glyph := Pad.glyph(id)
		pad.text = "..." if _waiting == id + " -1" else ""
		pad.icon = Ui.icon(glyph) if not glyph.is_empty() and pad.text.is_empty() else null
		pad.accessibility_name = Say.pair(Bindings.title(id), glyph.get_file() if not glyph.is_empty() else Say.t("no button"))
		(r["undo"] as Control).visible = Bindings.is_own(id)
		var others := Bindings.conflicts(id)
		var clash: Label = r["clash"]
		clash.visible = not others.is_empty() or _stuck == id
		if _stuck == id:
			clash.text = Say.t("That button is needed to get through windows.")
		elif clash.visible:
			clash.text = Say.t("Also does: {actions}", {actions = ", ".join(others.map(func(o: String) -> String: return Bindings.title(o)))})
