class_name ScenarioEditor
extends Win
## Writes a scenario: its story, its world, who lives there, what is counted and what happens on the way. It works on the table of
## the file itself, so nothing gets lost that this window has no field for.

const PAGES: Array[Array] = [["story", "Story"], ["world", "World"], ["realms", "Realms"], ["goal", "Goal"], ["events", "Events"], ["check", "Check"]]
const STORY: Array[Array] = [
	["tagline", "In one line", 160, "What the card says."],
	["setup", "How it begins", 700, "Read before the first day."],
	["goal", "What to do", 700, "What is counted, in your own words."],
	["twist", "What is different", 700, "The one thing to look out for."],
	["hint", "A word of advice", 700, "For those who like some."],
]
const ENDINGS: Array[Array] = [["nothing", "No medal"], ["bronze", "Bronze"], ["silver", "Silver"], ["gold", "Gold"]]
const COUNTS: Array[Array] = [
	["people", "People", "population"], ["trade_gold", "Gold from trade", "trade"], ["rank", "Place among the realms", "score"],
	["stock", "Goods in store", "storage"], ["buildings", "Buildings of one kind", "build"], ["techs", "Technologies", "research"],
	["land", "Tiles of land", "land"], ["camps", "Camps cleared", "danger"], ["sites", "Sites explored", "explore"], ["score", "Score", "laurel"],
]
## Numbers to begin with for each of them: the goal of a race, and what the medals take at the bell. More than a realm starts with, and
## within reach in half an hour or an hour.
const FITTING := {
	"people": [60, [30, 50, 80]], "trade_gold": [600, [200, 400, 700]], "rank": [1, [4, 2, 1]], "stock": [800, [400, 600, 800]],
	"buildings": [10, [4, 7, 10]], "techs": [10, [4, 7, 10]], "land": [1000, [600, 800, 1100]], "camps": [3, [1, 2, 3]],
	"sites": [6, [2, 4, 7]], "score": [300, [150, 220, 320]],
}
## Roughly what a realm has of it on its first day, for advice. Goods are by name.
const FIRST_DAY := {"people": 10, "land": 370, "score": 75, "gold": 80, "food": 200, "wood": 190, "stone": 75}
const PLACES := 16
const SIZES: Array[int] = [128, 160, 192, 224, 256, 288, 320, 352, 384]
## The page a field of the file is on, by how its name begins.
const WHERE := {"world": "world", "map": "world", "mods": "world", "founder": "realms", "realm": "realms", "contest": "goal", "happening": "events", "mood": "events"}
const REALMS := 15
const HAPPENINGS := 64

## What is being written. It stays here while it is tried out.
static var id := ""
static var form: Dictionary = {}
static var saved := true
static var _page := "story"

var _menu: MainMenu
var _tabs := Segments.new(3)
var _sheet: VBoxContainer
var _scroll: ScrollContainer
var _state: Label
var _problems: Array[Dictionary] = []
var _calm := 0.0
var _dirty := false


## Puts a scenario on the table. Without an id it has not been saved yet.
static func lay_out(own_id: String, table: Dictionary) -> void:
	id = own_id
	form = table
	saved = true
	_page = "story"


func _init(menu: MainMenu) -> void:
	super("Scenario editor", Vector2(1000, 620))
	_menu = menu


func build() -> void:
	for p in PAGES:
		_tabs.add(str(p[0]), str(p[1]), "", "", "TabButton")
	_tabs.picked.connect(_turn)
	body.add_child(_tabs)
	_sheet = Ui.vbox(8)
	_scroll = Ui.scroll(_sheet)
	body.add_child(_scroll)
	_state = Ui.para("")
	_state.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var save_it := Ui.button("Save", "save", _save)
	var try_it := Ui.button("Try it out", "play", _try_out, "PrimaryButton")
	Ui.tip(try_it, "Try it out\nStarts the scenario at once. When you leave it you are back here, and nothing that happened is kept.")
	for b: Button in [save_it, try_it]:
		b.set_meta("nav_after", true)
	body.add_child(Ui.hbox(8, [_state, save_it, try_it]))
	_check()
	_tabs.select(_page)
	_turn(_page)


