class_name EditorMap
extends PanelContainer
## The whole map in small, with the starting places and the camera. Click or drag to go there.

const START := Color("fbdf6b")

var side := 180.0
var _view: Node2D
var _map := Control.new()
var _texture: Texture2D
var _cam := Rect2()
var _starts: Array[Vector2i] = []
var _dragging := false
var _wait := 0.0


func _init(view: Node2D) -> void:
	_view = view


func _ready() -> void:
	theme_type_variation = "MapPanel"
	_map.clip_contents = true
	_map.mouse_default_cursor_shape = Control.CURSOR_CROSS
	_map.accessibility_name = Say.t("Small map")
	_map.draw.connect(_draw_map)
	_map.gui_input.connect(_input_map)
	add_child(_map)
	set_side(side)


func set_side(px: float) -> void:
	side = px
	_map.custom_minimum_size = Vector2(px, px)
	reset_size()


func show_starts(at: Array[Vector2i]) -> void:
	_starts = at
	_map.queue_redraw()


func _process(delta: float) -> void:
	_wait -= delta
	if _wait > 0.0:
		return
	_wait = 0.05
	var cam: Rect2 = _view.camera_rect()
	var tex: Texture2D = _view.minimap_texture()
	if cam != _cam or tex != _texture:
		_cam = cam
		_texture = tex
		_map.queue_redraw()


## Where the map lies in the square: `[corner, pixels for a tile]`.
func _place() -> Array:
	var size := _texture.get_size()
	var k := minf(_map.size.x / size.x, _map.size.y / size.y)
	return [((_map.size - size * k) * 0.5).round(), k]


func _draw_map() -> void:
	_map.draw_rect(Rect2(Vector2.ZERO, _map.size), Ui.INK)
	if _texture == null:
		return
	var at: Vector2 = _place()[0]
	var k: float = _place()[1]
	_map.draw_texture_rect(_texture, Rect2(at, _texture.get_size() * k), false)
	for i in _starts.size():
		var p := (at + (Vector2(_starts[i]) + Vector2(0.5, 0.5)) * k).round()
		_map.draw_rect(Rect2(p - Vector2(4, 4), Vector2(8, 8)), Ui.INK)
		_map.draw_rect(Rect2(p - Vector2(2, 2), Vector2(4, 4)), START)
	var r := Rect2((at + _cam.position * k).round(), (_cam.size * k).round())
	_map.draw_rect(r.grow(1), Ui.INK, false, 1.0)
	_map.draw_rect(r, Ui.CREAM, false, 1.0)


func _input_map(event: InputEvent) -> void:
	if event is InputEventMouseButton and (event as InputEventMouseButton).button_index == MOUSE_BUTTON_LEFT:
		_dragging = (event as InputEventMouseButton).pressed
		if _dragging:
			_go((event as InputEventMouseButton).position)
	elif event is InputEventMouseMotion and _dragging:
		_go((event as InputEventMouseMotion).position)


func _go(p: Vector2) -> void:
	if _texture == null:
		return
	var at: Vector2 = _place()[0]
	var k: float = _place()[1]
	_view.focus_tile(Vector2i(((p - at) / k).clamp(Vector2.ZERO, _texture.get_size() - Vector2.ONE)))
