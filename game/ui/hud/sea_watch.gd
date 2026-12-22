class_name SeaWatch
extends RefCounted
## Notices when ships of ours are in a fight, whether they shoot or are only shot at.

const SHIPS: Array[String] = ["galley", "frigate", "transport_cog", "trade_ship", "fishing_boat"]
## A battle is over this long after the last shot.
const CALM_MS := 24_000

var _strength: Dictionary = {}
var _last := -CALM_MS


func in_battle() -> bool:
	var now := Time.get_ticks_msec()
	var strength: Dictionary = {}
	for kind in SHIPS:
		for id: int in Game.my_units(kind):
			var u: Dictionary = Game.unit(id)
			var hp := float(u.get("hp", 0.0))
			strength[id] = hp
			if str(u.get("activity", "")) == "fighting" or hp < float(_strength.get(id, hp)) - 0.5:
				_last = now
	_strength = strength
	return now - _last < CALM_MS
