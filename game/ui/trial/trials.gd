class_name Trials
extends RefCounted
## Everything the screens about scenarios share: words for tallies and marks, and the best results so far, which are kept in
## user://records.cfg.

const PATH := "user://records.cfg"
const MEDALS: Array[String] = ["bronze", "silver", "gold"]
const PLACES: Array[String] = ["1st", "2nd", "3rd", "4th", "5th", "6th"]
## Finished games that were counted, so that opening one again does not count it twice.
const REMEMBERED := 60

## The world being played: its save name, or the address of a server.
static var world := ""
## The scenario whose card the title screen should show at once, for another try.
static var again := ""


## Off to a world. A `fresh` one may have the name of one that was deleted, and is taught from the start.
static func enter(name: String, fresh: bool) -> void:
	world = name
	if fresh:
		Guide.forget()


## Our scenario, as the server tells it. Empty in an ordinary world.
static func now() -> Dictionary:
	var t: Variant = Db.own().get("trial")
	return t if t is Dictionary else {}


static func def(id: String) -> Dictionary:
	return Db.entry("scenarios", id)


## Scenarios in the order of their cards.
static func all() -> Array[Dictionary]:
	var out: Array[Dictionary] = []
	for d: Dictionary in Db.list("scenarios"):
		if not bool(d["lesson"]):
			out.append(d)
	return out


## A name for a new world that is not taken yet.
static func fresh_name(base: String) -> String:
	var name := base
	var n := 2
	while Game.save_exists(name):
		name = "%s %d" % [base, n]
		n += 1
	return name


static func picture(id: String, height := 128.0) -> Control:
	var pic := TextureRect.new()
	pic.texture = Ui.sprite("ui", "scenario/" + id)
	pic.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	pic.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	pic.custom_minimum_size = Vector2(height * 1.5, height)
	pic.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var frame := Ui.box("PageInsetPanel", pic)
	frame.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	frame.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	frame.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return frame


# --- Words --------------------------------------------------------------------

## A tally in words, such as "43 people".
static func tally(d: Dictionary, value: int) -> String:
	match str(d["tally"]):
		"people":
			return "%d people" % value
		"least_people":
			return "%d people in the smaller town" % value
		"trade_gold":
			return "%s gold from trade" % Ui.num(value)
		"rank":
			return "%s place" % PLACES[clampi(value - 1, 0, PLACES.size() - 1)] if value > 0 else "No place yet"
		"waves":
			return "1 attack seen off" if value == 1 else "%d attacks seen off" % value
	return ""


## What a medal takes, in words.
static func mark(d: Dictionary, medal: int) -> String:
	var m := int((d["marks"] as PackedInt32Array)[medal])
	match str(d["contest"]):
		"race":
			return "Within %d minutes" % m
		"siege":
			return "%d attacks" % m
	match str(d["tally"]):
		"rank":
			return "%s place" % PLACES[m - 1] + (" or better" if m > 1 else "")
		"least_people":
			return "%d people in each" % m
	return "%d people" % m


## How long a game takes at most.
static func length(d: Dictionary) -> String:
	return "%d minutes" % int(d["minutes"]) if int(d["minutes"]) > 0 else "about 30 minutes"


# --- Best results ---------------------------------------------------------------

## `{medal: 0..2 or -1, value, ticks, runs}`, or empty if this was never played to the end.
static func best(id: String) -> Dictionary:
	var file := ConfigFile.new()
	if file.load(PATH) != OK or not file.has_section_key("best", id):
		return {}
	var v: Variant = file.get_value("best", id)
	return v if v is Dictionary and (v as Dictionary).has_all(["medal", "value", "ticks", "runs"]) else {}


## Whether this game, once over, has already been counted.
static func counted(t: Dictionary) -> bool:
	return _noted("done", t)


## Whether we were in this game before it was over. Who comes to rule along afterwards has not earned anything.
static func played(t: Dictionary) -> bool:
	return _noted("played", t)


static func play(t: Dictionary) -> void:
	if not played(t):
		var file := ConfigFile.new()
		file.load(PATH)
		_note(file, "played", t)
		file.save(PATH)


static func _noted(list: String, t: Dictionary) -> bool:
	var file := ConfigFile.new()
	return file.load(PATH) == OK and (file.get_value(list, "worlds", PackedStringArray()) as PackedStringArray).has(_key(t))


static func _note(file: ConfigFile, list: String, t: Dictionary) -> void:
	var worlds: PackedStringArray = file.get_value(list, "worlds", PackedStringArray())
	worlds.append(_key(t))
	file.set_value(list, "worlds", worlds.slice(maxi(0, worlds.size() - REMEMBERED)))


## Writes down a finished game. True if it is the best so far.
static func record(t: Dictionary) -> bool:
	if counted(t):
		return false
	var id := str(t["scenario"])
	var old := best(id)
	var file := ConfigFile.new()
	file.load(PATH)
	_note(file, "done", t)
	var new := {"medal": MEDALS.find(str(t["medal"])), "value": int(t["value"]), "ticks": int(t["elapsed"]), "runs": int(old.get("runs", 0)) + 1}
	var better := old.is_empty() or beats(def(id), new, old)
	if not better:
		new = old.merged({"runs": new["runs"]}, true)
	file.set_value("best", id, new)
	file.save(PATH)
	return better


static func _key(t: Dictionary) -> String:
	# Names, addresses and even lengths repeat themselves, the number of a world does not.
	return "%s|%s" % [t["world"], t["scenario"]]


static func beats(d: Dictionary, a: Dictionary, b: Dictionary) -> bool:
	if int(a["medal"]) != int(b["medal"]):
		return int(a["medal"]) > int(b["medal"])
	if str(d["contest"]) == "race" and int(a["medal"]) >= 0:
		return int(a["ticks"]) < int(b["ticks"])
	if str(d["tally"]) == "rank":
		return int(a["value"]) < int(b["value"])
	return int(a["value"]) > int(b["value"])


## The best result in words.
static func best_text(d: Dictionary, b: Dictionary) -> String:
	if str(d["contest"]) == "race" and int(b["medal"]) >= 0:
		return "in %s" % Ui.ticks(float(b["ticks"]))
	return tally(d, int(b["value"]))
