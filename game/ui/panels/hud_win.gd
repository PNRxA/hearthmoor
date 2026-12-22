class_name HudWin
extends Win
## A window inside the game. Leaves the top bar visible.

var hud: Hud


func _init(owner_hud: Hud, window_title: String, window_size: Vector2) -> void:
	super(window_title, window_size)
	hud = owner_hud


func area() -> Rect2:
	var s := Ui.screen()
	return Rect2(8, 72, s.x - 16, s.y - 80)


## A row of tabs above the page content; `show` gets the chosen id.
func tabs(entries: Array[PackedStringArray], show: Callable) -> Segments:
	var t := Segments.new(4)
	for e in entries:
		t.add(e[0], e[1], e[2], "", "TabButton")
		t.button(e[0]).add_theme_constant_override("icon_max_width", 16)
	t.picked.connect(show)
	return t


static func clear(box: Node) -> void:
	for c in box.get_children():
		box.remove_child(c)
		c.queue_free()
