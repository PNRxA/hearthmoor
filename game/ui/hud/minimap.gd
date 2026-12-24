class_name Minimap
extends PanelContainer
## The world around the camera, capitals and pings. Click or drag to move, wheel to zoom, right click to ping.

const PING_TIME := 4.0
const MOST_PINGS := 40
const NEAR := 4

var side := 190.0
## 1 shows the whole world.
var zoom := NEAR
var _hud: Hud
var _map: Control
var _texture: Texture2D
var _cam := Rect2()
var _pings: Array[Dictionary] = []
var _timer: Timer
## The window when a drag began; empty when not dragging.
var _grab := Rect2()
## Part of a zoom step made with a trackpad so far.
var _zooming := 0.0


func _init(hud: Hud) -> void:
	_hud = hud


func _ready() -> void:
	theme_type_variation = "MapPanel"
	_map = Control.new()
	_map.clip_contents = true
	_map.draw.connect(_draw_map)
	_map.gui_input.connect(_input_map)
	_map.mouse_default_cursor_shape = Control.CURSOR_CROSS
	add_child(_map)
	Game.map_ping.connect(_on_ping)
	Game.civs_updated.connect(_map.queue_redraw)
	_timer = Timer.new()
	_timer.wait_time = 0.05
	_timer.autostart = true
	_timer.timeout.connect(_poll)
	add_child(_timer)
	set_side(side)


func set_side(px: float) -> void:
	side = px
	_map.custom_minimum_size = Vector2(px, px)
	reset_size()


## Between the land around the camera and the whole world.
func toggle_zoom() -> void:
	zoom = 1 if zoom > 1 else NEAR
	_map.queue_redraw()


func _poll() -> void:
	var cam: Rect2 = _hud.view.camera_rect()
	var tex: Texture2D = _hud.view.minimap_texture()
	if cam != _cam or tex != _texture or not _pings.is_empty():
		_cam = cam
		_texture = tex
		_map.queue_redraw()


## The part of the world on show, in tiles.
func _window() -> Rect2:
	if _texture == null:
		return Rect2(0, 0, 1, 1)
	if _grab.has_area():
		return _grab
	var world := _texture.get_size()
	var tiles := maxf(world.x, world.y) / zoom
	var from := _cam.get_center() - Vector2(tiles, tiles) * 0.5
	return Rect2(from.clamp(Vector2.ZERO, (world - Vector2(tiles, tiles)).max(Vector2.ZERO)).round(), Vector2(tiles, tiles))


func _to_tile(p: Vector2) -> Vector2:
	var w := _window()
	return w.position + p / _map.size * w.size


func _draw_map() -> void:
	_map.draw_rect(Rect2(Vector2.ZERO, _map.size), Ui.INK)
	if _texture == null:
		return
	var w := _window()
	var k := _map.size.x / w.size.x
	_map.draw_texture_rect_region(_texture, Rect2(Vector2.ZERO, _map.size), w)
	for c: Dictionary in Game.civs():
		if c.get("capital") == null or str(c["ruler"]) == "fallen":
			continue
		var p := ((Vector2(c["capital"] as Vector2i) - w.position) * k).round()
		_map.draw_rect(Rect2(p - Vector2(4, 4), Vector2(8, 8)), Ui.INK)
		_map.draw_rect(Rect2(p - Vector2(2, 2), Vector2(4, 4)), Ui.banner(int(c["color"]), 3))
		if Settings.on("markers") and int(c["id"]) != Game.my_civ():
			var war := str(c["relation"]) == "war"
			_map.draw_string_outline(get_theme_default_font(), p + Vector2(5, 5), "x" if war else "o", HORIZONTAL_ALIGNMENT_LEFT, -1, Ui.font_px(16), 4, Ui.INK)
			_map.draw_string(get_theme_default_font(), p + Vector2(5, 5), "x" if war else "o", HORIZONTAL_ALIGNMENT_LEFT, -1, Ui.font_px(16), Ui.CREAM)
	for s: Dictionary in Heroes.own().get("sites", []):
		if not bool(s["spent"]):
			_diamond(((Vector2(s["at"] as Vector2i) + Vector2(0.5, 0.5) - w.position) * k).round(), 3.0, Ui.GOLD)
	for p: Dictionary in Game.parties():
		if int(p["civ"]) == Game.my_civ():
			_diamond((((p["pos"] as Vector2) - w.position) * k).round(), 4.0, Ui.CREAM)
	var r := Rect2(((_cam.position - w.position) * k).round(), (_cam.size * k).round())
	_map.draw_rect(r.grow(1), Ui.INK, false, 1.0)
	_map.draw_rect(r, Ui.CREAM, false, 1.0)
	var now := Time.get_ticks_msec() / 1000.0
	_pings = _pings.filter(func(p: Dictionary) -> bool: return now - float(p["at_time"]) < PING_TIME)
	for p in _pings:
		var age := now - float(p["at_time"])
		var radius := roundf(3.0 + fposmod(age * 14.0, 14.0))
		var at := (((p["at"] as Vector2) - w.position) * k).round()
		_map.draw_rect(Rect2(at - Vector2(radius, radius), Vector2(radius, radius) * 2.0), p["color"] as Color, false, 2.0)
		_map.draw_rect(Rect2(at - Vector2(2, 2), Vector2(4, 4)), p["color"] as Color)


