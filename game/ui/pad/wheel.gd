class_name Wheel
extends Control
## A ring of choices around the middle of the screen. Hold the button, point with a stick, let go. A quick tap leaves it open
## instead, and then the accept button picks. So does the D-pad, for those who would rather step through it.

signal ended

const RING := 128.0
const SLOT := 52.0
const TAP := 0.28

## `[{icon, text, action: Callable, off: bool, lit: bool}]`
var entries: Array[Dictionary] = []
var title := ""
var picked := -1
var _age := 0.0
var _staying := false
var _pointed := false


func _init(what: String, choices: Array[Dictionary]) -> void:
	title = what
	entries = choices


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_staying = not Settings.on("hold_wheels")
	Sound.play("ui_open")


func _process(delta: float) -> void:
	_age += delta
	var s := Pad.stick("l")
	if s.length() < 0.5:
		s = Pad.stick("r")
	if s.length() >= 0.5:
		_pointed = true
		_pick(posmod(roundi((s.angle() + PI * 0.5) / TAU * entries.size()), entries.size()))
	elif _pointed and not _staying and picked >= 0 and s == Vector2.ZERO and _age > 0.1:
		# Back in the middle means: never mind.
		_pointed = false
		_pick(-1)


func _pick(i: int) -> void:
	if i != picked:
		picked = i
		if i >= 0:
			Sound.play("ui_hover")
		queue_redraw()


func turn(by: int) -> void:
	_staying = true
	_pointed = false
	_pick(posmod((picked if picked >= 0 else (-1 if by > 0 else 0)) + by, entries.size()))


## The button that opened it was let go.
func released() -> void:
	if _staying:
		return
	if picked < 0 and _age < TAP:
		_staying = true
		return
	finish(picked >= 0)


func finish(go: bool) -> void:
	var e: Dictionary = entries[picked] if go and picked >= 0 else {}
	ended.emit()
	if e.is_empty():
		Sound.play("ui_close")
	elif bool(e.get("off", false)):
		Sound.play("ui_error")
		Pad.rumble(0.3)
	else:
		Sound.play("ui_click")
		(e["action"] as Callable).call()


func hints() -> Array[Array]:
	# translators: what a stick of the gamepad does: point at a choice on the wheel
	var out: Array[Array] = [[":rstick" if Settings.on("swap_sticks") else ":lstick", Say.t("Point")]]
	out.append(["nav_accept", Say.t("Choose")] if _staying else ["", Say.t("Let go to choose")])
	out.append(["back", Say.t("Never mind")])
	return out


func _draw() -> void:
	var mid := (size * 0.5).round()
	var f := get_theme_default_font()
	var px := Ui.font_px(16)
	draw_rect(Rect2(Vector2.ZERO, size), Color(Ui.INK, 0.5))
	for i in entries.size():
		var e := entries[i]
		var a := TAU * i / entries.size() - PI * 0.5
		var ring := RING + maxf(0.0, entries.size() - 8.0) * 8.0
		var at := (mid + Vector2(cos(a), sin(a)) * ring).round()
		var r := Rect2(at - Vector2(SLOT, SLOT) * 0.5, Vector2(SLOT, SLOT))
		draw_style_box(Ui.panel("button_toggled" if i == picked else ("slot_hover" if bool(e.get("lit", false)) else "slot")), r)
		var dim := Color(1, 1, 1, 0.4) if bool(e.get("off", false)) else Color.WHITE
		var icon: Variant = e["icon"]
		draw_texture_rect(icon as Texture2D if icon is Texture2D else Ui.icon(str(icon)), Rect2(at - Vector2(16, 17), Vector2(32, 32)), false, dim)
		if i == picked:
			draw_style_box(Ui.panel("focus"), r.grow(4.0))
		# Names stand outside the ring.
		var text := str(e["text"])
		var w := f.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, px).x
		var x := at.x - w * 0.5
		var y := at.y - SLOT * 0.5 - 8.0
		if absf(cos(a)) > 0.3:
			x = at.x + SLOT * 0.5 + 8.0 if cos(a) > 0.0 else at.x - SLOT * 0.5 - 8.0 - w
			y = at.y + px * 0.32
		elif sin(a) > 0.0:
			y = at.y + SLOT * 0.5 + px
		var p := Vector2(x, y).round()
		draw_string_outline(f, p, text, HORIZONTAL_ALIGNMENT_LEFT, -1, px, 6, Ui.INK)
		draw_string(f, p, text, HORIZONTAL_ALIGNMENT_LEFT, -1, px, Ui.GOLD if i == picked else Ui.CREAM)
	var head := ThemeBuilder.font(ThemeBuilder.FONT_HEADING)
	var name := title if picked < 0 else str(entries[picked]["text"])
	var hw := head.get_string_size(name, HORIZONTAL_ALIGNMENT_LEFT, -1, 24).x
	var small := 24 if hw < RING * 1.35 else 16
	hw = head.get_string_size(name, HORIZONTAL_ALIGNMENT_LEFT, -1, small).x
	var hp := (mid + Vector2(-hw * 0.5, 8)).round()
	var note := str(entries[picked].get("note", "")) if picked >= 0 else ""
	var back := maxf(hw, f.get_string_size(note, HORIZONTAL_ALIGNMENT_LEFT, -1, px).x)
	draw_style_box(Ui.panel("tooltip"), Rect2((mid - Vector2(back * 0.5 + 14.0, 24)).round(), Vector2(back + 28.0, 44 if note.is_empty() else 62)))
	draw_string_outline(head, hp, name, HORIZONTAL_ALIGNMENT_LEFT, -1, small, 6, Ui.INK)
	draw_string(head, hp, name, HORIZONTAL_ALIGNMENT_LEFT, -1, small, Ui.CREAM)
	if not note.is_empty():
		var nw := f.get_string_size(note, HORIZONTAL_ALIGNMENT_LEFT, -1, px).x
		draw_string(f, (mid + Vector2(-nw * 0.5, 26)).round(), note, HORIZONTAL_ALIGNMENT_LEFT, -1, px, Ui.MUTED)
