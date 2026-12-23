extends Node
## Gamepads: which device the player is using, what its buttons are called and where they go. Autoload `Pad`.
##
## Everything a controller sends ends here. In windows it moves the focus (`Navigator`), on the map it goes to `MapPad`.
## The rest of the interface only needs `Pad.on`, `Pad.changed`, `Ui.keyed` for texts, and `clickable` and `second` for
## controls that are not buttons.

## Another device, or other pictures for its buttons.
signal changed

const DEAD := 0.35
const FIRST_REPEAT := 0.34
const NEXT_REPEAT := 0.085
## No frame counts for more than this. After a long one a short press would otherwise look like a button held down.
const LONGEST := 0.1
## Mouse travel within a second that counts as reaching for the mouse, rather than for the coffee.
const NUDGE := 24.0
## How long the settings wait for a new key or button before they leave everything as it was.
const CATCH_MS := 8000
const WAYS := {"nav_up": Vector2.UP, "nav_down": Vector2.DOWN, "nav_left": Vector2.LEFT, "nav_right": Vector2.RIGHT}

const BRANDS := {"xbox": "Xbox", "playstation": "PlayStation", "nintendo": "Nintendo", "deck": "Steam Deck"}

## The player is holding a gamepad: prompts show its buttons and the D-pad moves the focus.
var on := false
## The focus is moved with the keyboard, for players who asked for it and for screen readers.
var keys_on := false
## The one last used.
var device := 0
## When a button last went down, in milliseconds.
var pressed_at := 0
## Explanations open by themselves beside whatever has the focus.
var tips := true
var nav: Navigator
var hints: HintBar
## Set by the HUD or the map editor while a world is on screen.
var map: ViewPad
## Gets the next button or key instead of anyone else, for the settings.
var _catch := Callable()
var _catch_until := 0
var _brand := "xbox"
var _dir := Vector2.ZERO
var _repeat := 0.0
var _nudged := 0.0
var _mouse_was := Vector2.ZERO
var _deaf := 0.0
## Triggers and sticks count as buttons once they are far enough in.
var _pulled: Dictionary = {}
## Buttons held down, and the action that each began. The release goes to the same place.
var _held: Dictionary = {}


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	Bindings.setup()
	nav = Navigator.new()
	add_child(nav)
	hints = HintBar.new()
	Ui.layer_root(100, self).add_child(hints)
	Input.joy_connection_changed.connect(_on_joy)
	Settings.changed.connect(func(key: String) -> void:
		if key in ["pad_glyphs", "bindings"]:
			changed.emit())
	Ui.theme_changed.connect(func() -> void: changed.emit())
	# On a Steam Deck the buttons are where the hands are.
	if is_deck():
		use_pad(true)


static func is_deck() -> bool:
	return OS.get_environment("SteamDeck") == "1"


# --- Devices ----------------------------------------------------------------

## Whether the focus is being moved around, by whatever means.
func focusing() -> bool:
	return on or keys_on


func use_pad(yes: bool) -> void:
	if yes:
		keys_on = false
	if on == yes:
		return
	on = yes
	_dir = Vector2.ZERO
	_held.clear()
	Ui.hide_tip()
	if DisplayServer.get_name() != "headless":
		# The pointer steps aside, or whatever is under it would stay lit.
		_deaf = 0.3
		if yes:
			_mouse_was = get_viewport().get_mouse_position()
			Input.mouse_mode = Input.MOUSE_MODE_HIDDEN
			get_viewport().warp_mouse(get_viewport().get_visible_rect().size - Vector2.ONE)
		else:
			Input.mouse_mode = Input.MOUSE_MODE_VISIBLE
			get_viewport().warp_mouse(_mouse_was)
	changed.emit()


func _use_keys(yes: bool) -> void:
	if keys_on != yes:
		keys_on = yes
		Ui.hide_tip()
		changed.emit()


func _on_joy(id: int, there: bool) -> void:
	if there:
		_learn(id)
		return
	# Nothing is held on a controller that is not there.
	_pulled.clear()
	if on and id == device:
		# Nobody should have to fight a battle while looking for a battery.
		if map != null:
			map.lost_pad()
		use_pad(false)


func _learn(id: int) -> void:
	device = id
	# Steam may send buttons without ever announcing a controller.
	var info := Input.get_joy_info(id) if id in Input.get_connected_joypads() else {}
	var now := brand_of("%s %s" % [Input.get_joy_name(id) if not info.is_empty() else "", info.get("raw_name", "")], int(info.get("vendor_id", 0)))
	if now != _brand:
		_brand = now
		changed.emit()