func _process(delta: float) -> void:
	if _dirty:
		_calm -= delta
		if _calm <= 0.0:
			_check()


func _changed() -> void:
	saved = false
	_dirty = true
	_calm = 0.5
	_say()


func _check() -> void:
	_dirty = false
	_problems = Workshop.check_scenario(form)
	var b := _tabs.button("check")
	b.text = "Check" if _problems.is_empty() else "Check (%d)" % _problems.size()
	b.icon = Ui.icon("check" if _problems.is_empty() else "warning")
	b.add_theme_constant_override("icon_max_width", 16)
	_say()
	if _page == "check":
		_rebuild()


func _say() -> void:
	var text := "Not saved yet." if not saved else ("Saved." if not id.is_empty() else "Nothing has been changed yet.")
	if _problems.size() == 1:
		text += " One thing has to be put right before it can be played."
	elif _problems.size() > 1:
		text += " %d things have to be put right before it can be played." % _problems.size()
	_state.text = text


func _turn(page: String) -> void:
	_page = page
	_rebuild()
	_scroll.scroll_vertical = 0


## Shows the page anew, for instance with other fields.
func _rebuild() -> void:
	HudWin.clear(_sheet)
	match _page:
		"story":
			_story()
		"world":
			_world()
		"realms":
			_realms()
		"goal":
			_goal()
		"events":
			_events()
		"check":
			_show_problems()


# --- Small helpers -----------------------------------------------------------------

## A table within the table, made if need be.
static func _sub(box: Dictionary, key: String) -> Dictionary:
	if not box.get(key) is Dictionary:
		box[key] = {}
	return box[key]


## Empty texts are left out of the file.
func _put(box: Dictionary, key: String, text: String) -> void:
	if text.is_empty():
		box.erase(key)
	else:
		box[key] = text
	_changed()


func _head(text: String, about := "") -> void:
	var v := Ui.vbox(-2, [Ui.label(text, "Head")])
	if not about.is_empty():
		v.add_child(Ui.para(about))
	_sheet.add_child(v)


func _line(box: Dictionary, key: String, name: String, limit: int) -> void:
	var l := Form.line(str(box.get(key, "")), name, limit)
	l.text_changed.connect(func(t: String) -> void: _put(box, key, t.strip_edges()))
	_sheet.add_child(Form.row(name, l, Ui.em(130.0)))


func _long(box: Dictionary, key: String, name: String, limit: int, about := "") -> void:
	var t := LongText.new(name, str(box.get(key, "")), limit)
	t.edited.connect(func(text: String) -> void: _put(box, key, text))
	if not about.is_empty():
		t.accessibility_description = about
	_sheet.add_child(Form.row(name, t, Ui.em(130.0)))


func _number(box: Dictionary, key: String, name: String, low: int, high: int, usual: int) -> void:
	_sheet.add_child(Form.row(name, NumberField.new(float(box.get(key, usual)), low, high, func(n: float) -> void:
		box[key] = n
		_changed()), Ui.em(170.0)))


## A choice from a list of the catalogue. `none` is what "none" is called, if that is a choice too.
func _choice(box: Dictionary, key: String, name: String, list: String, usual: String, none := "") -> void:
	var all: Array[Array] = []
	if not none.is_empty():
		all.append(["none", none, ""])
	for d: Dictionary in Db.list(list):
		all.append([str(d["id"]), str(d["name"]), ""])
	_sheet.add_child(Form.row(name, Vocab.option(all, str(box.get(key, usual)), func(now: String) -> void:
		box[key] = now
		_changed()), Ui.em(170.0)))


# --- Story ----------------------------------------------------------------------------

func _story() -> void:
	_line(form, "name", "Name", 40)
	_line(form, "author", "Written by", 40)
	for s in STORY:
		_long(form, str(s[0]), str(s[1]), int(s[2]), str(s[3]))
	_head("How it ends", "What is read out at the end, by medal.")
	var endings := _sub(form, "endings")
	for e in ENDINGS:
		_long(endings, str(e[0]), str(e[1]), 700)


# --- World ------------------------------------------------------------------------------

