class_name WorkshopWin
extends Win
## What players have made: maps, scenarios and mods, on three pages. Each page is a list, and beside it what the chosen one is about.

# translate
const KINDS := {"map": ["Maps", "map"], "scenario": ["Scenarios", "scenario"], "mod": ["Mods", "mod"]}
# translate
const EMPTY := {
	"map": "No maps yet. Draw one, or take in a file that somebody gave you.",
	"scenario": "No scenarios yet. Write one, or take in a file that somebody gave you.",
	"mod": "No mods yet. Take in a file that somebody gave you, or open the folder and read the guide in it.",
}
## What `contents` of a mod counts.
const CONTENTS: Array[String] = ["new_buildings", "changed_buildings", "new_units", "changed_units", "stories", "names", "maps", "scenarios"]

var _menu: MainMenu
var _kind := ""
var _tabs := Segments.new(4)
var _all: Array[Dictionary] = []
var _chosen := ""
var _cards: Dictionary = {}
var _list: VBoxContainer
var _about: VBoxContainer
var _foot: HFlowContainer
var _head: HFlowContainer


func _init(menu: MainMenu, kind := "map") -> void:
	super(Say.t("Workshop"), Vector2(1060, 600))
	_menu = menu
	_kind = kind


func build() -> void:
	for id: String in KINDS:
		_tabs.add(id, Say.known(str(KINDS[id][0])), "workshop/" + str(KINDS[id][1]), "", "TabButton").add_theme_constant_override("icon_max_width", 16)
	_tabs.picked.connect(_turn)
	body.add_child(_tabs)
	_head = HFlowContainer.new()
	_head.add_theme_constant_override("h_separation", 6)
	_head.add_theme_constant_override("v_separation", 4)
	body.add_child(_head)
	_list = Ui.vbox(4)
	var left := Ui.scroll(_list)
	_about = Ui.vbox(7)
	_foot = HFlowContainer.new()
	_foot.add_theme_constant_override("h_separation", 6)
	_foot.add_theme_constant_override("v_separation", 4)
	var right := Ui.vbox(6, [Ui.scroll(_about), _foot])
	right.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	right.size_flags_stretch_ratio = 1.35
	var cols := Ui.hbox(14, [left, right])
	cols.size_flags_vertical = Control.SIZE_EXPAND_FILL
	body.add_child(cols)
	get_window().files_dropped.connect(_on_dropped)
	_tabs.select(_kind)
	_turn(_kind)


func _on_dropped(files: PackedStringArray) -> void:
	for f in files:
		take_in(f)


# --- The list -------------------------------------------------------------------

func _turn(kind: String) -> void:
	_kind = kind
	_chosen = ""
	HudWin.clear(_head)
	match kind:
		"map":
			_head.add_child(Ui.button(Say.t("New map"), "plus", _new_map))
		"scenario":
			_head.add_child(Ui.button(Say.t("New scenario"), "plus", write.bind("")))
	var bring := Ui.button(Say.t("Take in a file"), "workshop/take_in", _open_offers)
	Ui.tip(bring, Say.t("Take in a file\nA map, scenario or mod that somebody has shared with you. Its name ends in .hearthpack."))
	_head.add_child(bring)
	var folder := Ui.button(Say.t("Open the folder"), "search", _open_folder)
	Ui.tip(folder, Say.t("Open the folder\nWhere your maps, scenarios and mods lie as plain text files, with a guide that explains every line."))
	_head.add_child(folder)
	refresh()


## Reads the folder again.
func refresh(choose := "") -> void:
	_all = Workshop.list(_kind)
	if not choose.is_empty():
		_chosen = choose
	if not _all.any(func(e: Dictionary) -> bool: return str(e["id"]) == _chosen):
		_chosen = str(_all[0]["id"]) if not _all.is_empty() else ""
	HudWin.clear(_list)
	_cards.clear()
	for e in _all:
		_list.add_child(_card(e))
	if _all.is_empty():
		_list.add_child(Ui.para(Say.known(str(EMPTY[_kind]))))
	_show()