## Old places and our parties. The shape is enough to tell them from towns.
func _diamond(at: Vector2, r: float, color: Color) -> void:
	for part: Array in [[r + 1.0, Ui.INK], [r - 1.0, color]]:
		var n := float(part[0])
		_map.draw_colored_polygon(PackedVector2Array([at + Vector2(0, -n), at + Vector2(n, 0), at + Vector2(0, n), at + Vector2(-n, 0)]), part[1] as Color)


func _on_ping(from: String, color: int, at: Vector2) -> void:
	_pings.append({"at": at, "color": Ui.banner(color, 3), "at_time": Time.get_ticks_msec() / 1000.0})
	if _pings.size() > MOST_PINGS:
		_pings.pop_front()
	Sound.play("ping")
	_hud.notices.push("info", Say.t("{from} points here", {from = from}), Vector2i(at))


func _input_map(event: InputEvent) -> void:
	if event is InputEventMouseButton:
		var b := event as InputEventMouseButton
		if not b.pressed:
			_grab = Rect2()
			_map.queue_redraw()
			return
		var at := _to_tile(b.position)
		if b.button_index == MOUSE_BUTTON_WHEEL_UP or b.button_index == MOUSE_BUTTON_WHEEL_DOWN:
			_zoom_by(1 if b.button_index == MOUSE_BUTTON_WHEEL_UP else -1)
		elif b.button_index == MOUSE_BUTTON_RIGHT or (b.button_index == MOUSE_BUTTON_LEFT and b.alt_pressed):
			Game.ping_map(at)
		elif b.button_index == MOUSE_BUTTON_LEFT:
			# The window follows the camera, but holds still during a drag.
			_grab = _window()
			_hud.view.focus_tile(Vector2i(at))
	elif event is InputEventPanGesture:
		_pinch(-(event as InputEventPanGesture).delta.y / 2.5)
	elif event is InputEventMagnifyGesture:
		_pinch(log(maxf(0.01, (event as InputEventMagnifyGesture).factor)) / 0.3)
	elif event is InputEventMouseMotion and _grab.has_area():
		var at := _to_tile((event as InputEventMouseMotion).position)
		_hud.view.focus_tile(Vector2i(at.clamp(Vector2.ZERO, _texture.get_size() - Vector2.ONE)))


func _zoom_by(steps: int) -> void:
	zoom = clampi(zoom + steps, 1, 6)
	_map.queue_redraw()
	_map.accept_event()


## Trackpads zoom in many small movements, which add up to whole steps. The WorldView does the same.
func _pinch(by: float) -> void:
	if _zooming * by < 0.0:
		_zooming = 0.0
	_zooming += by
	var steps := int(_zooming)
	_zooming -= steps
	_zoom_by(steps)
