class_name Soundscape
## Which pieces belong to our realm besides the season, and which background sounds belong to what the camera shows.

## One calm piece in so many, see `Sound.set_mood`.
const OFTEN := {"people": 3, "journey": 6, "faith": 9}

## Layers of background sound at once.
const MOST := 4
## From this share of the view on the land is heard, and from this one on it is as loud as it gets.
const LAND := Vector2(0.25, 0.7)
## By how much birds, crickets and the winter wind step back for each kind of land.
const STEP_BACK := {"forest": -3.0, "desert": -8.0, "snowfield": -10.0}
const TRADE: Array[String] = ["market", "trading_post"]
const PORT: Array[String] = ["dock", "shipyard", "fishery"]


## Pieces for now and then, `{id: one calm piece in so many}`. `people` is a culture, or "".
static func asides(people: String, travelling: bool, devout: bool) -> Dictionary:
	var out := {}
	# A journey ends one day, so it goes first.
	if travelling:
		out["journey"] = OFTEN["journey"]
	if not people.is_empty():
		out["people_" + people] = OFTEN["people"]
	if devout:
		out["faith"] = OFTEN["faith"]
	return out


## Whether a faith means something to our realm. `faith` is `own().faith`.
static func devout(faith: Dictionary) -> bool:
	return faith.get("founded") != null or (faith.get("towns", []) as Array).any(func(t: Dictionary) -> bool: return t["keeps"] != null)


## `{id: volume offset in dB}` for `Sound.set_ambience`. `seen` is `WorldView.earshot()`, `hall` whether a town hall of ours is in view, and
## `has` says whether there is a recording: what is missing makes no room for itself.
static func layers(world: Dictionary, seen: Dictionary, hall: bool, has: Callable) -> Dictionary:
	var t := float(world.get("time_of_day", 0.5))
	var night := t < 0.22 or t > 0.8
	var first := "crickets_night" if night else "birds_day"
	if str(world.get("weather", "")) in ["rain", "storm"]:
		first = "rain"
	elif str(world.get("season", "")) == "winter":
		first = "wind_winter"
	var base := 0.0
	var more := {}

	var shares := {"forest": float(seen["woods"]), "desert": float(seen["sand"]), "snowfield": float(seen["snow"])}
	var land := ""
	for id: String in shares:
		if has.call(id) and float(shares[id]) > maxf(LAND.x, float(shares.get(land, 0.0))):
			land = id
	if not land.is_empty():
		var full := clampf(inverse_lerp(LAND.x, LAND.y, float(shares[land])), 0.0, 1.0)
		more[land] = roundf(lerpf(-14.0, -2.0, full))
		if first != "rain":
			base = roundf(float(STEP_BACK[land]) * full)

	var port := _nearest(seen, PORT) if has.call("harbour") else -1.0
	if port >= 0.0:
		more["harbour"] = roundf(lerpf(-12.0, -2.0, port))
	var wet := float(seen["water"])
	if wet > 0.12:
		more["waves"] = lerpf(-12.0, 0.0, minf(1.0, wet * 1.6)) - roundf(6.0 * maxf(0.0, port))

	var trade := _nearest(seen, TRADE) if has.call("market") and not night else -1.0
	if trade >= 0.0:
		more["market"] = roundf(lerpf(-12.0, -3.0, trade))
	if hall and not night:
		more["town_bustle"] = -3.0 - roundf(6.0 * maxf(0.0, trade))

	var out := {first: base}
	var loudest := more.keys()
	loudest.sort_custom(func(a: String, b: String) -> bool: return float(more[a]) > float(more[b]))
	for id: String in loudest.slice(0, MOST - 1):
		out[id] = more[id]
	return out


## How near the nearest of these buildings is, or -1 without any.
static func _nearest(seen: Dictionary, kinds: Array[String]) -> float:
	var near := -1.0
	for kind in kinds:
		near = maxf(near, float((seen["places"] as Dictionary).get(kind, -1.0)))
	return near