func _card(e: Dictionary) -> Button:
	var id := str(e["id"])
	var b := Ui.button("", "", _choose.bind(id), "CardButton")
	b.toggle_mode = true
	b.set_meta("nav_id", id)
	b.accessibility_name = str(e["name"])
	var pic: Texture2D = Workshop.picture(id) if _kind == "map" else null
	var img := Ui.img(pic if pic != null else Ui.icon("workshop/" + _kind), 48 if _kind == "map" else 32)
	var name := Ui.label(str(e["name"]), "Ink")
	name.clip_text = true
	name.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	var line := Say.t("Cannot be used yet") if not (e["problems"] as Array).is_empty() else _by(e)
	var under := Ui.label(line, "InkMuted")
	under.clip_text = true
	under.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	b.accessibility_description = line
	var words := Ui.vbox(-2, [name, under])
	words.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	words.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var row := Ui.hbox(8, [img, words])
	if not (e["problems"] as Array).is_empty():
		row.add_child(Ui.img(Ui.icon("warning"), 16))
	b.custom_minimum_size.y = Ui.em(58.0 if _kind == "map" else 50.0)
	b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 6)
	b.add_child(row)
	_cards[id] = b
	return b


static func _by(e: Dictionary) -> String:
	if bool(e["sample"]):
		return Say.t("An example")
	return Say.t("Made by: {name}", {name = e["author"]}) if not str(e["author"]).is_empty() else Say.t("Made by you or a friend")


func _choose(id: String) -> void:
	_chosen = id
	_show()


func _entry() -> Dictionary:
	for e in _all:
		if str(e["id"]) == _chosen:
			return e
	return {}


# --- What it is about --------------------------------------------------------------

func _show() -> void:
	for id: String in _cards:
		(_cards[id] as Button).set_pressed_no_signal(id == _chosen)
	HudWin.clear(_about)
	HudWin.clear(_foot)
	var e := _entry()
	if e.is_empty():
		return
	_about.add_child(Ui.vbox(-2, [Ui.para(str(e["name"]), "Head"), Ui.para(_by(e))]))
	if not str(e["about"]).is_empty():
		_about.add_child(Ui.para(str(e["about"]), ""))
	match _kind:
		"map":
			_about_map(e)
		"scenario":
			_about_scenario(e)
		"mod":
			_about_mod(e)
	var bad: Array = e["problems"]
	if not bad.is_empty():
		_about.add_child(Ui.label(Say.t("What has to be put right"), "Head"))
		for p: Variant in bad.slice(0, 20):
			_about.add_child(ScenarioWin._point("cross", str(p)))
		if bad.size() > 20:
			_about.add_child(Ui.para(Say.n(bad.size() - 20, "There is {n} more.", "There are {n} more.")))
	_fill_foot(e)


func _about_map(e: Dictionary) -> void:
	var pic: Texture2D = Workshop.picture(_chosen)
	if pic != null:
		var img := Ui.img(pic, 200)
		var frame := Ui.box("PageInsetPanel", img)
		frame.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
		_about.add_child(frame)
	if int(e["w"]) > 0:
		_about.add_child(Ui.para(Say.many([Say.t("{width} by {height} tiles", {width = int(e["w"]), height = int(e["h"])}), Say.n(int(e["starts"]), "room for {n} realm", "room for {n} realms")])))


func _about_scenario(e: Dictionary) -> void:
	var d := Trials.from_file(Workshop.scenario(_chosen), bool(e["sample"]))
	if not str(d["goal"]).is_empty():
		_about.add_child(ScenarioWin._point("objectives", str(d["goal"])))
	_about.add_child(ScenarioWin.medals(d, -1))
	if e.get("map") != null:
		_about.add_child(Ui.para(Say.t("It is played on this map: {name}.", {name = Workshop.entry("map", str(e["map"]))["name"]})))
	var mods: Array[String] = []
	for m: Variant in e.get("mods", []):
		mods.append(str(Workshop.entry("mod", str(m))["name"]))
	if not mods.is_empty():
		_about.add_child(Ui.para(Say.t("It needs these mods: {names}.", {names = Say.many(mods)})))


func _about_mod(e: Dictionary) -> void:
	_about.add_child(Ui.para(Say.t("Version {version}", {version = e["version"]})))
	var c: Dictionary = e.get("contents", {})
	for key: String in CONTENTS:
		var n := int(c.get(key, 0))
		if n > 0:
			_about.add_child(ScenarioWin._point("star", _contents(key, n)))
	_about.add_child(Ui.para(Say.t("Choose it under Extras when you make a new world. Mods are data only and cannot run anything on your computer.")))