## Whose buttons a controller has, by its name and maker.
static func brand_of(name: String, vendor := 0) -> String:
	name = name.to_lower()
	if is_deck() or name.contains("steam deck") or vendor == 0x28de:
		return "deck"
	if vendor == 0x054c or ["ps3", "ps4", "ps5", "playstation", "dualshock", "dualsense", "sony"].any(func(w: String) -> bool: return name.contains(w)):
		return "playstation"
	if vendor == 0x057e or ["nintendo", "switch", "joy-con", "joycon"].any(func(w: String) -> bool: return name.contains(w)):
		return "nintendo"
	return "xbox"


func brand() -> String:
	var own := Settings.text("pad_glyphs")
	return own if BRANDS.has(own) else _brand


## `strength` 0 to 1. Does nothing without a gamepad in hand, or when the player does not want it.
func rumble(strength: float, secs := 0.12) -> void:
	if on and Settings.on("vibration"):
		Input.start_joy_vibration(device, clampf(strength, 0.0, 1.0), clampf(strength * strength, 0.0, 1.0), secs)


# --- Pictures ---------------------------------------------------------------

## The icon of a button, by its name in `Bindings.BUTTONS`, or of "l2", "r2", "dpad", "lstick" and "rstick".
func button_icon(button: String) -> String:
	return "pad/%s/%s" % [brand(), button]


## The icon of whatever button an action is on, or "".
func glyph(action: String) -> String:
	var b := Bindings.button_of(action)
	return button_icon(b) if Bindings.BUTTONS.has(b) or Bindings.AXES.has(b) else ""


## An action as markup for `Rich`: the picture of its button, or the name of its key. "" if it has neither.
func mark(action: String) -> String:
	if on:
		if action == "cam":
			return "[i %s]" % button_icon("rstick" if Settings.on("swap_sticks") else "lstick")
		var g := glyph(action)
		return "[i %s]" % g if not g.is_empty() else ""
	return Ui.key(action)


# --- For other scripts ------------------------------------------------------

## Lets the gamepad press something that is not a button. Clicks are still the control's own business.
func clickable(c: Control, press: Callable) -> void:
	c.set_meta("press", press)


## What a right click or Shift + click does, by name: "Plan it".
func second(c: Control, what: String, action: Callable) -> void:
	c.set_meta("second", [what, action])


## The next key or button goes to `done`, as `(kind, name)`: "key" and a key of `Bindings`, "pad" and a button, or "" twice when
## the player thought better of it: with the back key or button, or by doing nothing.
func catch_next(done: Callable) -> void:
	_catch = done
	_catch_until = Time.get_ticks_msec() + CATCH_MS


func catching() -> bool:
	return _catch.is_valid()


func _caught(kind: String, what: String) -> void:
	var done := _catch
	_catch = Callable()
	done.call(kind, what)


# --- Events -----------------------------------------------------------------

func _input(event: InputEvent) -> void:
	if event is InputEventJoypadButton:
		var b := event as InputEventJoypadButton
		if b.button_index >= 0 and b.button_index < Bindings.BUTTONS.size():
			_button(Bindings.BUTTONS[b.button_index], b.pressed, b.device)
		get_viewport().set_input_as_handled()
	elif event is InputEventJoypadMotion:
		_axis(event as InputEventJoypadMotion)
		get_viewport().set_input_as_handled()
	elif event is InputEventKey:
		_key(event as InputEventKey)
	elif event is InputEventMouseButton:
		if (event as InputEventMouseButton).pressed:
			use_pad(false)
			_use_keys(false)
	elif event is InputEventMouseMotion and focusing() and _deaf <= 0.0:
		_nudged += (event as InputEventMouseMotion).relative.length()
		if _nudged > NUDGE:
			use_pad(false)
			_use_keys(false)


func _axis(m: InputEventJoypadMotion) -> void:
	for t: String in Bindings.AXES:
		if m.axis == Bindings.AXES[t]:
			# A little slack, so that a finger resting on the edge does not chatter.
			var was: bool = _pulled.get(t, false)
			var now := m.axis_value > (0.35 if was else 0.55)
			if now != was:
				_pulled[t] = now
				_button(t, now, m.device)
			return
	if absf(m.axis_value) > 0.5 and not catching():
		_wake(m.device)


func _wake(id: int) -> void:
	if id != device or not on:
		_learn(id)
	use_pad(true)


func _button(button: String, pressed: bool, id: int) -> void:
	if catching():
		if pressed:
			_wake(id)
			if button == Bindings.button_of("back"):
				_caught("", "")
			else:
				_caught("pad", button)
			_held[button] = ""
		return
	if pressed:
		_wake(id)
		pressed_at = Time.get_ticks_msec()
		var where := Bindings.WINDOW if nav.scope() != null else Bindings.MAP
		var action := Bindings.action_for(button, where)
		_held[button] = action
		if not action.is_empty():
			_send(action, true)
	elif _held.has(button):
		var action := str(_held[button])
		_held.erase(button)
		if not action.is_empty():
			_send(action, false)


