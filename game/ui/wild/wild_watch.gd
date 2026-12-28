class_name WildWatch
extends RefCounted
## Notices when nature strikes our own land, or is about to, for the music. A warning alone is for the strip and the bell.

## A danger counts from this many ticks before it breaks loose.
const SOON := 200
## It is over this long after the last of it, so that a short one does not cut its music off.
const CALM_MS := 30_000

var _last := -CALM_MS


func in_danger() -> bool:
	return notice(Wild.own().get("hazards", []) as Array, Time.get_ticks_msec())


## The same for these dangers at this moment.
func notice(hazards: Array, now: int) -> bool:
	if hazards.any(strikes):
		_last = now
	return now - _last < CALM_MS


## Whether something of ours is in its path, and its time has come.
static func strikes(h: Dictionary) -> bool:
	if not bool(h["ours"]) or int(h["exposed"]) <= 0:
		return false
	var stage := str(h["stage"])
	return stage == "raging" or stage == "omen" and int(h["ticks_left"]) <= SOON
