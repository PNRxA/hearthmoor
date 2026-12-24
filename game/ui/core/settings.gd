extends Node
## Player preferences, saved to user://settings.cfg. Autoload `Settings`.

signal changed(key: String)

const PATH := "user://settings.cfg"
const DEFAULTS := {
	"vol_master": 0.8, "vol_music": 0.6, "vol_ambience": 0.7, "vol_sfx": 0.8,
	"ui_scale": 1.0, "fullscreen": false, "vsync": true,
	"edge_scroll": true, "screen_shake": true, "weather": true, "markers": false, "hints": true, "show_health": false,
	"grid": false, "quality": "high", "max_fps": 0, "show_fps": false,
	"reduced_motion": false, "reduced_flashing": false, "palette": "usual", "high_contrast": false, "plain_font": false, "text_size": 1.0,
	"captions": false, "tap_drag": false, "rest_in_windows": false, "key_focus": false, "half_speed": false,
	"vibration": true, "pad_glyphs": "auto", "swap_sticks": false, "invert_zoom": false, "hold_wheels": true, "cursor_speed": 1.0, "bindings": {},
	"hide_ip_hosting": false, "hide_ip_joining": false, "hide_codes": false, "join_by": "",
	"name": "", "language": "", "culture": "aldermoor",
}

## For the first start on a Steam Deck: a small screen close to the eyes, and a battery.
const DECK := {"fullscreen": true, "text_size": 1.25, "max_fps": 60, "edge_scroll": false, "quality": "medium"}

var _values: Dictionary = DEFAULTS.duplicate()
## `{address, name}` of servers joined before, newest first. With `code: true`, the address is the code of a server that keeps it.
var recent_servers: Array[Dictionary] = []
var _file := ConfigFile.new()
var _meter: Control


func _ready() -> void:
	if _file.load(PATH) == OK:
		for key: String in DEFAULTS:
			var v: Variant = _file.get_value("settings", key, DEFAULTS[key])
			if typeof(v) == typeof(DEFAULTS[key]):
				_values[key] = v
		for s: Variant in _file.get_value("servers", "recent", []) as Array:
			if s is Dictionary:
				recent_servers.append(s as Dictionary)
	elif OS.get_environment("SteamDeck") == "1":
		_values.merge(DECK, true)
	if text("name").is_empty():
		var user := OS.get_environment("USER" if OS.get_name() != "Windows" else "USERNAME")
		_values["name"] = "Ruler" if user.is_empty() or user == "root" else user.capitalize().left(24)
	Say.follow_settings()
	_apply_window()
	_apply_audio()
	# `Ui` comes to life after us.
	_apply_meter.call_deferred()


func value(key: String) -> Variant:
	return _values[key]


func on(key: String) -> bool:
	return bool(_values[key])


func num(key: String) -> float:
	return float(_values[key])


func text(key: String) -> String:
	return str(_values[key])


func put(key: String, v: Variant) -> void:
	if _values[key] == v:
		return
	_values[key] = v
	if key.begins_with("vol_"):
		_apply_audio()
	elif key in ["fullscreen", "vsync", "max_fps"]:
		_apply_window()
	elif key == "show_fps":
		_apply_meter()
	elif key == "language" and not Say.follow_settings():
		_save_soon()
		return
	changed.emit(key)
	_save_soon()


func remember_server(address: String, server_name: String, by_code := false) -> void:
	recent_servers = recent_servers.filter(func(s: Dictionary) -> bool: return s.get("address", "") != address)
	var entry := {"address": address, "name": server_name}
	if by_code:
		entry["code"] = true
	recent_servers.push_front(entry)
	recent_servers.resize(mini(recent_servers.size(), 5))
	_save_soon()


func forget_server(address: String) -> void:
	recent_servers = recent_servers.filter(func(s: Dictionary) -> bool: return s.get("address", "") != address)
	_save_soon()


var _save_queued := false


func _save_soon() -> void:
	if _save_queued:
		return
	_save_queued = true
	await get_tree().create_timer(0.4).timeout
	_save_queued = false
	_save()


func _notification(what: int) -> void:
	if what == NOTIFICATION_WM_CLOSE_REQUEST and _save_queued:
		_save()


func _save() -> void:
	for key: String in _values:
		_file.set_value("settings", key, _values[key])
	_file.set_value("servers", "recent", recent_servers)
	_file.save(PATH)


func _apply_window() -> void:
	Engine.max_fps = int(_values["max_fps"])
	if DisplayServer.get_name() == "headless":
		return
	var full := on("fullscreen")
	var is_full := DisplayServer.window_get_mode() == DisplayServer.WINDOW_MODE_FULLSCREEN
	if full != is_full:
		DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_FULLSCREEN if full else DisplayServer.WINDOW_MODE_WINDOWED)
	DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_ENABLED if on("vsync") else DisplayServer.VSYNC_DISABLED)


## The frame counter lies over everything, on the title screen too.
func _apply_meter() -> void:
	if on("show_fps") and _meter == null:
		_meter = Ui.layer_root(90, self)
		_meter.add_child(FpsMeter.new())
	elif not on("show_fps") and _meter != null:
		_meter.get_parent().queue_free()
		_meter = null


func _apply_audio() -> void:
	for bus: String in ["Master", "Music", "Ambience", "Sfx"]:
		var i := AudioServer.get_bus_index(bus)
		if i < 0:
			AudioServer.add_bus()
			i = AudioServer.bus_count - 1
			AudioServer.set_bus_name(i, bus)
			AudioServer.set_bus_send(i, "Master")
		var v := num("vol_" + bus.to_lower())
		AudioServer.set_bus_volume_db(i, linear_to_db(v * v))
		AudioServer.set_bus_mute(i, v <= 0.001)