func _world() -> void:
	var w := _sub(form, "world")
	var maps: Array[Array] = [["", "Made by chance", "map/continent"]]
	for e: Dictionary in Workshop.list("map"):
		if (e["problems"] as Array).is_empty():
			maps.append([str(e["id"]), str(e["name"]), "workshop/map"])
	var map := str(form.get("map", ""))
	_sheet.add_child(Form.row("Map", Vocab.option(maps, map, func(now: String) -> void:
		if now.is_empty():
			form.erase("map")
		else:
			form["map"] = now
		_changed()
		_rebuild.call_deferred()), Ui.em(170.0)))
	if map.is_empty():
		_choice(w, "lie", "Land", "maps", "continent")
		var sizes: Array[Array] = []
		for n in SIZES:
			sizes.append([str(n), "%d by %d tiles" % [n, n], ""])
		_sheet.add_child(Form.row("Size", Vocab.option(sizes, str(int(w.get("size", 192))), func(now: String) -> void:
			w["size"] = now.to_int()
			_changed()), Ui.em(170.0)))
		_number(w, "seed", "Seed", 0, 10000000, 1)
	else:
		var pic: Texture2D = Workshop.picture(map)
		if pic != null:
			var frame := Ui.box("PageInsetPanel", Ui.img(pic, 150))
			frame.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
			_sheet.add_child(frame)
	_head("Rules")
	_number(w, "rivals", "Other realms", 0, REALMS, 0)
	_choice(w, "temperament", "They are", "temperaments", "mixed")
	_choice(w, "raiders", "Raiders", "raider_mights", "usual", "None")
	_choice(w, "age", "Everybody starts in", "ages", "hearth")
	_choice(w, "pace", "Pace", "paces", "normal")
	_choice(w, "wildness", "Nature", "wildnesses", "normal", "Tame")
	_number(w, "truce_minutes", "Truce in minutes", 0, 240, 10)
	var cold := Form.check("It is winter all year long", bool(w.get("endless_winter", false)))
	cold.toggled.connect(func(on: bool) -> void:
		w["endless_winter"] = on
		_changed())
	_sheet.add_child(cold)
	_head("Mods", "Whoever plays this scenario needs them too. What they add can be used in it.")
	var used: Array = form.get("mods", [])
	var any := false
	for e: Dictionary in Workshop.list("mod"):
		if not (e["problems"] as Array).is_empty():
			continue
		any = true
		var mod := str(e["id"])
		var c := Form.check(str(e["name"]), used.has(mod))
		c.toggled.connect(func(on: bool) -> void:
			var now: Array = form.get("mods", [])
			if on:
				now.append(mod)
			else:
				now.erase(mod)
			if now.is_empty():
				form.erase("mods")
			else:
				form["mods"] = now
			_changed())
		_sheet.add_child(c)
	if not any:
		_sheet.add_child(Ui.para("There are no mods here yet."))


# --- Realms --------------------------------------------------------------------------------

## `[["", "Wherever there is room"], ["1", "Starting place 1"], ...]`
static func places() -> Array[Array]:
	var out: Array[Array] = [["", "Wherever there is room", ""]]
	if form.has("map"):
		for i in Workshop.starts_of(str(form["map"])):
			out.append([str(i + 1), "Starting place %d" % (i + 1), "workshop/start"])
	return out


## The fields that the player's realm and all others have in common.
static func beginnings(box: Dictionary, change: Callable) -> Array[Control]:
	var out: Array[Control] = []
	if form.has("map"):
		out.append(Form.row("Begins at", Vocab.option(places(), str(int(box["start"])) if box.has("start") else "", func(now: String) -> void:
			if now.is_empty():
				box.erase("start")
			else:
				box["start"] = now.to_int()
			change.call()), Ui.em(170.0)))
	out.append(Form.row("Extra supplies", ThingList.new("Extra supplies", "resource", box, "gifts", 5000, change), Ui.em(170.0)))
	out.append(Form.row("Knows already", ThingList.new("Knows already", "tech", box, "knows", 42, change), Ui.em(170.0)))
	return out


