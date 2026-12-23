class_name Vocab
extends RefCounted
## The words in which a scenario says when something happens and what it does, with a field for each of them. They are the same
## words as in the file, which docs/MODDING.md explains.

## `[key, name, kind, ...]`. For "num": low, high and what it starts with. For "pick", "picks", "goods" and "counts": what to choose
## from, and for amounts the highest.
# translate "in the scenario editor"
const TRIGGERS: Array[Array] = [
	["after_minutes", "Minutes since the start", "num", 0, 600, 5],
	["people_at_least", "At least this many people", "num", 0, 5000, 40],
	["people_at_most", "At most this many people", "num", 0, 5000, 20],
	["has", "At least this much in store", "goods", "resource", 100000, 50],
	["lacks", "Less than this in store", "goods", "resource", 100000, 20],
	["owns", "These buildings stand", "counts", "building", 200, 1],
	["troops_at_least", "At least this many squads", "num", 1, 200, 5],
	["age", "This age has been reached", "pick", "age"],
	["knows", "These technologies are known", "picks", "tech", 8],
	["season", "It is this season", "pick", "season"],
	["happiness_at_least", "Happiness of at least", "num", 0, 100, 60],
	["happiness_at_most", "Happiness of at most", "num", 0, 100, 40],
	["at_war", "The realm is at war", "flag"],
	["has_met_others", "The realm has met another", "flag"],
	["camps_cleared", "Camps cleared, at least", "num", 1, 100, 1],
	["sites_explored", "Sites explored, at least", "num", 1, 100, 1],
	["tally_at_least", "What is counted has come to this number or place", "num", 1, 1000000, 20],
]
# translate "in the scenario editor"
const OUTCOMES: Array[Array] = [
	["gives", "Goods arrive", "goods", "resource", 5000, 50],
	["takes", "Goods are lost", "goods", "resource", 5000, 50],
	["people_come", "People come", "num", 1, 50, 3],
	["people_leave", "People leave", "num", 1, 50, 2],
	["mood", "The mood changes", "mood"],
	["knowledge", "Knowledge is gained", "num", 1, 2000, 30],
	["culture", "Culture is gained", "num", 1, 2000, 30],
	["teaches", "Technologies are learnt", "picks", "tech", 4],
	["reveals", "Land comes into view, tiles around the capital", "num", 5, 120, 30],
	["raiders", "Bands of raiders come", "num", 1, 30, 2],
	["danger", "Nature strikes, where it is wild", "pick", "hazard"],
	["troops", "Squads join", "counts", "soldier", 10, 1],
	["opinion", "What other realms think changes by", "num", -50, 50, 10],
	["later", "A story follows", "later"],
	["chance", "It is left to chance", "chance"],
	["ends", "The scenario ends", "pick", "medal"],
]


## Everything there is of a sort: `[id, name, icon]`. The mods of the scenario may add to it.
static func choices(sort: String) -> Array[Array]:
	var out: Array[Array] = []
	match sort:
		"resource":
			for d: Dictionary in Db.list("resources"):
				out.append([str(d["id"]), str(d["name"]), "resource/" + str(d["id"])])
		"building", "works":
			for d: Dictionary in Db.list("buildings"):
				if sort == "building" or not str(d["category"]) in ["wonder"] and not str(d["id"]) in ["wall", "gate", "town_center"]:
					out.append([str(d["id"]), str(d["name"]), "building/" + str(d["id"])])
			out.append_array(_added("building"))
		"soldier":
			for d: Dictionary in Db.list("units"):
				if not str(d["class"]) in ["civilian", "ship"] and not str(d["id"]) in ["raider", "raider_archer", "warlord"]:
					out.append([str(d["id"]), str(d["name"]), "unit/" + str(d["id"])])
			out.append_array(_added("unit"))
		"medal":
			out.append(["nothing", Say.t("Without a medal"), "close"])
			for d: Dictionary in Db.list("medals"):
				out.append([str(d["id"]), str(d["name"]), "medal/" + str(d["id"])])
		"mood":
			var own: Dictionary = ScenarioEditor.form.get("mood", {})
			for id: String in own:
				out.append([id, str((own[id] as Dictionary).get("name", id)), "happy"])
			out.append_array(_added("mood"))
		"story":
			out.append_array(_added("story"))
		"tech", "age", "season", "hazard", "culture":
			for d: Dictionary in Db.list({"tech": "techs", "age": "ages", "season": "seasons", "hazard": "hazards", "culture": "cultures"}[sort] as String):
				out.append([str(d["id"]), str(d["name"]), "%s/%s" % [sort, d["id"]]])
	return out


## What a word is called in the editor.
static func title(spec: Array) -> String:
	return Say.known(str(spec[1]), {}, "in the scenario editor")


static func _added(sort: String) -> Array[Array]:
	var out: Array[Array] = []
	for t: Dictionary in Workshop.things_of(ScenarioEditor.form.get("mods", []) as Array):
		if str(t["sort"]) == sort:
			out.append([str(t["id"]), str(t["name"]), "workshop/mod"])
	return out


static func name_of(sort: String, id: String) -> String:
	for c in choices(sort):
		if c[0] == id:
			return str(c[1])
	return id


