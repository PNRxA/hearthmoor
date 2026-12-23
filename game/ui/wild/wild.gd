class_name Wild
## What the interface knows about floods, fires and beasts, and how it says it.

const FORCE: Array[String] = ["", "mild", "strong", "fierce"]
const STAGES := {"omen": "On its way", "raging": "Raging", "aftermath": "Over"}


## Shown instead of what is going on, by tests.
static var pretend: Dictionary = {}


static func own() -> Dictionary:
	return Game.nature() if pretend.is_empty() else pretend


## Nature has a will of its own in this world.
static func awake() -> bool:
	return own().get("wildness") != null


static func def(id: String) -> Dictionary:
	return Db.entry("hazards", id)


## Those that concern us, or that we could help with, the most urgent first.
static func pressing() -> Array[Dictionary]:
	var all: Array[Dictionary] = []
	for h: Dictionary in own().get("hazards", []):
		if bool(h["ours"]) and str(h["stage"]) != "aftermath" or needy(h) != -1:
			all.append(h)
	all.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return _rank(a) < _rank(b))
	return all


## The first realm that could still use our help with it, or -1.
static func needy(h: Dictionary) -> int:
	for a: Dictionary in h["aid"]:
		if not bool(a["sent"]):
			return int(a["to"])
	return -1


static func _rank(h: Dictionary) -> int:
	var at := ["raging", "omen", "aftermath"].find(str(h["stage"]))
	return at * 100_000 + int(h["ticks_left"]) + (0 if bool(h["ours"]) else 1_000_000)


## How ready we are: "All 5 buildings in its path are ready".
static func readiness(h: Dictionary) -> String:
	var n := int(h["exposed"])
	var ready := int(h["ready"])
	if str(h["kind"]) == "blizzard" and n > 0:
		return "There is firewood for all of it" if ready >= n else "There is not enough firewood"
	if str(h["kind"]) == "gale":
		if n == 0:
			return "None of our ships are in its path"
		if ready >= n:
			return "Our one ship is safe in port" if n == 1 else "All %d of our ships are safe in port" % n
		return "%d of %d ships safe in port" % [ready, n]
	if n == 0:
		return "Nothing of ours is in its path"
	if ready >= n:
		return "The one building in its path is ready" if n == 1 else "All %d buildings in its path are ready" % n
	return "%d of %d in its path ready" % [ready, n]


static func when(h: Dictionary) -> String:
	match str(h["stage"]):
		"omen":
			return "in %s" % Ui.ticks(float(h["ticks_left"]))
		"raging":
			return "for %s" % Ui.ticks(float(h["ticks_left"]))
	return "over"


static func tip(h: Dictionary) -> String:
	var d := def(str(h["kind"]))
	var t := "%s\n%s\n---\n%s, %s." % [d["name"], d["desc"], STAGES[str(h["stage"])], FORCE[clampi(int(h["force"]), 1, 3)]]
	if str(h["stage"]) != "aftermath":
		t += "\n%s." % readiness(h)
	for a: String in d["advice"]:
		t += "\n[i info] %s" % a
	return t


## What a kind of danger does and what helps, for those who want to be ready early.
static func kind_tip(id: String) -> String:
	var d := def(id)
	var t := "%s\n%s\n---" % [d["name"], d["desc"]]
	for a: String in d["advice"]:
		t += "\n[i info] %s" % a
	return t


static func legend_tip(l: Dictionary) -> String:
	var d := Db.entry("legends", str(l["legend"]))
	var t := "%s\n%s\n---" % [d["name"], d["desc"]]
	if str(l["fate"]) != "wild":
		return t + "\n" + "\n".join(d[str(l["fate"])] as Array)
	for fate: String in ["hunted", "tamed", "spared"]:
		t += "\n[i legend_fate/%s] %s: %s" % [fate, Db.label("legend_fates", fate), ", ".join(d[fate] as Array)]
	return t


static func send(h: Dictionary, a: Dictionary) -> void:
	Game.command("send_aid", {"hazard": int(h["id"]), "to": int(a["to"])})