func _realms() -> void:
	_head("Whoever plays", "Friends who join in begin with the same.")
	var you := _sub(form, "founder")
	for c in beginnings(you, _changed):
		_sheet.add_child(c)
	_sheet.add_child(Form.row("Has built already", ThingList.new("Has built already", "works", you, "works", 6, _changed), Ui.em(170.0)))
	_sheet.add_child(Form.row("May never build", ThingList.new("May never build", "building", you, "sworn_off", 60, _changed, false), Ui.em(170.0)))
	var all: Array = form.get("realm", [])
	_head("The others", "Realms that you name here come first. The rest of the other realms are made up by the game.")
	for i in all.size():
		var r: Dictionary = all[i]
		var culture := str(r.get("culture", "aldermoor"))
		var name := Ui.label(str(r.get("name", "")))
		name.clip_text = true
		name.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		var edit := Ui.button("Change", "", _open_realm.bind(i), "SmallButton")
		edit.set_meta("nav_id", "realm %d" % i)
		var off := Ui.button("", "trash", func() -> void:
			all.remove_at(i)
			if all.is_empty():
				form.erase("realm")
			_changed()
			_rebuild.call_deferred(), "SmallButton")
		off.accessibility_name = "Take away %s" % r.get("name", "")
		_sheet.add_child(Ui.box("CardPanel", Ui.hbox(8, [Ui.img(Ui.icon("culture/" + culture)), name, Ui.label(Db.label("cultures", culture), "Muted"), edit, off])))
	if all.size() < REALMS:
		_sheet.add_child(_adder("Add a realm", func() -> void:
			var made: Array = form.get("realm", [])
			made.append({"name": "New realm", "culture": "aldermoor"})
			form["realm"] = made
			_changed()
			_open_realm(made.size() - 1)))


func _adder(text: String, action: Callable) -> Button:
	var b := Ui.button(text, "plus", action)
	b.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	return b


func _open_realm(i: int) -> void:
	_over(RealmWin.new((form["realm"] as Array)[i] as Dictionary, _changed))


func _over(w: Win) -> void:
	w.closed.connect(func() -> void: _rebuild.call_deferred())
	SubWin.put_over(self, w)


# --- Goal ------------------------------------------------------------------------------------

func _goal() -> void:
	var kinds := Segments.new()
	kinds.add("none", "Just a story", "", "Just a story\nNothing is counted. Something under Events can end it.", "SmallButton")
	kinds.add("at_the_bell", "At the bell", "", "At the bell\nWhen the time is up, medals are given for how much there is.", "SmallButton")
	kinds.add("race", "A race", "", "A race\nThe sooner the goal is reached, the better the medal.", "SmallButton")
	var c: Dictionary = form.get("contest", {})
	var kind := str(c.get("kind", "at_the_bell")) if not c.is_empty() else "none"
	kinds.select(kind)
	kinds.picked.connect(func(now: String) -> void:
		var counts := str(c.get("counts", "people"))
		match now:
			"none":
				form.erase("contest")
			"at_the_bell":
				form["contest"] = {"counts": counts, "kind": now, "minutes": 30, "marks": _fitting(counts, "marks")}
			"race":
				counts = "people" if counts == "rank" else counts
				form["contest"] = {"counts": counts, "kind": now, "goal": _fitting(counts, "goal"), "minutes": [60, 45, 30]}
		if c.has("of") and form.has("contest") and str((form["contest"] as Dictionary)["counts"]) == counts:
			(form["contest"] as Dictionary)["of"] = c["of"]
		_changed()
		_rebuild.call_deferred())
	_sheet.add_child(Form.row("How it is won", kinds, Ui.em(170.0)))
	if kind == "none":
		_sheet.add_child(Ui.para("Nothing is counted. The world goes on for as long as you like, unless something under Events ends it."))
		return
	var counts := str(c.get("counts", "people"))
	var all := COUNTS.filter(func(x: Array) -> bool: return x[0] != "rank" or kind != "race")
	var typed: Array[Array] = []
	typed.assign(all)
	_sheet.add_child(Form.row("What is counted", Vocab.option(typed, counts, func(now: String) -> void:
		# Sixty people are a goal, sixty gold are there on the first day.
		var key := "goal" if kind == "race" else "marks"
		c[key] = _fitting(now, key)
		c["counts"] = now
		c.erase("of")
		if now in ["stock", "buildings"]:
			c["of"] = "gold" if now == "stock" else "house"
		_changed()
		_rebuild.call_deferred()), Ui.em(170.0)))
	if counts in ["stock", "buildings"]:
		_sheet.add_child(Form.row("Of what", Vocab.option(Vocab.choices("resource" if counts == "stock" else "building"), str(c.get("of", "")), func(now: String) -> void:
			c["of"] = now
			_goal_changed()), Ui.em(170.0)))
	if kind == "race":
		_number_goal(c, "goal", "The goal", 1, 1000000)
		_three(c, "minutes", "Minutes for %s", 240)
		var one := Form.check("Only one realm can be first", bool(c.get("contested", false)))
		Ui.tip(one, "Only one realm can be first\nWhen another realm gets there before you, your medal is one lower.")
		one.toggled.connect(func(on: bool) -> void:
			c["contested"] = on
			_changed())
		_sheet.add_child(one)
	else:
		_number_goal(c, "minutes", "Minutes until the bell", 1, 240)
		_three(c, "marks", "It takes, for %s", PLACES if counts == "rank" else 1000000)
	_head("What the card will say")
	_preview = Ui.vbox(0)
	_sheet.add_child(_preview)
	_show_medals()


