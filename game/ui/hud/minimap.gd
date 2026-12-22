class_name Minimap
extends PanelContainer
## The whole world, the camera's place in it, capitals and pings. Click or drag to move; right click to ping.

const PING_TIME := 4.0

var side := 190.0
var _hud: Hud
var _map: Control
var _texture: Texture2D
var _cam := Rect2()
var _pings: Array[Dictionary] = []
var _timer: Timer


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


func _poll() -> void:
	var cam: Rect2 = _hud.view.camera_rect()
	var tex: Texture2D = _hud.view.minimap_texture()
	if cam != _cam or tex != _texture or not _pings.is_empty():
		_cam = cam
		_texture = tex
		_map.queue_redraw()


func _scale() -> float:
	return _map.size.x / maxf(1.0, float(maxi(_texture.get_width(), _texture.get_height()))) if _texture != null else 1.0


func _draw_map() -> void:
	_map.draw_rect(Rect2(Vector2.ZERO, _map.size), Ui.INK)
	if _texture == null:
		return
	var k := _scale()
	_map.draw_texture_rect(_texture, Rect2(Vector2.ZERO, _texture.get_size() * k), false)
	for c: Dictionary in Game.civs():
		if c.get("capital") == null or str(c["ruler"]) == "fallen":
			continue
		var p := (Vector2(c["capital"] as Vector2i) * k).round()
		_map.draw_rect(Rect2(p - Vector2(4, 4), Vector2(8, 8)), Ui.INK)
		_map.draw_rect(Rect2(p - Vector2(2, 2), Vector2(4, 4)), Ui.banner(int(c["color"]), 3))
		if Settings.on("markers") and int(c["id"]) != Game.my_civ():
			var war := str(c["relation"]) == "war"
			_map.draw_string_outline(get_theme_default_font(), p + Vector2(5, 5), "x" if war else "o", HORIZONTAL_ALIGNMENT_LEFT, -1, 16, 4, Ui.INK)
			_map.draw_string(get_theme_default_font(), p + Vector2(5, 5), "x" if war else "o", HORIZONTAL_ALIGNMENT_LEFT, -1, 16, Ui.CREAM)
	var r := Rect2((_cam.position * k).round(), (_cam.size * k).round())
	_map.draw_rect(r.grow(1), Ui.INK, false, 1.0)
	_map.draw_rect(r, Ui.CREAM, false, 1.0)
	var now := Time.get_ticks_msec() / 1000.0
	_pings = _pings.filter(func(p: Dictionary) -> bool: return now - float(p["at_time"]) < PING_TIME)
	for p in _pings:
		var age := now - float(p["at_time"])
		var radius := roundf(3.0 + fposmod(age * 14.0, 14.0))
		var at := ((p["at"] as Vector2) * k).round()
		_map.draw_rect(Rect2(at - Vector2(radius, radius), Vector2(radius, radius) * 2.0), p["color"] as Color, false, 2.0)
		_map.draw_rect(Rect2(at - Vector2(2, 2), Vector2(4, 4)), p["color"] as Color)


func _on_ping(from: String, color: int, at: Vector2) -> void:
	_pings.append({"at": at, "color": Ui.banner(color, 3), "at_time": Time.get_ticks_msec() / 1000.0})
	Sound.play("ping")
	_hud.notices.push("info", "%s points here" % from, Vector2i(at))


func _input_map(event: InputEvent) -> void:
	var at := Vector2.ZERO
	if event is InputEventMouseButton:
		var b := event as InputEventMouseButton
		if not b.pressed:
			return
		at = b.position / _scale()
		if b.button_index == MOUSE_BUTTON_RIGHT or (b.button_index == MOUSE_BUTTON_LEFT and b.alt_pressed):
			Game.ping_map(at)
		elif b.button_index == MOUSE_BUTTON_LEFT:
			_hud.view.focus_tile(Vector2i(at))
	elif event is InputEventMouseMotion and (event as InputEventMouseMotion).button_mask & MOUSE_BUTTON_MASK_LEFT:
		_hud.view.focus_tile(Vector2i((event as InputEventMouseMotion).position / _scale()))
