class_name ViewPad
extends Node
## A gamepad on a map: the cursor, the zoom and the wheels. `MapPad` plays with it and `EditorPad` draws with it.

const ZOOM_REPEAT := 0.24

## The `WorldView`.
var view: Node2D
var wheel: Wheel
## The button that opened the wheel, so that letting go of it chooses.
var _wheel_by := ""
var _zoom := 0.0


func _init(world_view: Node2D) -> void:
	view = world_view


func _ready() -> void:
	Pad.map = self
	Pad.changed.connect(_on_pad)
	_on_pad()


func _exit_tree() -> void:
	if Pad.map == self:
		Pad.map = null
		Pad.nav.in_hud = false


func _on_pad() -> void:
	view.set_pad(Pad.on)
	if not Pad.on:
		_close_wheel()


# --- For `Pad`, the hints and the navigator ----------------------------------------

func act(_action: String, _pressed: bool) -> void:
	pass


## What the buttons do right now: `[actions, what]`, the most important first.
func hints() -> Array[Array]:
	return []


## The controller's battery is empty.
func lost_pad() -> void:
	pass


## The panels on screen, which can be walked through like a window.
func hud_scope() -> Control:
	return null


func enter_hud(_at: Control = null) -> void:
	pass


func leave_hud() -> void:
	if Pad.nav.in_hud:
		Pad.nav.in_hud = false
		Pad.nav.look_again()


## Whether a window belongs to the map, and not to what lies over it, like a lost connection.
func has_window(_w: Control) -> bool:
	return false


func turns_windows() -> bool:
	return false


## From one big window to the next.
func turn_window(_by: int) -> bool:
	return false


func back() -> void:
	pass


# --- Every frame -------------------------------------------------------------------

func _process(delta: float) -> void:
	if not Pad.on:
		return
	if wheel != null and Pad.nav.scope() != null:
		_close_wheel()
	var free: bool = wheel == null and Pad.nav.scope() == null
	view.pad_push(Pad.stick("l") * Settings.num("cursor_speed") if free else Vector2.ZERO)
	var tilt := Pad.stick("r").y * (-1.0 if Settings.on("invert_zoom") else 1.0) if free else 0.0
	_zoom = maxf(0.0, _zoom - delta)
	if absf(tilt) < 0.5:
		_zoom = 0.0
	elif _zoom <= 0.0:
		_zoom = ZOOM_REPEAT
		view.pad_zoom(-1 if tilt > 0.0 else 1)


# --- Wheels ---------------------------------------------------------------------------

func _open_wheel(by: String, title: String, entries: Array[Dictionary]) -> void:
	if entries.is_empty():
		return
	leave_hud()
	_wheel_by = by
	wheel = Wheel.new(title, entries)
	wheel.ended.connect(_close_wheel)
	Ui.layer_root(30, self).add_child(wheel)


func _close_wheel() -> void:
	if wheel != null:
		wheel.get_parent().get_parent().queue_free()
		wheel = null


func _act_wheel(action: String, pressed: bool) -> void:
	if action == _wheel_by:
		if pressed:
			wheel.finish(false)
		else:
			wheel.released()
	elif not pressed:
		return
	elif action == "pad_select":
		wheel.finish(true)
	elif action == "back" or action == "pad_menu":
		wheel.finish(false)
	elif action in ["next_idle", "focus_hud"]:
		wheel.turn(1)
	elif action in ["prev_idle", "next_alert"]:
		wheel.turn(-1)


static func _entry(icon: Variant, text: String, action: Callable, off := false, lit := false, note := "") -> Dictionary:
	return {"icon": icon, "text": text, "action": action, "off": off, "lit": lit, "note": note}