var _preview: VBoxContainer


func _show_medals() -> void:
	HudWin.clear(_preview)
	_preview.add_child(ScenarioWin.medals(Trials.from_file(form), -1))
	var there := _too_easy()
	if there > 0:
		_preview.add_child(ScenarioWin._point("warning", "A realm has about %s of this on its first day, so a medal would be won at once." % Ui.num(there)))


## How much of what is counted is there on the first day, if that is enough for a medal already. 0 if it is not.
static func _too_easy() -> int:
	var c: Dictionary = form.get("contest", {})
	var counts := str(c.get("counts", ""))
	var of := str(c.get("of", ""))
	var there := int(FIRST_DAY.get(of if counts == "stock" else counts, 0))
	if counts == "stock":
		var gifts: Variant = _sub(form, "founder").get("gifts")
		there += int((gifts as Dictionary).get(of, 0)) if gifts is Dictionary else 0
	var least := int(c.get("goal", 0))
	if str(c.get("kind", "")) != "race":
		var marks: Variant = c.get("marks")
		least = int((marks as Array)[0]) if marks is Array and not (marks as Array).is_empty() else 0
	return there if there >= least else 0


## A copy, because it is written into the scenario.
static func _fitting(counts: String, key: String) -> Variant:
	var both: Array = FITTING.get(counts, FITTING["people"])
	return both[0] if key == "goal" else (both[1] as Array).duplicate()


func _goal_changed() -> void:
	_changed()
	_show_medals()


func _number_goal(c: Dictionary, key: String, name: String, low: int, high: int) -> void:
	_sheet.add_child(Form.row(name, NumberField.new(float(c.get(key, low)), low, high, func(n: float) -> void:
		c[key] = n
		_goal_changed()), Ui.em(170.0)))


## Three numbers, for bronze, silver and gold.
func _three(c: Dictionary, key: String, name: String, high: int) -> void:
	if not c.get(key) is Array or (c[key] as Array).size() != 3:
		c[key] = [1, 1, 1]
	var all: Array = c[key]
	for i in 3:
		_sheet.add_child(Form.row(name % str(ENDINGS[i + 1][1]).to_lower(), NumberField.new(float(all[i]), 1, high, func(n: float) -> void:
			all[i] = n
			_goal_changed()), Ui.em(170.0)))


# --- Events --------------------------------------------------------------------------------------

func _events() -> void:
	_head("What happens on the way", "Each of these happens to every realm that takes part, as soon as all its conditions are true.")
	var all: Array = form.get("happening", [])
	for i in all.size():
		_sheet.add_child(_event_card(all, i))
	if all.is_empty():
		_sheet.add_child(Ui.para("Nothing yet."))
	if all.size() < HAPPENINGS:
		_sheet.add_child(_adder("Add an event", func() -> void:
			var made: Array = form.get("happening", [])
			made.append({"when": {"after_minutes": 5}, "text": "", "then": {}})
			form["happening"] = made
			_changed()
			_open_event(made.size() - 1)))


