class_name TipLayer
extends Control
## The one tooltip. Controls register through `Ui.tip`.

const DELAY := 0.28
const MAX_WIDTH := 340.0

var _owner: Control
var _panel: PanelContainer
var _blocks: VBoxContainer
var _timer: Timer
var _refresh: Timer
var _last_text := ""


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_panel = Ui.box("TipPanel")
	_panel.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_panel.visible = false
	add_child(_panel)
	_blocks = Ui.vbox(7)
	_panel.add_child(_blocks)
	_timer = Timer.new()
	_timer.one_shot = true
	_timer.timeout.connect(_show)
	add_child(_timer)
	_refresh = Timer.new()
	_refresh.wait_time = 0.4
	_refresh.timeout.connect(_update)
	add_child(_refresh)


func enter(c: Control) -> void:
	_owner = c
	if _panel.visible:
		_show()
	else:
		_timer.start(DELAY)


func leave(c: Control) -> void:
	if _owner == c:
		clear()


func clear() -> void:
	_owner = null
	_timer.stop()
	_refresh.stop()
	_panel.visible = false


func _show() -> void:
	_last_text = ""
	_panel.visible = false
	_update()
	if _panel.visible:
		_refresh.start()


func _update() -> void:
	if not is_instance_valid(_owner) or not _owner.is_visible_in_tree():
		clear()
		return
	var what: Variant = _owner.get_meta("tip", "")
	var text := str((what as Callable).call()) if what is Callable else str(what)
	if text.is_empty():
		_panel.visible = false
		return
	if text == _last_text:
		return
	_last_text = text
	Rich.fill_blocks(_blocks, text, MAX_WIDTH, true)
	_panel.visible = true
	_panel.reset_size()
	_place()
	# Rich text only knows its height after a layout pass.
	_place.call_deferred()


func _place() -> void:
	if not is_instance_valid(_owner):
		return
	_panel.reset_size()
	var area := get_viewport_rect().size / Settings.num("ui_scale")
	var r := _owner.get_global_rect()
	var s := _panel.size
	var x := clampf(r.position.x + r.size.x * 0.5 - s.x * 0.5, 6.0, maxf(6.0, area.x - s.x - 6.0))
	var y := r.position.y - s.y - 6.0
	if r.size.y > 160.0:
		var m := get_local_mouse_position()
		x = clampf(m.x + 18.0, 6.0, maxf(6.0, area.x - s.x - 6.0))
		y = m.y + 18.0
	elif y < 6.0 or r.position.y < area.y * 0.4:
		y = r.end.y + 6.0
	if y + s.y > area.y - 6.0:
		y = maxf(6.0, minf(area.y - s.y - 6.0, r.position.y - s.y - 6.0))
	_panel.position = Vector2(x, y).round()
