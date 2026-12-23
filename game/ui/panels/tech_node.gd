class_name TechNode
extends Button
## One technology in the tree.

const SIZE := Vector2(178, 42)

static func size_now() -> Vector2:
	return Vector2(Ui.em(SIZE.x), Ui.em(SIZE.y))


var id := ""
var state := ""
var _pic: TextureRect
var _name: Label
var _cost: Label
var _badge: Label
var _bar: Meter


func _init(tech: Dictionary) -> void:
	id = str(tech["id"])
	theme_type_variation = "CardButton"
	size = size_now()
	custom_minimum_size = size
	focus_mode = Control.FOCUS_ACCESSIBILITY
	accessibility_name = str(tech["name"])
	mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	_pic = Ui.img(Ui.icon("tech/" + id), 32)
	_name = Ui.label(str(tech["name"]))
	_name.clip_text = true
	_name.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	_cost = Ui.label("", "Muted")
	_bar = Meter.new(8, "blue")
	_bar.visible = false
	var v := Ui.vbox(-3, [_name, _cost, _bar])
	v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	v.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var h := Ui.hbox(7, [_pic, v])
	h.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 6)
	h.offset_top = 2
	h.offset_bottom = -3
	add_child(h)
	_badge = Ui.label("", "Shadowed")
	_badge.set_anchors_and_offsets_preset(Control.PRESET_TOP_RIGHT)
	_badge.offset_left = -18
	_badge.offset_top = 2
	_badge.add_theme_color_override("font_color", Ui.GOLD)
	add_child(_badge)
	Ui.tip(self, func() -> String: return Tips.tech(id) + "\n---\n" + Ui.colored(_hint(), Ui.MUTED) if state != "known" else Tips.tech(id))
	Ui.sounds(self)


func _hint() -> String:
	return Say.t("<<Click to study it next, Shift + click to add it to the plan|{nav_accept} to study it next, {nav_second} to add it to the plan>>") if state != "now" else Say.t("Being studied")


## `new_state` is known, now, open or locked. `place` is its position in the queue, 0 for none.
func set_state(new_state: String, place: int, own: Dictionary) -> void:
	var cost := float(Db.tech(id)["cost"])
	var points := float(own.get("research_points", 0.0))
	_badge.text = str(place) if place > 0 else ""
	_bar.visible = new_state == "now"
	_cost.visible = not _bar.visible
	if new_state == "now":
		_bar.set_value(points / cost)
	if new_state != "known":
		var rate := float(own.get("knowledge_rate", 0.0))
		# Today's pace says little about distant ages, so only near things get a time.
		var secs := cost / rate * 60.0 if rate > 0.01 else INF
		_cost.text = Ui.num(cost) + ("   " + Ui.about(secs) if new_state == "open" and secs < 3600.0 else "")
	else:
		# translators: a technology that has been discovered
		_cost.text = Say.t("Known")
	if new_state == state:
		return
	state = new_state
	_cost.theme_type_variation = "Good" if state == "known" else ("" if state == "locked" else "Muted")
	_cost.modulate.a = 0.75 if state == "locked" else 1.0
	var face: String = {"known": "card_selected", "now": "card_hover", "open": "card", "locked": "card_locked"}[state]
	for s: String in ["normal", "pressed"]:
		add_theme_stylebox_override(s, Ui.panel(face))
	_pic.modulate = Color(0.6, 0.57, 0.62) if state == "locked" else Color.WHITE
