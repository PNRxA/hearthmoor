class_name Chat
extends VBoxContainer
## Enter opens it, Tab changes who hears you, Esc closes. New lines linger for a while when closed.

const CHANNELS: Array[String] = ["world", "allies", "civ"]
# translate "who hears a message in the chat"
const NAMES := {"world": "Everyone", "allies": "Allies", "civ": "Realm"}
var COLORS := {"world": Ui.CREAM, "allies": Ui.INFO, "civ": Ui.GOOD}
const KEEP := 80
const LINGER := 12.0

var is_open := false
var _channel := 0
var _log: Array[Dictionary] = []
var _lines: Rich
var _scroll: ScrollContainer
var _panel: PanelContainer
var _input: LineEdit
var _chip: Button
var _row: HBoxContainer
var _timer: Timer


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	alignment = BoxContainer.ALIGNMENT_END
	add_theme_constant_override("separation", 4)
	_panel = PanelContainer.new()
	_panel.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_panel)
	_lines = Rich.new().wrap()
	_lines.add_theme_color_override("font_outline_color", Ui.INK)
	_lines.add_theme_constant_override("outline_size", 4)
	_scroll = Ui.scroll(_lines)
	_scroll.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_panel.add_child(_scroll)
	_chip = Ui.button("", "", _cycle, "SmallButton")
	_chip.custom_minimum_size.x = 76
	Ui.tip(_chip, Say.t("Who hears you\n<<Tab to change|Choose who>>"))
	_input = Form.line("", Say.t("Say something"), 240)
	_input.set_meta("type_now", true)
	_input.set_meta("type_choice", [func() -> String: return Say.t("To: {who}", {who = _heard_by(_channel)}), _cycle])
	_input.keep_editing_on_text_submit = false
	_input.text_submitted.connect(_send)
	_input.gui_input.connect(_keys)
	# Whoever takes the keyboard away also ends the chat, or hotkeys would stay off with nobody typing.
	_input.focus_exited.connect(close)
	_row = Ui.hbox(4, [_chip, _input])
	_row.visible = false
	add_child(_row)
	_timer = Timer.new()
	_timer.wait_time = 1.0
	_timer.timeout.connect(_render)
	add_child(_timer)
	Game.chat_received.connect(_on_chat)
	Pad.changed.connect(_offer_letters)
	_set_channel(0)
	_render()


## Without a keyboard, letters appear at once: closing them ends the chat, so there is nothing else to reach first.
func _offer_letters() -> void:
	if is_open and Pad.on and not OnScreenKeyboard.serves(_input):
		OnScreenKeyboard.open(_input)
		Pad.nav.look_again()


func open() -> void:
	is_open = true
	_row.visible = true
	_input.grab_focus()
	_render()
	Sound.play("ui_click")
	_offer_letters()


## What a new interface over the same world has to know.
func keepsake() -> Dictionary:
	return {"log": _log, "channel": _channel}


func recall(kept: Dictionary) -> void:
	_log = kept["log"]
	_set_channel(int(kept["channel"]))
	_render()


func close() -> void:
	if not is_open:
		return
	is_open = false
	_row.visible = false
	_input.release_focus()
	_input.clear()
	_render()


func _keys(event: InputEvent) -> void:
	var k := event as InputEventKey
	if k == null or not k.pressed:
		return
	if k.keycode == KEY_TAB:
		_cycle()
		_input.accept_event()
	elif k.keycode == KEY_ESCAPE:
		_input.accept_event()
		close()


func _cycle() -> void:
	_set_channel((_channel + 1) % CHANNELS.size())
	_input.grab_focus()


func _set_channel(i: int) -> void:
	_channel = i
	_chip.text = _heard_by(i)


func _heard_by(i: int) -> String:
	return Say.known(str(NAMES[CHANNELS[i]]), {}, "who hears a message in the chat")


func _send(text: String) -> void:
	text = text.strip_edges()
	if not text.is_empty():
		Game.chat(CHANNELS[_channel], text)
	close()


func _on_chat(from: String, color: int, channel: String, text: String) -> void:
	_log.append({"from": from, "color": color, "channel": channel, "text": text, "at": Time.get_ticks_msec()})
	if _log.size() > KEEP:
		_log.pop_front()
	Sound.play("chat")
	_render()


func _render() -> void:
	var now := Time.get_ticks_msec()
	var out: Array[String] = []
	var from_line := 0 if is_open else maxi(0, _log.size() - 5)
	for i in range(from_line, _log.size()):
		var l := _log[i]
		if not is_open and now - int(l["at"]) > LINGER * 1000.0:
			continue
		var tag := "" if str(l["channel"]) == "world" else "(%s) " % _heard_by(CHANNELS.find(str(l["channel"])))
		out.append("%s %s" % [Ui.colored(tag + Ui.plain(str(l["from"])) + ":", Ui.banner(int(l["color"]), 3)),
			Ui.colored(Ui.plain(str(l["text"])), COLORS.get(l["channel"], Ui.CREAM) as Color)])
	_panel.visible = not out.is_empty() or is_open
	_panel.add_theme_stylebox_override("panel", Ui.panel("dark") if is_open else ThemeBuilder.flat(Color(Ui.INK, 0.45), 6))
	_lines.set_rich("\n".join(out) if not out.is_empty() else Ui.colored(Say.t("No messages yet."), Ui.DIM))
	if out.is_empty() or is_open:
		_timer.stop()
	elif _timer.is_stopped():
		_timer.start()
	_fit.call_deferred()


func _fit() -> void:
	_scroll.custom_minimum_size.y = minf(150.0 if is_open else 104.0, float(_lines.get_content_height()) + 2.0)
	await get_tree().process_frame
	_scroll.scroll_vertical = 100000
