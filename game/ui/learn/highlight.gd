class_name Highlight
extends Control
## Points at something: golden corners around a control or a piece of the map, and an arrow that nods at it. When the thing
## is off the screen, the arrow shows the way from the edge. Put it on a layer of its own; it never takes the mouse.
##
## Whoever uses it sets `find`, which is asked every frame, because buttons come and go. It returns one of
## - a Control, as long as it is in sight,
## - a Rect2 in interface units,
## - a Rect2i of map tiles,
## - null for nothing.

var find := Callable()
var view: Node2D
## Where the mark is now, in interface units. Empty while there is nothing to point at.
var shown := Rect2()
var _time := 0.0
## Direction to something out of sight, or zero.
var _way := Vector2.ZERO
var _fade := 0.0


func _init(world_view: Node2D) -> void:
	view = world_view
	mouse_filter = Control.MOUSE_FILTER_IGNORE


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)


func _process(delta: float) -> void:
	_time += delta
	var was := shown
	var goal := _resolve(find.call() if find.is_valid() else null)
	if goal.size == Vector2.ZERO:
		_fade = 0.0
	elif was.size == Vector2.ZERO:
		# Closes in from a little further out.
		_fade = 0.0
	shown = goal
	_fade = minf(1.0, _fade + delta * 5.0)
	queue_redraw()


func _resolve(what: Variant) -> Rect2:
	_way = Vector2.ZERO
	if what is Control:
		var c: Control = what
		if not is_instance_valid(c) or not c.is_visible_in_tree():
			return Rect2()
		return _clipped(c)
	if what is Rect2:
		return what
	if what is Rect2i:
		return _on_map(what as Rect2i)
	return Rect2()


## The part of a control that scrolling leaves in sight, or the edge of the list behind which it hides.
func _clipped(c: Control) -> Rect2:
	var r := c.get_global_rect()
	var p := c.get_parent()
	while p is Control:
		if p is ScrollContainer:
			var seen := (p as Control).get_global_rect()
			if not seen.intersects(r):
				_way = (r.get_center() - seen.get_center()).normalized()
				var at := r.get_center().clamp(seen.position + Vector2(20, 20), seen.end - Vector2(20, 20))
				return Rect2(at - Vector2(16, 16), Vector2(32, 32))
			r = r.intersection(seen)
		p = p.get_parent()
	return r


func _on_map(tiles: Rect2i) -> Rect2:
	if view == null:
		return Rect2()
	var cam: Rect2 = view.camera_rect()
	if cam.size.x <= 0.0:
		return Rect2()
	var k := size / cam.size
	var r := Rect2((Vector2(tiles.position) - cam.position) * k, Vector2(tiles.size) * k)
	var room := Rect2(Vector2(24, 80), size - Vector2(48, 160))
	if room.intersects(r):
		return r
	_way = (r.get_center() - size * 0.5).normalized()
	var at := r.get_center().clamp(room.position, room.end)
	return Rect2(at - Vector2(16, 16), Vector2(32, 32))


func _draw() -> void:
	if shown.size == Vector2.ZERO:
		return
	var beat := 3.0 if Settings.on("reduced_motion") else roundf(1.5 + 1.5 * sin(_time * 5.0)) * 2.0
	if _way != Vector2.ZERO:
		_arrow(shown.get_center(), _way, beat)
		return
	var out := 4.0 + beat + (1.0 - _fade) * 26.0
	var r := Rect2(shown.position.round(), shown.size.round()).grow(out)
	draw_style_box(Ui.panel("highlight"), r)
	# From above, unless there is no room for the arrow there.
	if r.position.y > 56.0:
		_arrow(Vector2(r.get_center().x, r.position.y - 18.0), Vector2.DOWN, beat)
	else:
		_arrow(Vector2(r.get_center().x, r.end.y + 18.0), Vector2.UP, beat)


## The arrow is pixel art, so it only turns in quarters.
func _arrow(at: Vector2, way: Vector2, beat: float) -> void:
	var turn := roundf((way.angle() - PI * 0.5) / (PI * 0.5)) * PI * 0.5
	var dir := Vector2.DOWN.rotated(turn)
	draw_set_transform((at - dir * beat).round(), turn)
	draw_texture_rect(Ui.icon("here"), Rect2(-16, -16, 32, 32), false)
	draw_set_transform(Vector2.ZERO)
