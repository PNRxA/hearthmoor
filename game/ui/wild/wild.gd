class_name Wild
## What the interface knows about floods, fires and beasts, and how it says it.

# translate "how strong a danger is"
const FORCE: Array[String] = ["", "Mild", "Strong", "Fierce"]
# translate "stage of a danger"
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
		return Say.t("There is firewood for all of it") if ready >= n else Say.t("There is not enough firewood")
	if str(h["kind"]) == "gale":
		if n == 0:
			return Say.t("None of our ships are in its path")
		if ready >= n:
			return Say.n(n, "Our {n} ship is safe in port", "All {n} of our ships are safe in port")
		return Say.t("Ships safe in port: {n} of {all}", {n = int(ready), all = int(n)})
	if n == 0:
		return Say.t("Nothing of ours is in its path")
	if ready >= n:
		return Say.n(n, "The {n} building in its path is ready", "All {n} buildings in its path are ready")
	return Say.t("Ready in its path: {n} of {all}", {n = int(ready), all = int(n)})


static func when(h: Dictionary) -> String:
	match str(h["stage"]):
		"omen":
			# translators: a danger is near, such as "in 3 min"
			return Say.t("in {time}", {time = Ui.ticks(float(h["ticks_left"]))})
		"raging":
			# translators: a danger goes on, such as "for 3 min"
			return Say.t("for {time}", {time = Ui.ticks(float(h["ticks_left"]))})
	# translators: instead of the time a danger still takes
	return Say.t("over")


static func stage(h: Dictionary) -> String:
	return Say.known(str(STAGES[str(h["stage"])]), {}, "stage of a danger")


static func force(h: Dictionary) -> String:
	return Say.known(FORCE[clampi(int(h["force"]), 1, 3)], {}, "how strong a danger is")


static func tip(h: Dictionary) -> String:
	var d := def(str(h["kind"]))
	var t := "%s\n%s\n---\n%s" % [d["name"], d["desc"], Say.sentences([Say.stop(stage(h)), Say.stop(force(h))])]
	if str(h["stage"]) != "aftermath":
		t += "\n" + Say.stop(readiness(h))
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
		return t + "\n" + "\n".join(_texts(d[str(l["fate"])] as Array))
	for fate: String in ["hunted", "tamed", "spared"]:
		t += "\n[i legend_fate/%s] %s: %s" % [fate, Db.label("legend_fates", fate), Say.many(_texts(d[fate] as Array))]
	return t


static func _texts(effects: Array) -> PackedStringArray:
	return PackedStringArray(effects.map(func(e: Dictionary) -> String: return str(e["text"])))


static func send(h: Dictionary, a: Dictionary) -> void:
	Game.command("send_aid", {"hazard": int(h["id"]), "to": int(a["to"])})
