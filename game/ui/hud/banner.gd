class_name EventBanner
extends Control
## Big moments, one at a time: new ages, wonders, epic news. In front of any window, and beside the notices, which say the same
## for longer.

## Each takes some seconds, and the notices have them all. With more than this many waiting, the oldest is left out.
const WAITING := 5

var _queue: Array[PackedStringArray] = []
var _busy := false


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	Game.age_reached.connect(func(id: String) -> void:
		show_event(Db.label("ages", id), Ui.keyed(Say.t("A new law may be passed. <<Open the realm with {panel_realm}.|You find the laws in the Realm window.>>")), "age/" + id)
		Sound.sting("age_up"))


## `title` in blackletter when short, `sub` beneath it.
func show_event(title: String, sub: String, icon_id := "") -> void:
	_queue.append(PackedStringArray([title, sub, icon_id]))
	if _queue.size() > WAITING:
		_queue.remove_at(0)
	_next()


func _next() -> void:
	if _busy or _queue.is_empty():
		return
	_busy = true
	var item := _queue[0]
	_queue.remove_at(0)
	if not item[2].begins_with("age/"):
		Sound.play("epic")
	var v := Ui.vbox(2)
	v.alignment = BoxContainer.ALIGNMENT_CENTER
	if not item[2].is_empty():
		var i := Ui.img(Ui.icon(item[2]), 64)
		i.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
		v.add_child(i)
	var title := Ui.label(item[0], "Title" if item[0].length() <= 30 else "Head")
	var beside := Notices.WIDTH + Hud.EDGE * 2.0
	_line(title, item[0].length() > 44, Ui.screen().x - beside - 40.0)
	v.add_child(title)
	var line := Ui.sprite("ui", "panel/flourish")
	if line != null:
		var f := TextureRect.new()
		f.texture = line
		f.stretch_mode = TextureRect.STRETCH_KEEP_CENTERED
		f.mouse_filter = Control.MOUSE_FILTER_IGNORE
		v.add_child(f)
	if not item[1].is_empty():
		var sub := Ui.label(item[1], "Shadowed")
		_line(sub, false, Ui.screen().x - beside - 40.0)
		v.add_child(sub)
	var strip := PanelContainer.new()
	strip.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var back := ThemeBuilder.flat(Color(Ui.INK, 0.9))
	back.border_color = Ui.AMBER
	back.border_width_top = 2
	back.border_width_bottom = 2
	back.set_content_margin_all(12)
	strip.add_theme_stylebox_override("panel", back)
	strip.add_child(v)
	strip.set_anchors_and_offsets_preset(Control.PRESET_TOP_WIDE)
	strip.offset_right = -beside
	add_child(strip)
	strip.position.y = roundf(Ui.screen().y * 0.2)
	strip.modulate.a = 0.0
	strip.pivot_offset = strip.size * 0.5
	strip.scale.y = 1.0 if Settings.on("reduced_motion") else 0.2
	var t := strip.create_tween()
	t.set_parallel().set_trans(Tween.TRANS_CUBIC).set_ease(Tween.EASE_OUT)
	t.tween_property(strip, "modulate:a", 1.0, 0.25)
	t.tween_property(strip, "scale:y", 1.0, 0.25)
	t.chain().tween_interval(3.6)
	t.chain().tween_property(strip, "modulate:a", 0.0, 0.5)
	t.chain().tween_callback(func() -> void:
		strip.queue_free()
		_busy = false
		_next())


## One line in the middle, or several where it is long or there is no room for it.
static func _line(l: Label, long: bool, room: float) -> void:
	l.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	if long or l.get_combined_minimum_size().x > room:
		l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		l.custom_minimum_size.x = minf(560.0, room)