func _event_card(all: Array, i: int) -> Control:
	var h: Dictionary = all[i]
	var v := Ui.vbox(2)
	v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	for line in Vocab.lines(Vocab.TRIGGERS, h.get("when", {}) as Dictionary):
		v.add_child(ScenarioWin._point("time", line))
	if not str(h.get("text", "")).is_empty():
		v.add_child(Ui.para(str(h["text"]), "Bad" if bool(h.get("bad_news", false)) else ""))
	for line in Vocab.lines(Vocab.OUTCOMES, h.get("then", {}) as Dictionary):
		v.add_child(ScenarioWin._point("star", line))
	var edit := Ui.button("Change", "", _open_event.bind(i), "SmallButton")
	edit.set_meta("nav_id", "event %d" % i)
	var copy := Ui.button("", "copy", func() -> void:
		if all.size() < HAPPENINGS:
			all.insert(i + 1, h.duplicate(true))
			_changed()
			_rebuild.call_deferred(), "SmallButton")
	Ui.tip(copy, "Make a copy")
	var off := Ui.button("", "trash", func() -> void:
		all.remove_at(i)
		if all.is_empty():
			form.erase("happening")
		_changed()
		_rebuild.call_deferred(), "SmallButton")
	Ui.tip(off, "Take it away")
	var buttons := Ui.vbox(3, [edit, Ui.hbox(3, [copy, off])])
	return Ui.box("CardPanel", Ui.hbox(8, [v, buttons]))


func _open_event(i: int) -> void:
	_over(HappeningWin.new((form["happening"] as Array)[i] as Dictionary, _changed))


# --- Check -----------------------------------------------------------------------------------------

func _show_problems() -> void:
	if _problems.is_empty():
		_sheet.add_child(ScenarioWin._point("check", "Everything is in order. It can be played and shared."))
	else:
		_head("What has to be put right", "<<Click|Press>> a line to go to its page.".replace("<<Click|Press>>", "Press" if Pad.on else "Click"))
	for p in _problems:
		var field := str(p["field"])
		var root := field.get_slice(".", 0).get_slice("[", 0)
		var page := str(WHERE.get(root, "story"))
		var v := Ui.vbox(-2, [Ui.para(str(p["text"]), "Ink")])
		if not field.is_empty():
			v.add_child(Ui.para(field, "InkMuted"))
		var b := Ui.button("", "", func() -> void:
			_tabs.select(page)
			_turn(page), "CardButton")
		b.accessibility_name = str(p["text"])
		b.accessibility_description = field
		v.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 6)
		b.add_child(v)
		TownsPage._grow(b, v)
		_sheet.add_child(b)


# --- Leaving ------------------------------------------------------------------------------------------

func _save() -> bool:
	var made: Dictionary = Workshop.save_scenario(id, form)
	if not str(made["error"]).is_empty():
		SubWin.put_over(self, NoticeWin.new("It could not be saved", str(made["error"]), [["Back", Callable(), true]] as Array[Array]))
		return false
	id = str(made["id"])
	saved = true
	Recovery.keep()
	_say()
	Ui.flash(_state)
	return true


func _try_out() -> void:
	_check()
	if not _problems.is_empty():
		Sound.play("ui_error")
		_tabs.select("check")
		_turn("check")
		return
	var trouble: String = Workshop.lay_out_scenario(form)
	if trouble.is_empty():
		_menu.start_solo.emit("", {"draft": true, "draft_scenario": true, "new": true})
	else:
		SubWin.put_over(self, NoticeWin.new("It cannot be tried out", trouble, [["Back", Callable(), true]] as Array[Array]))


func close() -> void:
	if saved:
		super()
		return
	SubWin.put_over(self, NoticeWin.new("Leave without saving?", "What you have written since it was last saved would be lost.", [
		["Stay", Callable(), false],
		["Leave it", func() -> void:
			saved = true
			Recovery.keep()
			close(), false],
		["Save and leave", func() -> void:
			if _save():
				close(), true]] as Array[Array]))