## What a newly added word says at first, or null if there is nothing to choose from.
static func fresh(spec: Array) -> Variant:
	match str(spec[2]):
		"num":
			return spec[5]
		"flag":
			return true
		"goods", "counts":
			return {str(choices(str(spec[3]))[0][0]): spec[5]}
		"picks":
			return [str(choices(str(spec[3]))[0][0])]
		"pick":
			var all := choices(str(spec[3]))
			return str(all[0][0]) if not all.is_empty() else null
		"mood":
			var all := choices("mood")
			return {"id": str(all[0][0]), "minutes": 5} if not all.is_empty() else null
		"later":
			var all := choices("story")
			return {"story": str(all[0][0]), "minutes": 5} if not all.is_empty() else null
		"chance":
			return {"percent": 50, "then": {"gives": {"gold": 50}}, "otherwise": {}}
	return null


## The field for `box[key]`. It writes to `box` by itself and calls `change` afterwards.
static func field(spec: Array, box: Dictionary, change: Callable) -> Control:
	var key := str(spec[0])
	match str(spec[2]):
		"num":
			return NumberField.new(float(box[key]), float(spec[3]), float(spec[4]), func(n: float) -> void:
				box[key] = n
				change.call())
		"flag":
			var c := Form.check(Say.t("Yes"), bool(box[key]))
			c.accessibility_name = title(spec)
			c.toggled.connect(func(on: bool) -> void:
				box[key] = on
				change.call())
			return c
		"goods", "counts", "picks":
			return ThingList.new(title(spec), str(spec[3]), box, key, int(spec[4]), change)
		"pick":
			return option(choices(str(spec[3])), str(box[key]), func(id: String) -> void:
				box[key] = id
				change.call())
		"mood", "later":
			var inner: Dictionary = box[key]
			var id := "id" if key == "mood" else "story"
			var what := option(choices("mood" if key == "mood" else "story"), str(inner.get(id, "")), func(now: String) -> void:
				inner[id] = now
				change.call())
			var minutes := NumberField.new(float(inner.get("minutes", 5)), 1.0, 240.0, func(n: float) -> void:
				inner["minutes"] = n
				change.call())
			return Ui.vbox(4, [what, Form.row(Say.t("For this many minutes") if key == "mood" else Say.t("After this many minutes"), minutes, Ui.em(170.0))])
		"chance":
			var inner: Dictionary = box[key]
			for k: String in ["then", "otherwise"]:
				if not inner.has(k):
					inner[k] = {}
			var percent := NumberField.new(float(inner.get("percent", 50)), 1.0, 99.0, func(n: float) -> void:
				inner["percent"] = n
				change.call())
			var v := Ui.vbox(5, [Form.row(Say.t("Chance in percent"), percent, Ui.em(130.0)), Ui.label(Say.t("If it comes to pass"), "Gold"),
				VocabList.new(OUTCOMES, inner["then"] as Dictionary, change, true), Ui.label(Say.t("If not"), "Gold"),
				VocabList.new(OUTCOMES, inner["otherwise"] as Dictionary, change, true)])
			return Ui.box("PageInsetPanel", v)
	return Ui.para("")


## A drop-down list. `done` gets the id.
static func option(all: Array[Array], now: String, done: Callable) -> OptionButton:
	var o := OptionButton.new()
	o.focus_mode = Control.FOCUS_ACCESSIBILITY
	o.clip_text = true
	o.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	o.add_theme_constant_override("icon_max_width", 16)
	Ui.sounds(o)
	for c in all:
		if str(c[2]).is_empty():
			o.add_item(str(c[1]))
		else:
			o.add_icon_item(Ui.icon(str(c[2])), str(c[1]))
			o.get_popup().set_item_icon_max_width(o.item_count - 1, 16)
		if c[0] == now:
			o.select(o.item_count - 1)
	if not all.any(func(c: Array) -> bool: return c[0] == now) and not now.is_empty():
		# Something that is not there any more, like a building of a mod that was taken off.
		o.add_item(now)
		o.select(o.item_count - 1)
	o.item_selected.connect(func(i: int) -> void:
		if i < all.size():
			done.call(str(all[i][0])))
	return o


## One line for each word that is used, for a card.
static func lines(words: Array[Array], box: Dictionary) -> Array[String]:
	var out: Array[String] = []
	for spec in words:
		if not box.has(spec[0]):
			continue
		var v: Variant = box[spec[0]]
		match str(spec[2]):
			"num":
				out.append(Say.pair(title(spec), Ui.trim(float(v))))
			"flag":
				out.append(Say.pair(title(spec), Say.t("yes") if v else Say.t("no")))
			"goods", "counts":
				var parts: Array[String] = []
				for id: String in v:
					parts.append("%s %s" % [Ui.trim(float((v as Dictionary)[id])), name_of(str(spec[3]), id)])
				out.append(Say.pair(title(spec), Say.many(parts)))
			"picks":
				out.append(Say.pair(title(spec), Say.many((v as Array).map(func(id: Variant) -> String: return name_of(str(spec[3]), str(id))))))
			"pick":
				out.append(Say.pair(title(spec), name_of(str(spec[3]), str(v))))
			"mood":
				out.append(Say.pair(title(spec), name_of("mood", str((v as Dictionary).get("id", "")))))
			"later":
				out.append(Say.pair(title(spec), name_of("story", str((v as Dictionary).get("story", "")))))
			"chance":
				out.append(Say.pair(title(spec), "%d%%" % int((v as Dictionary).get("percent", 0))))
	return out
