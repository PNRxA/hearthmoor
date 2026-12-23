class_name SubWin
extends Control
## Holds a small window over a larger one, which it dims. Goes away with either of them.

var win: Win


## `under` can be anything on screen.
static func put_over(under: Control, w: Win) -> void:
	var on := under.get_canvas_layer_node()
	var holder := SubWin.new()
	holder.win = w
	var root := Ui.layer_root(mini((on.layer if on != null else 0) + 1, 59), under)
	root.add_child(holder)
	w.closed.connect(func() -> void:
		if root.is_inside_tree():
			root.get_parent().queue_free())


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_STOP
	var dim := ColorRect.new()
	dim.color = Color(Ui.INK, 0.45)
	dim.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	dim.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(dim)
	add_child(win)


func _unhandled_input(event: InputEvent) -> void:
	if event.is_action_pressed("back") and win.closable and Pad.nav.scope() == win:
		win.close()
		get_viewport().set_input_as_handled()
