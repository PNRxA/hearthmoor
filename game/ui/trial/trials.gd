class_name Trials
extends RefCounted
## Everything the screens about scenarios share: words for tallies and marks, and the best results so far, which are kept in
## user://records.cfg.

const PATH := "user://records.cfg"
const MEDALS: Array[String] = ["bronze", "silver", "gold"]
const PLACES: Array[String] = ["1st", "2nd", "3rd", "4th", "5th", "6th", "7th", "8th", "9th", "10th", "11th", "12th", "13th", "14th", "15th", "16th"]
## What the catalogue calls a scenario that a player has made, while a world with one is open.
const ADDED := "added_scenario"
## Finished games that were counted, so that opening one again does not count it twice.
const REMEMBERED := 60

## The world being played: its save name, or the address of a server.
static var world := ""
## The scenario whose card the title screen should show at once, for another try.
static var again := ""
## The world is only being tried out from the workshop, so its results do not count.
static var draft := false


## Off to a world. A `fresh` one may have the name of one that was deleted, and is taught from the start.
static func enter(name: String, fresh: bool, only_trying := false) -> void:
	world = name
	draft = only_trying
	if fresh:
		Guide.forget()


## Our scenario, as the server tells it. Empty in an ordinary world.
static func now() -> Dictionary:
	var t: Variant = Db.own().get("trial")
	return t if t is Dictionary else {}


static func def(id: String) -> Dictionary:
	return Db.entry("scenarios", id)


## The scenarios of the game, in the order of their cards.
static func all() -> Array[Dictionary]:
	var out: Array[Dictionary] = []
	for d: Dictionary in Db.list("scenarios"):
		if not bool(d["lesson"]) and str(d["id"]) != ADDED:
			out.append(d)
	return out


## The scenarios players have made that can be played, as entries of the workshop. Those of mods are called `mod/scenario`.
static func made() -> Array[Dictionary]:
	var out: Array[Dictionary] = []
	for e: Dictionary in Workshop.list("scenario"):
		if (e["problems"] as Array).is_empty():
			out.append({"id": e["id"], "name": e["name"], "map": e.get("map"), "sample": e["sample"]})
	for m: Dictionary in Workshop.list("mod"):
		for s: Dictionary in m.get("scenarios", []):
			out.append({"id": s["id"], "name": s["name"], "map": null})
	return out


## A scenario as it is written in its file, in the words of the catalogue, so that the same screens can show it.
static func from_file(f: Dictionary) -> Dictionary:
	# Somebody wrote it by hand, perhaps, so nothing is certain to be what it should be.
	var part := func(key: String) -> Dictionary:
		var v: Variant = f.get(key)
		return v if v is Dictionary else {}
	var number := func(v: Variant) -> int:
		return int(v) if v is int or v is float else 0
	var endings: Dictionary = part.call("endings")
	var contest: Dictionary = part.call("contest")
	var race := str(contest.get("kind", "")) == "race"
	var marks := PackedInt32Array([0, 0, 0])
	var three: Variant = contest.get("minutes" if race else "marks")
	if three is Array:
		for i in mini(3, (three as Array).size()):
			marks[i] = number.call((three as Array)[i])
	var of := str(contest.get("of", ""))
	var counted := ""
	if not of.is_empty():
		counted = Db.label("resources", of) if str(contest.get("counts")) == "stock" else _building(of, f)
	return {"id": ADDED, "name": str(f.get("name", "")), "desc": str(f.get("tagline", "")), "setup": str(f.get("setup", "")),
		"goal": str(f.get("goal", "")), "twist": str(f.get("twist", "")), "hint": str(f.get("hint", "")),
		"endings": ["nothing", "bronze", "silver", "gold"].map(func(k: String) -> String: return str(endings.get(k, ""))),
		"tally": str(contest.get("counts", "people")), "of": counted, "contest": "none" if contest.is_empty() else ("race" if race else "bell"),
		"amount": number.call(contest.get("goal")), "marks": marks,
		"minutes": marks[0] if race else number.call(contest.get("minutes")), "rivals": number.call(part.call("world").get("rivals")), "lesson": false}


