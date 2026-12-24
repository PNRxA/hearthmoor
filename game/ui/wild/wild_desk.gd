class_name WildDesk
extends Node
## Watches the wild during a game: a strip for whatever is coming, and the bell when it is new. Does nothing in a world
## where nature keeps quiet.

var _hud: Hud
var _strip: WildStrip
## Dangers that have been rung for.
var _rung: Dictionary = {}


func _init(hud: Hud) -> void:
	_hud = hud


func _ready() -> void:
	Game.nature_updated.connect(refresh)
	refresh()


func refresh() -> void:
	if not Wild.awake():
		return
	if _strip == null:
		_strip = WildStrip.new(_hud)
		_strip.visible = false
		_hud._left.add_child(_strip)
		_hud._left.move_child(_strip, 1)
		_strip.minimum_size_changed.connect(func() -> void: _hud.layout.call_deferred())
		_strip.visibility_changed.connect(func() -> void: _hud.layout.call_deferred())
	var list := Wild.pressing()
	var there := (Wild.own().get("hazards", []) as Array).map(func(h: Dictionary) -> int: return int(h["id"]))
	for id: int in _rung.keys():
		if not there.has(id):
			_rung.erase(id)
	_strip.show_list(list)
	for h: Dictionary in list:
		var id := int(h["id"])
		if _rung.has(id) or not bool(h["ours"]):
			continue
		_rung[id] = true
		if str(h["stage"]) == "omen":
			Sound.play("omen")


## What the strip takes from the column it stands in.
func height() -> float:
	return _strip.get_combined_minimum_size().y + 6.0 if _strip != null and _strip.visible else 0.0
