class_name Bindings
## Every action that can be put on another key or button. Actions live in Godot's `InputMap`; what the player changed is kept
## in the settings as `{action: {"keys": [...], "pad": "..."}}`. Keys are written "p65" by place on the keyboard and "k4194305"
## by what they type, buttons by the names of their pictures: "south", "l2", "up".

const LIMIT := 2

## Buttons by the place they have on every controller, in the order of `JoyButton`. Then the triggers, which are axes.
const BUTTONS: Array[String] = ["south", "east", "west", "north", "back", "guide", "start", "l3", "r3", "l1", "r1", "up", "down", "left", "right",
	"misc", "p1", "p2", "p3", "p4", "touch"]
const AXES := {"l2": JOY_AXIS_TRIGGER_LEFT, "r2": JOY_AXIS_TRIGGER_RIGHT}

## Where an action counts. Two actions may share a button when they never count at the same time.
const MAP := 1
const WINDOW := 2
const BOTH := 3

## `[heading, [[action, name, where, button], ...]]`. A button of "" means none; "-" that the action makes no sense on a pad.
## Default keys are in project.godot, and in `KEYS` for actions that only exist here.
# translate "what a key or button does"
const ACTIONS: Array[Array] = [
	["On the map", [
		["cam_up", "Move up", MAP, "-"], ["cam_left", "Move left", MAP, "-"], ["cam_down", "Move down", MAP, "-"], ["cam_right", "Move right", MAP, "-"],
		["zoom_in", "Look closer", MAP, "-"], ["zoom_out", "Look from further away", MAP, "-"],
		["pad_select", "Select, build, confirm", MAP, "south"], ["pad_order", "Give an order", MAP, "west"], ["back", "Back", BOTH, "east"],
		["pad_box", "Select several (hold)", MAP, "r2"], ["pad_wheel", "Orders and commands (hold)", MAP, "l2"],
		["home", "Fly home", MAP, "l3"], ["pad_prev_town", "Previous town", MAP, "l1"], ["pad_next_town", "Next town", MAP, "r1"],
		["next_idle", "Next idle squad", MAP, "right"], ["prev_idle", "Previous idle squad", MAP, "left"], ["next_alert", "Latest news", MAP, "up"],
		["box_select", "Start a selection box", MAP, "-"],
	]],
	["Building", [
		["pad_build", "Open the building shelf", MAP, "north"], ["tool_road", "Roads", MAP, ""], ["tool_wall", "Walls", MAP, ""],
		["tool_demolish", "Demolish", MAP, ""], ["overlay", "Map overlays", MAP, "r3"],
	]],
	["Windows", [
		["pad_windows", "All windows (hold)", MAP, "back"], ["pad_menu", "Menu", BOTH, "start"], ["focus_hud", "Into the panels on screen", MAP, "down"],
		["panel_tech", "Technologies", BOTH, ""], ["panel_realm", "Realm", BOTH, ""], ["panel_market", "Market", BOTH, ""],
		["panel_diplomacy", "Diplomacy", BOTH, ""], ["panel_heroes", "Heroes", BOTH, ""],
		["panel_chronicle", "Chronicle", BOTH, ""], ["panel_help", "Help", BOTH, ""],
		["chat", "Chat", MAP, ""], ["players", "Players (hold)", MAP, ""],
	]],
	["Inside windows", [
		["nav_accept", "Press", WINDOW, "south"], ["nav_second", "Second action", WINDOW, "west"], ["nav_tips", "Explanations on and off", WINDOW, "north"],
		["nav_up", "Up", WINDOW, "up"], ["nav_down", "Down", WINDOW, "down"], ["nav_left", "Left", WINDOW, "left"], ["nav_right", "Right", WINDOW, "right"],
		["nav_prev_tab", "Previous tab", WINDOW, "l1"], ["nav_next_tab", "Next tab", WINDOW, "r1"],
		["nav_prev_window", "Previous window", WINDOW, "l2"], ["nav_next_window", "Next window", WINDOW, "r2"],
		["nav_inspect", "Stop at everything that explains itself", WINDOW, "r3"],
	]],
	["Time", [
		["pause_game", "Pause", MAP, ""], ["speed_up", "Faster", MAP, ""], ["speed_down", "Slower", MAP, ""],
	]],
	["Drawers, cards and squads", [
		["slot_1", "Number 1", MAP, "-"], ["slot_2", "Number 2", MAP, "-"], ["slot_3", "Number 3", MAP, "-"], ["slot_4", "Number 4", MAP, "-"],
		["slot_5", "Number 5", MAP, "-"], ["slot_6", "Number 6", MAP, "-"], ["slot_7", "Number 7", MAP, "-"], ["slot_8", "Number 8", MAP, "-"],
		["slot_9", "Number 9", MAP, "-"], ["slot_10", "Number 10", MAP, "-"],
	]],
]