func _send(action: String, pressed: bool) -> void:
	var s := nav.scope()
	if WAYS.has(action) and s != null:
		# `_process` repeats it for as long as it is held.
		if pressed:
			_dir = WAYS[action]
			_repeat = FIRST_REPEAT
			nav.move(_dir)
		return
	if s != null and s.has_method("pad_action") and bool(s.call("pad_action", action, pressed)):
		return
	if s != null and (action.begins_with("nav_") or action == "back"):
		nav.act(action, pressed)
	elif map != null:
		map.act(action, pressed)


## Keys belong to everybody else. They only end the time of the gamepad, or move the focus for those who asked for that.
func _key(k: InputEventKey) -> void:
	if not k.pressed:
		return
	if catching():
		get_viewport().set_input_as_handled()
		if k.is_action("back"):
			_caught("", "")
		elif not k.keycode in [KEY_SHIFT, KEY_CTRL, KEY_ALT, KEY_META]:
			_caught("key", Bindings.from_event(k))
		return
	use_pad(false)
	if not _keys_wanted():
		return
	var writing := get_viewport().gui_get_focus_owner() as TextEdit
	if writing != null and nav.scope() != null and nav.scope().is_ancestor_of(writing):
		# Arrows, Enter and Space belong to a long text. Tab goes on from it, and Escape only leaves it.
		if not k.keycode in [KEY_TAB, KEY_ESCAPE]:
			return
		_use_keys(true)
		nav.leave_text(writing)
		if k.keycode == KEY_TAB:
			nav.step(-1 if k.shift_pressed else 1)
		get_viewport().set_input_as_handled()
		return
	var typing := get_viewport().gui_get_focus_owner() is LineEdit
	var way: Vector2 = {KEY_UP: Vector2.UP, KEY_DOWN: Vector2.DOWN, KEY_LEFT: Vector2.LEFT, KEY_RIGHT: Vector2.RIGHT}.get(k.keycode, Vector2.ZERO)
	if nav.scope() == null or typing and k.keycode != KEY_TAB and way.y == 0.0:
		return
	if way != Vector2.ZERO:
		_use_keys(true)
		nav.move(way)
	elif k.keycode == KEY_TAB:
		_use_keys(true)
		nav.step(-1 if k.shift_pressed else 1)
	elif keys_on and k.keycode in [KEY_ENTER, KEY_KP_ENTER, KEY_SPACE] and not k.is_echo() and nav.current != null:
		if k.shift_pressed:
			nav.act("nav_second", true)
		else:
			nav.act("nav_accept", true)
			nav.act("nav_accept", false)
	else:
		return
	get_viewport().set_input_as_handled()


func _keys_wanted() -> bool:
	return Settings.on("key_focus") or keys_on or DisplayServer.accessibility_screen_reader_active() == 1


## The keyboard goes into the panels on screen, and leaves them again.
func focus_panels() -> void:
	if map == null:
		return
	if not on:
		_use_keys(true)
	if nav.in_hud:
		map.leave_hud()
	else:
		map.enter_hud()


# --- Sticks -----------------------------------------------------------------

## A stick with its middle and its square corners taken out. "l" moves, "r" looks.
func stick(which: String) -> Vector2:
	if not on:
		return Vector2.ZERO
	var left := (which == "l") != Settings.on("swap_sticks")
	var v := Vector2(Input.get_joy_axis(device, JOY_AXIS_LEFT_X if left else JOY_AXIS_RIGHT_X),
		Input.get_joy_axis(device, JOY_AXIS_LEFT_Y if left else JOY_AXIS_RIGHT_Y))
	var n := v.length()
	if n < 0.2:
		return Vector2.ZERO
	return v / n * minf(1.0, (n - 0.2) / 0.75)


func _process(delta: float) -> void:
	_deaf = maxf(0.0, _deaf - delta)
	_nudged = maxf(0.0, _nudged - NUDGE * delta)
	if catching() and Time.get_ticks_msec() > _catch_until:
		_caught("", "")
	if not on:
		return
	if nav.scope() == null:
		_dir = Vector2.ZERO
		return
	# The D-pad and the left stick walk through windows, and repeat while held.
	var want := Vector2.ZERO
	for a: String in _held.values():
		want = WAYS.get(a, want)
	var s := stick("l")
	if want == Vector2.ZERO and s.length() > DEAD:
		want = Vector2(signf(s.x), 0) if absf(s.x) > absf(s.y) else Vector2(0, signf(s.y))
	if want != _dir:
		_dir = want
		_repeat = FIRST_REPEAT
		if want != Vector2.ZERO:
			nav.move(want)
	elif want != Vector2.ZERO:
		_repeat -= minf(delta, LONGEST)
		if _repeat <= 0.0:
			_repeat = NEXT_REPEAT
			nav.move(want, true)
	nav.scroll(stick("r") * delta)
