class_name Trials
extends RefCounted
## Everything the screens about scenarios share: words for tallies and marks, and the best results so far, which are kept in
## user://records.cfg.

const PATH := "user://records.cfg"
const MEDALS: Array[String] = ["bronze", "silver", "gold"]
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
			out.append({"id": s["id"], "name": s["name"], "map": null, "sample": m["sample"]})
	return out


## Whether this one came with the game.
static func is_sample(id: String) -> bool:
	return made().any(func(e: Dictionary) -> bool: return str(e["id"]) == id and bool(e["sample"]))


## A scenario as it is written in its file, in the words of the catalogue, so that the same screens can show it. A `sample` that came
## with the game is translated like the rest of it. What players write stays as it is.
static func from_file(f: Dictionary, sample := false) -> Dictionary:
	# Somebody wrote it by hand, perhaps, so nothing is certain to be what it should be.
	var part := func(key: String) -> Dictionary:
		var v: Variant = f.get(key)
		return v if v is Dictionary else {}
	var number := func(v: Variant) -> int:
		return int(v) if v is int or v is float else 0
	var say := func(from: Dictionary, key: String) -> String: return Say.known(str(from.get(key, ""))) if sample else str(from.get(key, ""))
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
	var source := ""
	if not of.is_empty():
		var goods: bool = str(contest.get("counts")) == "stock"
		counted = Db.label("resources", of) if goods else _building(of, f)
		# In English, whatever is spoken: the best result is kept under it.
		source = str(Db.entry("resources", of).get("source", of)) if goods else _building(of, f, "source")
	return {"id": ADDED, "name": say.call(f, "name"), "desc": say.call(f, "tagline"), "setup": say.call(f, "setup"),
		"goal": say.call(f, "goal"), "twist": say.call(f, "twist"), "hint": say.call(f, "hint"),
		"endings": ["nothing", "bronze", "silver", "gold"].map(func(k: String) -> String: return say.call(endings, k)),
		"tally": str(contest.get("counts", "people")), "of": counted, "of_source": source, "contest": "none" if contest.is_empty() else ("race" if race else "bell"),
		"amount": number.call(contest.get("goal")), "marks": marks,
		"minutes": marks[0] if race else number.call(contest.get("minutes")), "rivals": number.call(part.call("world").get("rivals")), "lesson": false}


## What a building is called in a scenario, also if one of its mods has added it. Once the world is open the catalogue knows it by the
## same name, so that the best result is found by it.
static func _building(id: String, f: Dictionary, field := "name") -> String:
	var name := str(Db.entry("buildings", id).get(field, id))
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

## A tally in words, such as "43 citizens". `plain` leaves out what is clear from the place it stands in.
static func tally(d: Dictionary, value: int, plain := false) -> String:
	match str(d["tally"]):
		"people":
			return Say.n(value, "{n} citizen", "{n} citizens")
		"least_people":
			return Say.n(value, "{n} citizen", "{n} citizens") if plain else Say.n(value, "{n} citizen in the smaller town", "{n} citizens in the smaller town")
		"trade_gold":
			return Say.t("{n} gold from trade", {n = Ui.num(value)})
		"rank":
			return Say.t("Place {n}", {n = value}) if value > 0 else Say.t("No place yet")
		"waves":
			return Say.n(value, "{n} attack seen off", "{n} attacks seen off")
		"stock", "buildings":
			return Say.pair(d["of"], Ui.num(value))
		"techs":
			return Say.n(value, "{n} technology", "{n} technologies")
		"land":
			return Say.n(value, "{n} tile of land", "{n} tiles of land")
		"camps":
			return Say.n(value, "{n} camp cleared", "{n} camps cleared")
		"sites":
			return Say.n(value, "{n} site explored", "{n} sites explored")
		"score":
			return Say.t("Score {n}", {n = Ui.num(value)})
	return ""


## The same where there is little room.
static func short_tally(d: Dictionary, value: int) -> String:
	if str(d["contest"]) == "race":
		var of := {n = Ui.num(value), goal = Ui.num(int(d["amount"]))}
		match str(d["tally"]):
			"trade_gold":
				return Say.t("Gold: {n} of {goal}", of)
			"people":
				return Say.t("Citizens: {n} of {goal}", of)
			"stock", "buildings":
				return Say.pair(d["of"], Say.t("{n} of {goal}", of))
			"techs":
				return Say.t("Technologies: {n} of {goal}", of)
			"land":
				return Say.t("Tiles: {n} of {goal}", of)
			"camps":
				return Say.t("Camps: {n} of {goal}", of)
			"sites":
				return Say.t("Sites: {n} of {goal}", of)
			"score":
				return Say.t("Score: {n} of {goal}", of)
	match str(d["tally"]):
		"least_people":
			return tally(d, value, true)
		"trade_gold":
			return Say.t("{n} gold", {n = Ui.num(value)})
	return tally(d, value)


## What a medal takes, in words.
static func mark(d: Dictionary, medal: int) -> String:
	var m := int((d["marks"] as PackedInt32Array)[medal])
	match str(d["contest"]):
		"race":
			return Say.n(m, "Within {n} minute", "Within {n} minutes")
		"siege":
			return Say.n(m, "{n} attack", "{n} attacks")
	match str(d["tally"]):
		"rank":
			return Say.t("Place {n} or better", {n = m}) if m > 1 else Say.t("Place {n}", {n = m})
		"least_people":
			return Say.n(m, "{n} citizen in each", "{n} citizens in each")
	return tally(d, m)


## How long a game takes at most.
static func length(d: Dictionary) -> String:
	if str(d["contest"]) == "none":
		return Say.t("as long as you like")
	if int(d["minutes"]) > 0:
		return Say.n(int(d["minutes"]), "{n} minute", "{n} minutes")
	return Say.n(30, "about {n} minute", "about {n} minutes")


## The same where there is little room: "30 min".
static func short_length(d: Dictionary) -> String:
	if str(d["contest"]) == "none":
		return length(d)
	return Say.t("{n} min", {n = int(d["minutes"]) if int(d["minutes"]) > 0 else 30})


# --- Best results ---------------------------------------------------------------

## `{medal: 0..2 or -1, value, ticks, runs}`, or empty if this was never played to the end.
static func best(id: String) -> Dictionary:
	return best_of(def(id))


## Those of players share an id, so what counts is what they are called and what they ask for.
static func _slot(d: Dictionary) -> String:
	var id := str(d["id"])
	return id if id != ADDED else "made_" + str([d["name"], d["tally"], d["of_source"], d["contest"], d["amount"], d["marks"]]).md5_text()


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
		# translators: a danger is near, such as "in 3 min"
		return Say.t("in {time}", {time = Ui.ticks(float(b["ticks"]))})
	return tally(d, int(b["value"]))
