class_name Guide
extends Node
## The adviser of the guided first game: her portrait, what she has to say, and the mark on what she means. She waits, looks
## on, never stands in the way of anything, and leaves when asked. The world is an ordinary one, on an ordinary server.

const PATH := "user://learn.cfg"
const WIDTH := 404.0

var lesson: Lesson
var _hud: Hud
var _root: Control
var _box: PanelContainer
var _text: Rich
var _next: Button
var _count: Label
var _mark: Highlight
var _step := -1
var _place := -1
var _since := 0.0
var _slow := 0.0
var _said := ""


func _init(hud: Hud) -> void:
	_hud = hud


## Whether this world has been taught already.
static func finished() -> bool:
	return _saved("") == "end"


## A new world of this name starts from the first step.
static func forget() -> void:
	if not _saved("").is_empty():
		_save("")


static func _key() -> String:
	return "w%d" % Trials.world.hash()


static func _saved(or_else: String) -> String:
	var file := ConfigFile.new()
	return str(file.get_value("steps", _key(), or_else)) if file.load(PATH) == OK else or_else


static func _save(step: String) -> void:
	var file := ConfigFile.new()
	file.load(PATH)
	file.set_value("steps", _key(), step)
	file.save(PATH)


func _ready() -> void:
	lesson = Lesson.new(_hud)
	# Above windows and messages, below tooltips.
	_mark = Highlight.new(_hud.view)
	Ui.layer_root(19, self).add_child(_mark)
	_root = Ui.layer_root(20, self)
	_build_box()
	Game.own_updated.connect(func() -> void: lesson.watch())
	Ui.scale_changed.connect(func() -> void: _place = -1)
	var last := _saved("")
	var at := 0
	for i in lesson.steps.size():
		if str(lesson.steps[i]["id"]) == last:
			at = i
	_go(at)


func _build_box() -> void:
	var pic := TextureRect.new()
	pic.texture = Ui.sprite("ui", "portrait/adviser")
	pic.custom_minimum_size = Vector2(96, 96)
	pic.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	pic.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_text = Rich.new().wrap()
	_next = Ui.button("", "", _advance, "SmallButton")
	_count = Ui.label("", "Dim")
	var skip := Ui.button(Say.t("Skip"), "", _advance, "SmallButton")
	Ui.tip(skip, Say.t("Skip this step\nOn to the next thing."))
	var stop := Ui.button("", "close", end, "SmallButton")
	Ui.tip(stop, Say.t("End the lesson\nMistress Quill leaves you to it. The world goes on, and so do the goals on the left."))
	var foot := Ui.hbox(6, [_count, Ui.spacer(), _next, skip, stop])
	_next.set_meta("skip", skip)
	var v := Ui.vbox(4, [Ui.label("Perpetua Quill", "Gold"), _text, foot])
	v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_box = Ui.box("TipPanel", Ui.hbox(10, [pic, v]))
	_box.custom_minimum_size.x = WIDTH
	_box.mouse_filter = Control.MOUSE_FILTER_STOP
	_box.add_to_group(Navigator.EXTRA)
	_root.add_child(_box)


func _go(at: int) -> void:
	# Whatever has been done already needs no explaining.
	while at < lesson.steps.size():
		lesson.begin(str(lesson.steps[at]["id"]))
		var done: Callable = lesson.steps[at]["done"]
		if not done.is_valid() or not bool(done.call()):
			break
		at += 1
	if at >= lesson.steps.size():
		end()
		return
	if at != _step and _step >= 0:
		Sound.play("notice_good")
	_step = at
	_since = 0.0
	var s := lesson.steps[at]
	_save(str(s["id"]))
	_mark.find = s["show"]
	_next.text = str(s["button"])
	_next.visible = not str(s["button"]).is_empty()
	(_next.get_meta("skip") as Control).visible = not _next.visible
	_count.text = Say.t("{n} of {steps}", {n = int(at + 1), steps = lesson.steps.size()})
	_say()
	_place = -1
	Ui.flash(_box, Color(1.25, 1.2, 1.1))


