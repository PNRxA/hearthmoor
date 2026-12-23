class_name HintBar
extends PanelContainer
## What the buttons do right now, along the bottom of the screen. Only there while a gamepad is in use.

const HEIGHT := 42.0

var _text: Rich
var _key := ""


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	theme_type_variation = "HintPanel"
	_text = Rich.new()
	# Twice the size of their pixels, to be read from a sofa.
	_text.icon_px = 32
	add_child(_text)
	visible = false
	Ui.scale_changed.connect(func() -> void: _key = "")
	Pad.changed.connect(func() -> void: _key = "")


## Room at the bottom of the screen that windows leave free.
static func room() -> float:
	return HEIGHT + 2.0 if Pad.on and Settings.on("hints") else 0.0


func _process(_delta: float) -> void:
	var list := _now() if Pad.on and Settings.on("hints") else ([] as Array[Array])
	visible = not list.is_empty()
	if not visible:
		return
	var key := str(list)
	if key == _key:
		return
	_key = key
	# As many as fit: the most important ones come first.
	var most := Ui.screen().x - 32.0
	while true:
		_text.set_rich("  ".join(list.map(func(h: Array) -> String: return "%s%s" % [_marks(str(h[0])), h[1]])))
		if _text.get_content_width() <= most or list.size() <= 2:
			break
		list.pop_back()
	reset_size()
	var s := Ui.screen()
	position = Vector2(roundf((s.x - size.x) * 0.5), s.y - size.y)


static func _marks(actions: String) -> String:
	var out := ""
	if actions == MapPad.NUDGE and Bindings.button_of("prev_idle") == "left" and Bindings.button_of("next_alert") == "up" and Bindings.button_of("focus_hud") == "down" and Bindings.button_of("next_idle") == "right":
		actions = ":dpad"
	for a in actions.split("+"):
		out += "[i %s]" % Pad.button_icon(a.substr(1)) if a.begins_with(":") else Pad.mark(a)
	return out


func _now() -> Array[Array]:
	if Pad.catching():
		return [["back", Say.t("Leave it as it was")]]
	var s: Control = Pad.nav.scope()
	if s == null:
		return Pad.map.hints() if Pad.map != null else ([] as Array[Array])
	if s.has_method("pad_hints"):
		var own: Array[Array] = []
		own.assign(s.call("pad_hints") as Array)
		return own
	var out: Array[Array] = []
	var c: Control = Pad.nav.current
	if is_instance_valid(c):
		if c is Slider:
			# translators: what a button of the gamepad does
			out.append(["nav_left+nav_right", Say.t("Change")])
		elif c is LineEdit:
			# translators: what a button of the gamepad does: write into this field
			out.append(["nav_accept", Say.t("Write")])
		elif c.has_method("nav_step"):
			# translators: what a button of the gamepad does: read the values of a chart one by one
			out.append(["nav_left+nav_right", Say.t("Look along")])
		elif c is BaseButton or c.has_meta("press"):
			out.append(["nav_accept", Say.t("Choose")])
		if c.has_meta("second"):
			out.append(["nav_second", str((c.get_meta("second") as Array)[0])])
	if not (s is Win and not (s as Win).closable):
		out.append(["back", Say.t("To the map") if Pad.nav.in_hud and Pad.map != null and s == Pad.map.hud_scope() else Say.t("Back")])
	if Navigator.tabs_of(s) != null:
		out.append(["nav_prev_tab+nav_next_tab", Say.t("Pages")])
	if Pad.map != null and Pad.map.turns_windows():
		out.append(["nav_prev_window+nav_next_window", Say.t("Windows")])
	if Pad.nav.can_scroll():
		out.append([":lstick" if Settings.on("swap_sticks") else ":rstick", Say.t("Scroll")])
	out.append(["nav_tips", Say.t("Hide tips") if Pad.tips else Say.t("Show tips")])
	out.append(["nav_inspect", Say.t("Fewer stops") if Pad.nav.inspecting else Say.t("Look closer")])
	return out
