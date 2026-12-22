class_name FocusFrame
extends Control
## The mark around whatever has the focus. Glides from one thing to the next, unless the player wants less motion.

const GROW := 4.0

var _now := Rect2()
var _alpha := 0.0


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)


## The next thing is somewhere else entirely: no gliding across the screen.
func jump() -> void:
	_now = Rect2()


func _process(delta: float) -> void:
	var c: Control = Pad.nav.current
	var goal := Rect2()
	if Pad.focusing() and is_instance_valid(c) and c.is_visible_in_tree():
		goal = Navigator.rect_of(c)
		var s := Navigator.scroller_of(c)
		while s != null:
			goal = goal.intersection(Navigator.rect_of(s).grow(GROW))
			s = Navigator.scroller_of(s)
	if not goal.has_area():
		if _alpha > 0.0:
			_alpha = 0.0
			_now = Rect2()
			queue_redraw()
		return
	goal = goal.grow(GROW)
	var was := _now
	if not _now.has_area() or Settings.on("reduced_motion"):
		_now = goal
	else:
		var k := 1.0 - exp(-delta * 30.0)
		_now = Rect2(_now.position.lerp(goal.position, k), _now.size.lerp(goal.size, k))
		if _now.position.distance_to(goal.position) < 1.0 and _now.size.distance_to(goal.size) < 1.0:
			_now = goal
	if was != _now or _alpha < 1.0:
		_alpha = 1.0
		queue_redraw()


func _draw() -> void:
	if _alpha > 0.0:
		draw_style_box(Ui.panel("focus"), Rect2(_now.position.round(), _now.size.round()))