func _advance() -> void:
	if _step + 1 >= lesson.steps.size():
		end()
	else:
		_go(_step + 1)


## She is thanked, or sent away.
func end() -> void:
	_save("end")
	set_process(false)
	Ui.hide_tip()
	if _step + 1 < lesson.steps.size():
		_hud.toast(Say.t("The goals on the left will tell you what to do next"), false)
	_hud._goals.refresh()
	queue_free()


func _say() -> void:
	var say: Variant = lesson.steps[_step]["say"]
	var aside := lesson.aside()
	_mark.visible = aside.is_empty()
	var text := Ui.keyed(aside if not aside.is_empty() else (str((say as Callable).call()) if say is Callable else str(say)))
	if text != _said:
		_said = text
		_text.set_rich(text)


func _process(delta: float) -> void:
	_since += delta
	_slow += delta
	# Her list takes the place of the usual one until the end.
	_hud._goals.visible = _step == lesson.steps.size() - 1 and not _hud._goals.crowded
	if _slow >= 0.25:
		_slow = 0.0
		_say()
		var done: Callable = lesson.steps[_step]["done"]
		# A moment to see that it worked.
		if _since > 0.8 and done.is_valid() and bool(done.call()):
			_go(_step + 1)
			return
	_settle()


## Stands wherever she covers least: never what she points at, and preferably nothing else.
func _settle() -> void:
	var s := Ui.screen()
	_box.custom_minimum_size.x = minf(Ui.em(WIDTH), s.x - 16.0)
	# Text only knows its height once it knows its width, so the box follows it a frame later.
	var b := Vector2(_box.custom_minimum_size.x, _box.get_combined_minimum_size().y)
	_box.size = b
	var top := Hud.TOP + 4.0
	var under := _hud._research.get_global_rect().end.y + 6.0 if _hud._left.visible and _hud._research.visible else top
	var spots: Array[Vector2] = [
		Vector2(Hud.EDGE, under), Vector2((s.x - b.x) * 0.5, top), Vector2((s.x - b.x) * 0.5, s.y - b.y - 70.0 + (HintBar.room() * 0.8 if Pad.on else 0.0)),
		Vector2(Hud.EDGE, s.y - b.y - Hud.EDGE - HintBar.room()), Vector2(s.x - b.x - Hud.EDGE, s.y - b.y - Hud.EDGE - HintBar.room()), Vector2(s.x - b.x - Hud.EDGE, top + 54.0),
	]
	var best := 0
	var least := INF
	for i in spots.size():
		var c := _cost(Rect2(spots[i], b)) + i * 0.02 - (0.06 if i == _place else 0.0)
		if c < least:
			least = c
			best = i
	if best != _place:
		var first := _place < 0
		_place = best
		if not first:
			_box.modulate.a = 0.0
			_box.create_tween().tween_property(_box, "modulate:a", 1.0, 0.18)
	_box.position = spots[best].round()


func _cost(r: Rect2) -> float:
	var out := 0.0
	var parts: Array[Array] = [[_mark.shown.grow(40.0) if _mark.shown.size != Vector2.ZERO else Rect2(), 12.0]]
	for c: Array in [[_hud._selection, 3.0], [_hud._build._tray, 4.0], [_hud._popups, 1.5], [_hud.notices, 0.6], [_hud._map, 1.0], [_hud._prompt, 2.0]]:
		var w: Control = c[0]
		if w.is_visible_in_tree():
			parts.append([w.get_global_rect(), c[1]])
	for w in _hud._windows:
		parts.append([w.get_global_rect(), 1.0 if w is HudWin else 6.0])
	for p in parts:
		var over := r.intersection(p[0] as Rect2)
		out += over.get_area() / maxf(1.0, r.get_area()) * float(p[1])
		if over.get_area() > 0.0 and float(p[1]) > 10.0:
			out += 4.0
	return out