## Without these nobody gets anywhere in a window, not even to the settings to put things right. They always have a button of
## their own.
const VITAL: Array[String] = ["nav_accept", "back", "nav_up", "nav_down", "nav_left", "nav_right"]

const KEYS := {
	"panel_heroes": ["p74"], "box_select": ["p66"], "focus_hud": ["k4194337"], "slot_1": ["p49"], "slot_2": ["p50"], "slot_3": ["p51"], "slot_4": ["p52"], "slot_5": ["p53"],
	"slot_6": ["p54"], "slot_7": ["p55"], "slot_8": ["p56"], "slot_9": ["p57"], "slot_10": ["p48"],
}

## The keys that have words on them. Others are called by their sign.
# translate "key on a keyboard"
const KEY_NAMES: Array[String] = ["Escape", "Tab", "Backspace", "Enter", "Kp Enter", "Insert", "Delete", "Pause", "Print Screen", "Home", "End", "Left", "Up", "Right", "Down", "PageUp",
	"PageDown", "Shift", "Ctrl", "Alt", "Meta", "CapsLock", "NumLock", "ScrollLock", "Menu", "Space", "Comma", "Period", "Minus", "Plus", "Equal", "Slash", "BackSlash", "Semicolon",
	"Apostrophe", "BracketLeft", "BracketRight", "QuoteLeft", "Less", "Kp Add", "Kp Subtract", "Kp Multiply", "Kp Divide"]

## What came with the game, by action: `{"keys": Array[String], "pad": String}`.
static var _defaults: Dictionary = {}


## Reads the usual bindings and puts the player's own over them. Called once, before anything asks for a key.
static func setup() -> void:
	if _defaults.is_empty():
		for group in ACTIONS:
			for a: Array in group[1]:
				var id := str(a[0])
				var keys: Array[String] = []
				if InputMap.has_action(id):
					for e in InputMap.action_get_events(id):
						if e is InputEventKey:
							keys.append(_write(e as InputEventKey))
				else:
					InputMap.add_action(id)
					keys.assign(KEYS.get(id, []) as Array)
				_defaults[id] = {"keys": keys, "pad": str(a[3])}
	_repair()
	apply()


## Puts everything into the `InputMap`.
static func apply() -> void:
	for id: String in _defaults:
		InputMap.action_erase_events(id)
		for k in keys_of(id):
			InputMap.action_add_event(id, _read(k))
		var b := button_of(id)
		if AXES.has(b):
			var m := InputEventJoypadMotion.new()
			m.axis = AXES[b]
			m.axis_value = 1.0
			InputMap.action_add_event(id, m)
		elif BUTTONS.has(b):
			var e := InputEventJoypadButton.new()
			e.button_index = BUTTONS.find(b) as JoyButton
			InputMap.action_add_event(id, e)


static func _write(e: InputEventKey) -> String:
	return "p%d" % e.physical_keycode if e.keycode == KEY_NONE else "k%d" % e.keycode


static func _read(k: String) -> InputEventKey:
	var e := InputEventKey.new()
	if k.begins_with("p"):
		e.physical_keycode = k.substr(1).to_int() as Key
	else:
		e.keycode = k.substr(1).to_int() as Key
	return e


## How a pressed key is kept: by place for letters and digits, so that it means the same on every layout.
static func from_event(e: InputEventKey) -> String:
	var place := e.physical_keycode
	return "p%d" % place if place >= KEY_A and place <= KEY_Z or place >= KEY_0 and place <= KEY_9 else "k%d" % (e.keycode if e.keycode != KEY_NONE else place)


static func _mine() -> Dictionary:
	return Settings.value("bindings")


static func keys_of(id: String) -> Array[String]:
	var out: Array[String] = []
	var own: Dictionary = _mine().get(id, {})
	out.assign(own.get("keys", (_defaults.get(id, {}) as Dictionary).get("keys", [])) as Array)
	return out


static func button_of(id: String) -> String:
	return str((_mine().get(id, {}) as Dictionary).get("pad", (_defaults.get(id, {}) as Dictionary).get("pad", "")))


## Whether an action can be put on a controller at all. The sticks do the rest.
static func on_pad(id: String) -> bool:
	return str((_defaults[id] as Dictionary)["pad"]) != "-"


static func on_keys(id: String) -> bool:
	return not id.begins_with("pad_") and not id.begins_with("nav_")


static func is_own(id: String) -> bool:
	return keys_of(id) != (_defaults[id] as Dictionary)["keys"] or button_of(id) != str((_defaults[id] as Dictionary)["pad"])