func _fill_foot(e: Dictionary) -> void:
	var sample := bool(e["sample"])
	var fine: bool = (e["problems"] as Array).is_empty()
	match _kind:
		"map":
			_foot.add_child(Ui.button(Say.t("Work on it"), "edit", _edit_map, "PrimaryButton"))
		"scenario":
			_foot.add_child(Ui.button(Say.t("Work on it"), "edit", write.bind(_chosen), "PrimaryButton"))
			var play := Ui.button(Say.t("Play"), "play", func() -> void:
				_menu._open(ScenarioWin.new(_menu, ScenarioWin.MADE + _chosen)))
			play.disabled = not fine
			_foot.add_child(play)
	if _kind != "mod" and not sample:
		_small(Say.t("Rename"), "edit", _rename)
	if _kind != "mod" or sample:
		var copy := _small(Say.t("Make a copy"), "copy", _duplicate)
		if _kind == "mod":
			Ui.tip(copy, Say.t("Make a copy\nPuts its files into your folder, where you can change them. The game then uses yours."))
	var give := _small(Say.t("Share"), "workshop/give_away", _give_away)
	give.disabled = not fine and _kind != "map"
	Ui.tip(give, Say.t("Share\nPacks it into one file that you can give to anybody."))
	if not sample:
		_small(Say.t("Delete"), "trash", _delete)


func _small(text: String, icon_id: String, action: Callable) -> Button:
	var b := Ui.button(text, icon_id, action, "SmallButton")
	b.add_theme_constant_override("icon_max_width", 16)
	_foot.add_child(b)
	return b


# --- What one can do with it ---------------------------------------------------------

func _tell(head: String, text: String) -> void:
	SubWin.put_over(self, NoticeWin.new(head, text, [[Say.t("Back"), Callable(), true]] as Array[Array]))


func _new_map() -> void:
	SubWin.put_over(self, NewMapWin.new(func() -> void: _menu.edit_map.emit()))


func _edit_map() -> void:
	var trouble: String = Workshop.open_map(_chosen)
	if trouble.is_empty():
		_menu.edit_map.emit()
	else:
		_tell(Say.t("This map cannot be opened"), trouble)


## Opens the scenario editor. An empty id is a new one, and `resume` goes on with what was on the table.
func write(id: String, resume := false) -> void:
	if not resume:
		var f: Dictionary = Workshop.scenario(id)
		if f.is_empty():
			_tell(Say.t("This scenario cannot be opened"), "\n".join(Workshop.entry("scenario", id)["problems"] as Array))
			return
		var own: bool = not id.is_empty() and not bool(Workshop.entry("scenario", id)["sample"])
		if id.is_empty():
			f["author"] = Settings.text("name")
		ScenarioEditor.lay_out(id if own else "", f)
	var w := ScenarioEditor.new(_menu)
	w.closed.connect(func() -> void: refresh(ScenarioEditor.id))
	SubWin.put_over(self, w)


func _rename() -> void:
	var id := _chosen
	SubWin.put_over(self, AskWin.new(Say.t("A new name"), Say.t("Name"), str(_entry()["name"]), 40, func(text: String) -> String:
		var trouble: String = Workshop.rename(_kind, id, text)
		if trouble.is_empty():
			refresh(id)
		return trouble))


func _duplicate() -> void:
	var made: Dictionary = Workshop.duplicate(_kind, _chosen)
	if str(made["error"]).is_empty():
		refresh(str(made["id"]))
	else:
		_tell(Say.t("That did not work"), str(made["error"]))


