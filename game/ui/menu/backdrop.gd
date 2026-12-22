class_name Backdrop
extends Control
## The scrolling title scene, from the `title` atlas (drawn at 1x, 480 x 270).

const LAYERS := {"sky": 1.5, "mountains": 3.0, "hills": 7.0, "town": 14.0, "foreground": 26.0}

var _t := 40.0


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE


func _process(delta: float) -> void:
	_t += delta
	queue_redraw()


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), Color("232a52"))
	var sky := Ui.sprite("title", "title/sky")
	if sky == null:
		return
	var tile := sky.get_size()
	var k := maxf(3.0, ceilf(size.y / tile.y))
	for id: String in LAYERS:
		var tex := Ui.sprite("title", "title/" + id)
		if tex == null:
			continue
		var w := tex.get_width() * k
		var h := tex.get_height() * k
		var x := -fposmod(roundf(_t * float(LAYERS[id])), w)
		var y := size.y - h
		var start := x
		while x < size.x:
			draw_texture_rect(tex, Rect2(x, y, w, h), false)
			x += w
		if id == "foreground":
			_campfire(start, y, w, k)


func _campfire(start: float, y: float, w: float, k: float) -> void:
	var f := Ui.frame("title", "title/campfire")
	if f.is_empty():
		return
	var at: Array = f.get("at", [0, 0])
	var tex := Ui.sprite("title", "title/campfire", int(_t * maxf(1.0, float(f["fps"]))) % int(f["n"]))
	var x := start
	while x < size.x:
		draw_texture_rect(tex, Rect2(x + float(at[0]) * k, y + float(at[1]) * k, tex.get_width() * k, tex.get_height() * k), false)
		x += w
