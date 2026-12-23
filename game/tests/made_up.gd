extends RefCounted
## Made-up heroes for the tests of the interface: something of everything that `Game.heroes()` can say, with the longest names.
## `hold` is for everything that is made up.

const TIMEOUT_MS := 60_000


## While this is on, the world stands still and nothing the server says is heard, so that no answer to an earlier question takes the
## place of what a test has made up. Orders are kept and go out afterwards: nothing in between may wait for the server.
static func hold(game: Node, on: bool) -> bool:
	game.set_process(true)
	game.set_speed(0 if on else 1)
	var deadline := Time.get_ticks_msec() + TIMEOUT_MS
	while (int(game.world().speed) == 0) != on:
		if Time.get_ticks_msec() > deadline:
			return false
		await game.get_tree().process_frame
	game.set_process(not on)
	return true


## Windows glide into their place. This puts one there at once, so that it does not matter how long the frames are.
static func arrive(win: Control) -> void:
	var glide: Tween = win.get("_glide")
	if glide != null and glide.is_running():
		glide.custom_step(1.0)


static func hero(id: int, name: String, calling: String, level: int, more := {}) -> Dictionary:
	var h := {"id": id, "name": name, "face": id % 40, "age": 40 + id, "calling": calling, "level": level, "xp": 300, "next": 430 if level < 5 else 0, "before": 230,
		"crafts": {"might": 4, "lore": 10, "wilds": 2, "guile": 11, "heart": 3}, "knacks": ["old_alphabets", "quick_study"], "offer": [],
		"gear": {"hand": null, "worn": null, "charm": null}, "post": "home", "with": null, "hurt_until": 0,
		"story": "%s says that the old stones by Little Bramblethorpe are not a wall but a sentence, and wants to see the rest of it." % name, "trips": 7, "since": 100}
	return h.merged(more, true)