func _delete() -> void:
	var id := _chosen
	var sure := func() -> void:
		var trouble: String = Workshop.delete(_kind, id)
		refresh()
		if not trouble.is_empty():
			_tell(Say.t("That did not work"), trouble)
	var after := Say.t("Worlds that were made with this mod will not open without it.") if _kind == "mod" else Say.t("Worlds that were made with it are not affected.")
	var users: PackedStringArray = Workshop.played_on(id) if _kind == "map" else PackedStringArray()
	if users.size() == 1:
		after = Say.sentences([Say.t("The scenario \"{name}\" is played on it and cannot be played without it.", {name = users[0]}), after])
	elif users.size() > 3:
		after = Say.sentences([Say.n(users.size(), "{n} scenario is played on it and cannot be played without it.", "{n} scenarios are played on it and cannot be played without it."), after])
	elif not users.is_empty():
		after = Say.sentences([Say.t("These scenarios are played on it and cannot be played without it: {names}.", {names = Say.many(users)}), after])
	SubWin.put_over(self, NoticeWin.new(Say.t("Delete it?"), "%s\n%s" % [_entry()["name"], Say.sentences([Say.t("It will be gone for good."), after])],
		[[Say.t("Keep it"), Callable(), true], [Say.t("Delete"), sure, false]] as Array[Array]))


func _give_away() -> void:
	var made: Dictionary = Workshop.export(_kind, _chosen, "")
	if not str(made["error"]).is_empty():
		_tell(Say.t("It cannot be shared yet"), str(made["error"]))
		return
	var path := str(made["path"])
	var actions: Array[Array] = [[Say.t("Good"), Callable(), true]]
	if DisplayServer.get_name() != "headless":
		actions.push_front([Say.t("Show the file"), func() -> void: OS.shell_show_in_file_manager(path), false])
	SubWin.put_over(self, NoticeWin.new(Say.t("Ready to share"), Say.t("Everything is in this one file:\n{path}", {path = path}), actions))


func _open_folder() -> void:
	var path: String = Workshop.folder()
	if OS.shell_open(path) != OK:
		_tell(Say.t("Your folder"), path)


# --- After an accident -------------------------------------------------------------------

## Asks about work that was not saved when the program last died, one after the other.
func offer_lost() -> void:
	for kind in Recovery.found():
		var drop := func() -> void:
			Recovery.drop(kind)
			offer_lost()
		var name := Recovery.name_of(kind)
		SubWin.put_over(self, NoticeWin.new(Say.t("Unsaved work"), Say.t("The game ended before this was saved, but a copy of it was kept: {name}", {name = name}), [
			[Say.t("Throw it away"), drop, false], [Say.t("Go on with it"), _go_on.bind(kind), true]] as Array[Array]))
		return


func _go_on(kind: String) -> void:
	var trouble := Recovery.restore(kind)
	if not trouble.is_empty():
		Recovery.drop(kind)
		_tell(Say.t("The copy cannot be opened"), trouble)
	elif kind == "map":
		_menu.edit_map.emit()
	else:
		write("", true)


# --- Taking in --------------------------------------------------------------------------

func _open_offers() -> void:
	SubWin.put_over(self, TakeInWin.new(self))


## Takes in a file, asks before anything is replaced, and shows it in the list.
func take_in(path: String, replace := false) -> void:
	var made: Dictionary = Workshop.import(path, replace)
	if bool(made["exists"]):
		SubWin.put_over(self, NoticeWin.new(Say.t("You have this mod already"), Say.t("Shall the one from the file take its place? Worlds that are played with the old one will no longer open."),
			[[Say.t("Keep the old one"), Callable(), true], [Say.t("Replace it"), take_in.bind(path, true), false]] as Array[Array]))
	elif not str(made["error"]).is_empty():
		_tell(Say.t("This file cannot be taken in"), str(made["error"]))
	else:
		_tabs.select(str(made["kind"]))
		_turn(str(made["kind"]))
		refresh(str(made["id"]))


static func _contents(what: String, n: int) -> String:
	match what:
		"new_buildings":
			return Say.n(n, "{n} new building", "{n} new buildings")
		"changed_buildings":
			return Say.n(n, "{n} changed building", "{n} changed buildings")
		"new_units":
			return Say.n(n, "{n} new kind of squad", "{n} new kinds of squads")
		"changed_units":
			return Say.n(n, "{n} changed kind of squad", "{n} changed kinds of squads")
		"stories":
			return Say.n(n, "{n} story", "{n} stories")
		"names":
			return Say.n(n, "New names for {n} of the peoples", "New names for {n} of the peoples")
		"maps":
			return Say.n(n, "{n} map", "{n} maps")
	return Say.n(n, "{n} scenario", "{n} scenarios")