## What a building is called in a scenario, also if one of its mods has added it. Once the world is open the catalogue knows it by the
## same name, so that the best result is found by it.
static func _building(id: String, f: Dictionary) -> String:
	var name := Db.label("buildings", id)
	var mods: Array = (f.get("mods") as Array).duplicate() if f.get("mods") is Array else []
	if f.has("home"):
		mods.append(str(f["home"]))
	for t: Dictionary in Workshop.things_of(mods):
		var own := str(t["id"]).get_slice(".", 1)
		# Within its own mod it goes without the name of that. One that a mod only changes has no name there if it keeps its old one.
		if str(t["sort"]) == "building" and (str(t["id"]) == id or own == id) and str(t["name"]) != own:
			name = str(t["name"])
	return name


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
	if pic.texture == null:
		pic.texture = Ui.icon("workshop/scenario")
		pic.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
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
		"stock":
			return "%s in store: %s" % [d["of"], Ui.num(value)]
		"buildings":
			return "%s: %d" % [d["of"], value]
		"techs":
			return "1 technology" if value == 1 else "%d technologies" % value
		"land":
			return "%s tiles of land" % Ui.num(value)
		"camps":
			return "1 camp cleared" if value == 1 else "%d camps cleared" % value
		"sites":
			return "1 site explored" if value == 1 else "%d sites explored" % value
		"score":
			return "Score %s" % Ui.num(value)
	return ""


## The same where there is little room.
static func short_tally(d: Dictionary, value: int) -> String:
	if str(d["contest"]) == "race":
		var goal := int(d["amount"])
		match str(d["tally"]):
			"trade_gold":
				return "%s of %s gold" % [Ui.num(value), Ui.num(goal)]
			"people":
				return "%s of %s people" % [Ui.num(value), Ui.num(goal)]
			"stock", "buildings":
				return "%s: %s of %s" % [d["of"], Ui.num(value), Ui.num(goal)]
			"techs":
				return "%d of %d technologies" % [value, goal]
			"land":
				return "%s of %s tiles" % [Ui.num(value), Ui.num(goal)]
			"camps":
				return "%d of %d camps" % [value, goal]
			"sites":
				return "%d of %d sites" % [value, goal]
			"score":
				return "Score: %s of %s" % [Ui.num(value), Ui.num(goal)]
	match str(d["tally"]):
		"least_people":
			return "%d people" % value
		"trade_gold":
			return "%s gold" % Ui.num(value)
	return tally(d, value)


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
			return "%s place" % PLACES[clampi(m - 1, 0, PLACES.size() - 1)] + (" or better" if m > 1 else "")
		"least_people":
			return "%d people in each" % m
		"people":
			return "%d people" % m
	return tally(d, m)


## How long a game takes at most.
static func length(d: Dictionary) -> String:
	if str(d["contest"]) == "none":
		return "as long as you like"
	return "%d minutes" % int(d["minutes"]) if int(d["minutes"]) > 0 else "about 30 minutes"


# --- Best results ---------------------------------------------------------------

## `{medal: 0..2 or -1, value, ticks, runs}`, or empty if this was never played to the end.
static func best(id: String) -> Dictionary:
	return best_of(def(id))


## Those of players share an id, so what counts is what they are called and what they ask for.
static func _slot(d: Dictionary) -> String:
	var id := str(d["id"])
	return id if id != ADDED else "made_" + str([d["name"], d["tally"], d["of"], d["contest"], d["amount"], d["marks"]]).md5_text()


static func best_of(d: Dictionary) -> Dictionary:
	if d.is_empty():
		return {}
	var id := _slot(d)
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
	var d := def(str(t["scenario"]))
	var id := _slot(d)
	var old := best_of(d)
	var file := ConfigFile.new()
	file.load(PATH)
	_note(file, "done", t)
	var new := {"medal": MEDALS.find(str(t["medal"])), "value": int(t["value"]), "ticks": int(t["elapsed"]), "runs": int(old.get("runs", 0)) + 1}
	if draft:
		# Not even that it was played, for its next trial is another world.
		return false
	var better := old.is_empty() or beats(d, new, old)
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