static func _put(id: String, what: String, value: Variant) -> void:
	var all := _mine().duplicate(true)
	var own: Dictionary = all.get_or_add(id, {})
	own[what] = value
	if own.get("keys", (_defaults[id] as Dictionary)["keys"]) == (_defaults[id] as Dictionary)["keys"] and str(own.get("pad", (_defaults[id] as Dictionary)["pad"])) == str((_defaults[id] as Dictionary)["pad"]):
		all.erase(id)
	Settings.put("bindings", all)
	apply()


## Puts an action on a key: its `place`th, or one more.
static func set_key(id: String, place: int, key: String) -> void:
	var keys := keys_of(id)
	if place < keys.size():
		keys[place] = key
	else:
		keys.append(key)
	_put(id, "keys", keys.slice(0, LIMIT))


## Puts an action on a button, or on none. Where that would cost a vital action its own, the two change places. False if even
## that would leave somebody stuck, and then nothing changes.
static func set_button(id: String, button: String) -> bool:
	var before := _mine()
	var old := button_of(id)
	_put(id, "pad", button)
	for other in _sharing(id):
		if VITAL.has(id) or VITAL.has(other):
			_put(other, "pad", old)
	if _usable():
		return true
	Settings.put("bindings", before)
	apply()
	return false


## Whether an action may go without a button.
static func can_clear(id: String) -> bool:
	return on_pad(id) and not VITAL.has(id)


## Actions that count in the same place and are on the same button.
static func _sharing(id: String) -> Array[String]:
	var out: Array[String] = []
	var button := button_of(id)
	if not _exists(button):
		return out
	var where := int(spec(id)[2])
	for group in ACTIONS:
		for a: Array in group[1]:
			if str(a[0]) != id and int(a[2]) & where != 0 and button_of(str(a[0])) == button:
				out.append(str(a[0]))
	return out


static func _exists(button: String) -> bool:
	return BUTTONS.has(button) or AXES.has(button)


## Every vital action has a button that means nothing else where it counts.
static func _usable() -> bool:
	return VITAL.all(func(id: String) -> bool: return _exists(button_of(id)) and _sharing(id).is_empty())


## Settings from before that was looked after, or changed by hand: whatever is in the way goes back to its usual button.
static func _repair() -> void:
	if _usable():
		return
	var all := _mine().duplicate(true)
	for id in VITAL:
		_forget_button(all, id)
	Settings.put("bindings", all)
	for id in VITAL:
		for other in _sharing(id):
			_forget_button(all, other)
	Settings.put("bindings", all)


static func _forget_button(all: Dictionary, id: String) -> void:
	if all.has(id):
		(all[id] as Dictionary).erase("pad")
		if (all[id] as Dictionary).is_empty():
			all.erase(id)


static func clear_keys(id: String) -> void:
	_put(id, "keys", [] as Array[String])


static func reset(id := "") -> void:
	if id.is_empty():
		Settings.put("bindings", {})
	else:
		# Whoever sits on its usual button by now may have to move.
		set_button(id, str((_defaults[id] as Dictionary)["pad"]))
		var all := _mine().duplicate(true)
		if all.has(id):
			(all[id] as Dictionary).erase("keys")
			if button_of(id) == str((_defaults[id] as Dictionary)["pad"]):
				all.erase(id)
		Settings.put("bindings", all)
	apply()


static func spec(id: String) -> Array:
	for group in ACTIONS:
		for a: Array in group[1]:
			if a[0] == id:
				return a
	return []


## Other actions that would answer to the same key or button at the same time.
static func conflicts(id: String) -> Array[String]:
	var out: Array[String] = []
	var where := int(spec(id)[2])
	var keys := keys_of(id)
	var button := button_of(id)
	for group in ACTIONS:
		for a: Array in group[1]:
			var other := str(a[0])
			if other == id or int(a[2]) & where == 0:
				continue
			if on_keys(id) and on_keys(other) and keys_of(other).any(func(k: String) -> bool: return keys.has(k)):
				out.append(other)
			elif button.length() > 1 and button_of(other) == button:
				out.append(other)
	return out


## The action a button means in a place, "" for none.
static func action_for(button: String, where: int) -> String:
	for group in ACTIONS:
		for a: Array in group[1]:
			if int(a[2]) & where != 0 and button_of(str(a[0])) == button:
				return str(a[0])
	return ""


static func title(id: String) -> String:
	return Say.known(str(spec(id)[1]), {}, "what a key or button does")


## A key as printed on this keyboard.
static func key_name(k: String) -> String:
	var e := _read(k)
	var code := e.keycode
	if code == KEY_NONE and DisplayServer.get_name() != "headless":
		code = DisplayServer.keyboard_get_keycode_from_physical(e.physical_keycode)
	var name := OS.get_keycode_string(code if code != KEY_NONE else e.physical_keycode)
	return Say.known(name, {}, "key on a keyboard") if name in KEY_NAMES else name