static func world(game: Node, other: int) -> Dictionary:
	var now := int(game.world()["tick"])
	var me: int = game.my_civ()
	var hall: int = game.my_buildings("town_center")[0]
	var unit: int = game.my_units("")[0]
	var catalog: Dictionary = game.catalog()
	var went := [{"civ": me, "id": 3, "name": "Bartholomew Featherstonehaugh", "face": 3, "age": 43, "calling": "scholar", "level": 5, "hurt": true},
		{"civ": other, "id": 9, "name": "Wilhelmina Oberstaller", "face": 9, "age": 31, "calling": "healer", "level": 2, "hurt": false}]
	var scene: Dictionary = catalog["scenes"][0]
	for s: Dictionary in catalog["scenes"]:
		if str(s["desc"]).length() > str(scene["desc"]).length():
			scene = s
	var why := ["Wilhelmina Oberstaller has 11 of the guile it takes.", "The others add 3.", "This asks for 7.", "It would help to have: Things to Trade.",
		"Bartholomew Featherstonehaugh is hurt, which costs 2.", "Bartholomew Featherstonehaugh is hurt already, and might not survive another wound."]
	var odds := [{"chance": 35, "who": "Wilhelmina Oberstaller", "why": why}, {"chance": 82, "who": "Bartholomew Featherstonehaugh", "why": why.slice(0, 3)},
		{"chance": 100, "who": "", "why": ["This needs no luck."]}]
	var page := {"scene": scene["id"], "choice": 0, "won": true, "text": "It was a name, and Bartholomew Featherstonehaugh said it out loud. The door had only wanted to be spoken to.",
		"finds": "+34 knowledge, +22 gold. Found: The Smith's Left Glove."}
	var trip := {"id": 70, "civ": me, "ally": other, "quest": "long_road", "depth": 3, "party": went, "kit": ["ropes", "lamps", "remedies"], "stage": "deciding",
		"since": now - 200, "until": now + 1300, "step": 1, "steps": 3, "scene": scene["id"], "other": "The Free Cities of Somewhere", "odds": odds, "advice": 1, "pages": [page],
		"haul": "134 gold, 60 planks, 45 knowledge, 26 culture, The Smith's Left Glove"}
	var walking := trip.merged({"id": 71, "quest": "deep_cave", "stage": "walking", "scene": null, "odds": [], "advice": null}, true)
	var relics: Array = []
	for r: Dictionary in catalog["relics"]:
		var i := relics.size()
		relics.append({"relic": r["id"], "place": "shown" if i < 5 else ("carried" if i == 5 else "stored"), "with": hall if i < 5 else (1 if i == 5 else null), "works": i < 4})
	var gear := {"hand": null, "worn": null, "charm": null}
	gear[catalog["relics"][5]["slot"]] = catalog["relics"][5]["id"]
	var sites: Array = []
	for q: Dictionary in catalog["quests"]:
		if q["on_map"]:
			var i := sites.size()
			sites.append({"id": i, "quest": q["id"], "at": Vector2i(20 + i * 3, 20), "depth": 1 + i % 3, "spent": i == 5, "way": 900 + 100 * i,
				"needs": "You need a working Fishing Dock first." if i == 2 else ""})
	return {"on": true, "most": 4,
		"heroes": [hero(1, "Alexandrina Winterbottom", "scholar", 3, {"offer": ["knows_the_worth", "thinks_aloud"], "gear": gear}),
			hero(2, "Maximilian Drosselmeyer", "captain", 5, {"post": "leading", "with": unit}),
			hero(3, "Bartholomew Featherstonehaugh", "rogue", 1, {"post": "away", "with": 70}), hero(4, "Ottilie Zuckerkandl", "ranger", 2, {"hurt_until": now + 900})],
		"asking": {"person": 5, "name": "Hieronymus Katzenellenbogen", "face": 12, "age": 23, "calling": "envoy", "fee": 155, "until": now + 2000,
			"story": "Hieronymus Katzenellenbogen went to complain about the noise in Little Bramblethorpe, and was at the wedding by nine."},
		"relics": relics, "shelves": [hall], "sites": sites,
		"ways": [{"quest": "far_isles", "depth": 2, "way": 700, "needs": "", "rests_until": now + 3000}, {"quest": "long_road", "depth": 2, "way": 700, "needs": "", "rests_until": 0},
			{"quest": "first_fire", "depth": 3, "way": 1000, "needs": "The way is on an old map that was torn up. You have 3 of its 5 pieces.", "rests_until": 0}],
		"trips": [trip, walking], "invites": [{"id": 80, "civ": other, "quest": "far_isles", "depth": 2, "party": [went[1]], "until": now + 500},
			{"id": 81, "civ": other, "quest": "first_fire", "depth": 3, "party": [went[1], went[1], went[1]], "until": now + 700}], "pieces": 3,
		"past": [{"id": 40, "lost": false, "quest": "barrow", "tick": 9000, "names": "Bartholomew Featherstonehaugh, Alexandrina Winterbottom", "haul": trip["haul"], "pages": [page, page, page]},
			{"id": 30, "lost": true, "quest": "wreck", "tick": 4000, "names": "Ottilie Zuckerkandl", "haul": "", "pages": [page]}],
		"fire": "", "done": 6}


## Every window about heroes, as `[name, window]`.
static func windows(hud: Node, state: Dictionary) -> Array[Array]:
	var out: Array[Array] = []
	out.append(["plan", load("res://ui/heroes/plan_win.gd").new(state["sites"][0])])
	for join: Dictionary in state["invites"]:
		out.append(["join, " + str(join["quest"]), load("res://ui/heroes/plan_win.gd").new({"quest": join["quest"], "depth": join["depth"], "join": join["id"], "party": join["party"]})])
	out.append(["scene", load("res://ui/heroes/scene_win.gd").new(70)])
	var tale: Dictionary = state["past"][0]
	out.append(["tale", load("res://ui/heroes/tale_win.gd").new(tale["quest"], tale["pages"], tale["haul"])])
	var lost: Dictionary = state["past"][1]
	out.append(["tale of the lost", load("res://ui/heroes/tale_win.gd").new(lost["quest"], lost["pages"], lost["haul"], lost["lost"])])
	for slot: String in ["hand", "worn", "charm"]:
		out.append(["gear " + slot, load("res://ui/heroes/gear_win.gd").new(1, slot)])
	return out
