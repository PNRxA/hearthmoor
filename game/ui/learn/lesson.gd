class_name Lesson
extends RefCounted
## What the adviser of the guided first game says, step by step, what she points at and when she is satisfied. Every step only
## looks at the state of the world and the screen, so that doing things early, late or in another order is never wrong.
##
## A step is `{id, say, done: Callable -> bool, show: Callable -> what `Highlight` can point at}`. `say` may be a Callable that
## returns the text. Steps without `done` wait for a click on their button.

const MILITIA := 2

var hud: Hud
var steps: Array[Dictionary] = []
## Where things stood when the current step began.
var _from := Vector2.ZERO
var _zoom := 0
var _stock: Dictionary = {}
var _dealt := false
## Nothing has been said about raiders yet.
var _early := true
var _sites: Dictionary = {}


func _init(owner_hud: Hud) -> void:
	hud = owner_hud
	_write()


func _write() -> void:
	_step("hello", Say.t("Good morning. Perpetua Quill, adviser. I have served three rulers. Two of them listened, and one of those is still spoken of. This is your village. It is small, but so was I once."), Callable(), Callable(), Say.t("Good morning"))
	_step("pan", Say.t("First, have a look around. <<Hold {cam_up} {cam_left} {cam_down} {cam_right}, push the mouse against an edge of the screen, or drag with the middle button.|Push {cam} and your golden brackets wander over the land. Whatever they stand on is what your buttons are about.>> The dark parts are not night. They are places nobody has told you about yet."),
		func() -> bool: return _camera().distance_to(_from) > 6.0)
	_step("zoom", Say.t("<<Turn the wheel|Tilt the other stick up and down>> to look closer, or to pretend you are above it all."),
		func() -> bool: return hud.view.zoom_level() != _zoom)
	_step("home", Say.t("When you get lost, and you will, <<this button brings you home. So does {home}.|press {home} and you are home.>> Try it."),
		func() -> bool: return hud.view.is_home(),
		func() -> Variant: return _small_button("home"))
	_step("lumber", Say.t("Now to work. A village is a pile of wood that has been talked into something. <<Open Gathering, take the Lumber Camp|Press {pad_build} for the shelf, turn to Gathering with {pad_prev_town} and {pad_next_town}, take the Lumber Camp>> and put it down where I point. It wants trees around it."),
		_has.bind("lumber_camp"), _build.bind("lumber_camp"))
	_step("food", Say.t("People also insist on eating. A Forager's Hut lives off bushes and woods, in every season. Same drawer as before."),
		_has.bind("forager"), _build.bind("forager"))
	_step("houses", Say.t("Your people only multiply when there are empty beds. Two Houses, please, from the {drawer} drawer. <<Hold Shift to place more than one at a time.|You keep the plan in hand until you press {back}.>>", {drawer = Db.label("categories", "civic")}),
		_has.bind("house", 2), _build.bind("house"))
	_step("workplace", Say.t("While they hammer: <<click|go and press {pad_select} on>> your Lumber Camp. Every building will tell you what is the matter with it, if you ask."),
		func() -> bool: return _selected_workplace(), func() -> Variant: return _building_rect("lumber_camp"))
	_step("workers", Say.t("Here is who works in it. <<|Press {focus_hud} to get to the card, and {back} to leave it.>> They come and go by themselves, which is usually wiser than we are. Take one away with minus or add one with plus, just to have done it."),
		func() -> bool: return _fixed_crew(), func() -> Variant: return _card("_staff", "lumber_camp"))
	_step("auto", Say.t("Splendid. From now on that number is an order, and they will stand by it until they starve. Press Auto to give them their freedom back. They always know where they are needed."),
		func() -> bool: return not _fixed_crew(), _auto)
	_step("larder", Say.t("Up here is your larder: what is in it, and what comes in or goes out each minute. A green number is a good number. Anything red here is tomorrow's shouting."),
		Callable(), func() -> Variant: return _chip("food"), Say.t("Noted"))
	_step("seasons", Say.t("And this is the year. Farms do best in autumn and next to nothing in winter, so nobody should meet the snow with an empty larder. <<The buttons beside it pause time or hurry it along. {pause_game} and + work too.|Hold {pad_wheel} for a wheel that can pause time or hurry it along.>>"),
		Callable(), func() -> Variant: return _calendar(), Say.t("Winter. Noted"))
	_step("research", Say.t("Your people know things. Not many, so let us add one. Open the book of technologies<<| on the wheel of {pad_windows}>> and pick Agriculture."),
		func() -> bool: return _studies("agriculture"), func() -> Variant: return _tech("agriculture"))
	_step("plan", _plan_text, func() -> bool: return _studies("carpentry") and _studies("agriculture"), _plan)
	_step("scouts", Say.t("Close the book. You have one squad of scouts, and they are bored. <<Click them.|Press {next_idle} and there they are.>>"),
		func() -> bool: return _exploring() or _selected_unit("scout"), func() -> Variant: return _scout())
	_step("explore", Say.t("Tell them to explore on their own<<|, with {pad_wheel}>>. They like nothing better, and it keeps them out of the pantry."),
		func() -> bool: return _exploring() or Game.my_units("scout").is_empty(), func() -> Variant: return _explore())
	_step("law", Say.t("You may also pass a law. It costs nothing the first time, which is how it starts. Open the realm<<| on the wheel of {pad_windows}>>, turn to Laws and choose one that sounds like you."),
		func() -> bool: return (Db.own()["policies"] as Array).any(func(p: Variant) -> bool: return p != null), func() -> Variant: return _law())
	_step("well", Say.t("Now for comfort. Huts turn into cottages by themselves once they have clean water and somewhere to be grateful. Water first: a Well, in reach of your houses."),
		_has.bind("well"), _build.bind("well"))
	_step("shrine", Say.t("And a Shrine, for the being grateful. Keep it near the houses too. The circle shows how far it is heard."),
		_has.bind("shrine"), _build.bind("shrine"))
	_step("farm", _farm_text, _has.bind("farm"), _farm)
	_step("cottage", Say.t("Watch your houses. Those with water, faith and enough people inside will grow into cottages, which hold more people and pay more tax. It takes some planks, and I have put a few aside for you."),
		func() -> bool: return _cottage(), func() -> Variant: return _best_home())
	_step("idle", Say.t("Your scholars have run out of things to think about, and it shows. Pick anything you like. Pottery is useful and Storytelling is cheap. Five technologies bring a new age, and with it another law."),
		func() -> bool: return Db.own().get("researching") != null or (Db.own()["known"] as Array).size() >= 5, func() -> Variant: return _any_tech())
	_step("neighbour", _neighbour_text, func() -> bool: return _friend() >= 0, _look_for_neighbour)
	_step("pact", Say.t("So there you have neighbours, and nice ones. They have already shown your people how a market works, for nothing, which I find suspicious but useful. Open Diplomacy and offer them a trade pact."),
		func() -> bool: return _pact(), func() -> Variant: return _pact_button())
	_step("market", _market_text, _has.bind("market"), _market)
	_step("deal", _deal_text, func() -> bool: return _dealt, func() -> Variant: return _sell())
	_step("militia", _militia_text, func() -> bool: return _militia() >= MILITIA or _raid_over(), func() -> Variant: return _train_militia())
	_step("raid", _raid_text, func() -> bool: return _raid_over(), func() -> Variant: return _raiders())
	_step("bye", Say.t("That is all I know that fits on a page. The list on the left will always have something useful for you to do, and the question mark up there has the long version. The world goes on from here, and it is yours. I shall be in the archive, being right about things."),
		Callable(), func() -> Variant: return hud._goals, Say.t("Thank you, Mistress Quill"))


func _step(id: String, say: Variant, done := Callable(), show := Callable(), button := "") -> void:
	steps.append({"id": id, "say": say, "done": done, "show": show, "button": button})


## Called when a step comes up.
func begin(step_id: String) -> void:
	_early = steps.find_custom(func(s: Dictionary) -> bool: return s["id"] == step_id) < steps.find_custom(func(s: Dictionary) -> bool: return s["id"] == "militia")
	_from = _camera()
	_zoom = hud.view.zoom_level()
	_stock = {}


## Watches for a deal on the market, which leaves no trace but the goods that changed hands.
func watch() -> void:
	var now: Dictionary = (Db.own().get("stock", {}) as Dictionary).duplicate()
	if not _stock.is_empty() and hud._panel_id == "market" and not now.is_empty():
		var gold := float(now["gold"]) - float(_stock["gold"])
		for r: String in now:
			var change := float(now[r]) - float(_stock[r])
			if r != "gold" and absf(change) > 8.0 and absf(gold) > 3.0 and signf(change) != signf(gold):
				_dealt = true
	_stock = now


## Something that comes up in the middle of a step and is worth a word. Empty most of the time.
func aside() -> String:
	if hud.dilemma_open():
		return Say.t("Ah, one of these. People will bring you things to decide. There is no wrong answer, only consequences, and if you say nothing for long enough they will choose the cheapest one for you.")
	if _early and _raid_on() and _militia() < MILITIA:
		return Say.t("Raiders, and they have not even knocked. <<Click|Select>> your Town Hall and train two squads of Militia. It shoots arrows as well, so stay close to it. They only want what is in the larder. The rest of the lesson can wait.")
	return ""


# --- What she looks at ----------------------------------------------------------

func _camera() -> Vector2:
	return (hud.view.camera_rect() as Rect2).get_center()


func _has(kind: String, n := 1) -> bool:
	return Game.my_buildings(kind).size() >= n


func _studies(tech: String) -> bool:
	var own := Db.own()
	return (own["known"] as Array).has(tech) or str(own.get("researching")) == tech or (own["research_queue"] as Array).has(tech)


func _known(tech: String) -> bool:
	return (Db.own().get("known", []) as Array).has(tech)


func _sel(type: String) -> PackedInt32Array:
	var s: Dictionary = hud._selection._sel
	return s.get("ids", PackedInt32Array()) if str(s.get("type", "")) == type else PackedInt32Array()


func _selected_workplace() -> bool:
	for id in _sel("building"):
		var b: Dictionary = Game.building(id)
		if not b.is_empty() and int(b["owner"]) == Game.my_civ() and int(Db.building(str(b["kind"]))["workers"]) > 0:
			return true
	return false


func _fixed_crew() -> bool:
	for id: int in Game.my_buildings(""):
		var d: Variant = Game.building(id).get("detail")
		if d is Dictionary and (d as Dictionary)["workers_wanted"] != null:
			return true
	return false


func _selected_unit(kind: String) -> bool:
	return Array(_sel("units")).any(func(id: int) -> bool: return str(Game.unit(id).get("kind", "")) == kind)


func _exploring() -> bool:
	return Array(Game.my_units("scout") as PackedInt32Array).any(func(id: int) -> bool: return str(Game.unit(id).get("activity", "")) == "exploring")


func _cottage() -> bool:
	return Array(Game.my_buildings("house") as PackedInt32Array).any(func(id: int) -> bool: return int(Game.building(id).get("tier", 1)) > 1)


## Somebody we have met, or -1.
func _friend() -> int:
	for c: Dictionary in Game.civs():
		if int(c["id"]) != Game.my_civ() and bool(c["met"]) and str(c["ruler"]) != "fallen":
			return int(c["id"])
	return -1


func _pact() -> bool:
	return Game.civs().any(func(c: Dictionary) -> bool: return bool(c["trade_pact"]) and int(c["id"]) != Game.my_civ())


## Squads we have, and those being drilled.
func _militia() -> int:
	var n: int = Array(Game.my_units("") as PackedInt32Array).filter(func(id: int) -> bool: return bool(Db.unit(str(Game.unit(id).get("kind", ""))).get("military", false))).size()
	for id: int in Game.my_buildings("town_center"):
		var d: Variant = Game.building(id).get("detail")
		if d is Dictionary:
			n += ((d as Dictionary)["queue"] as Array).filter(func(u: Variant) -> bool: return bool(Db.unit(str(u)).get("military", false))).size()
	return n


func _raid_over() -> bool:
	return int(Trials.now().get("value", 0)) > 0


func _raid_on() -> bool:
	return int(Trials.now().get("waves", 0)) > 0 and not _raid_over()


# --- What she says when it depends ------------------------------------------------

func _plan_text() -> String:
	if not _studies("agriculture"):
		if _studies("carpentry"):
			return Say.t("Ah. <<Without Shift|Unless you tell them to plan it>>, scholars drop one book to open another, and now nobody is studying Agriculture. <<Hold Shift and click|Go and press {nav_second} on>> it, and it goes back on the pile.")
		return Say.t("Agriculture first, since we do like to eat. <<Click|Pick>> it, and then we shall make a plan.")
	return Say.t("Scholars dislike surprises. <<Hold Shift and click|Press {nav_second} on>> Carpentry, and they will study it next without being asked.")


func _market_text() -> String:
	if not _known("trade") and not _has("market"):
		return Say.sentences([Say.t("A market would be next, but nobody here knows how to keep one. The neighbours do, and they like to show off."),
			Say.t("Your scouts will find them soon.") if _exploring() else Say.t("Send your scouts exploring until they find them.")])
	return Say.t("A Market Square next, from the {drawer} drawer. It earns gold, and it lets you turn what you have into what you need.", {drawer = Db.label("categories", "civic")})


func _farm_text() -> String:
	if not _studies("agriculture"):
		return Say.t("A Farm would be next, but nobody is studying Agriculture. Open the book of technologies and pick it. <<Hold Shift|Use {nav_second}>> if you do not want to interrupt anybody.")
	if not _known("agriculture") and str(Db.own().get("researching")) != "agriculture":
		return Say.t("Agriculture is on your scholars' list, right after what they are reading now. Do as you please until then. I will be here, not tapping my foot.")
	if not _known("agriculture"):
		return Say.t("Your scholars are nearly done with Agriculture. The bar on the left shows how nearly. Do as you please until then. I will be here, not tapping my foot.")
	return Say.t("Agriculture! The idea is that food stays where you put it. Build a Farm on good soil, light green if you can get it.")


func _neighbour_text() -> String:
	if Game.my_units("scout").is_empty():
		return Say.t("Ah. The scouts are no more. It happens to the curious. <<Click|Select>> your Town Hall and train new ones, and tell them to explore.")
	if not _exploring():
		return Say.t("Somebody else lives in this valley. I have seen their smoke. Send your scouts exploring until they find out who it is.")
	return Say.t("Somebody else lives in this valley. I have seen their smoke. Your scouts will run into them any moment now. Use the time: more houses are never wrong, and neither is a Quarry on a stone outcrop.")


func _deal_text() -> String:
	if not _has("market"):
		return Say.sentences([Say.t("To sell anything we need a market first."), _market_text()])
	if not _built("market"):
		return Say.t("They are putting up the stalls. Once it stands, open the market and sell something you have too much of.")
	return Say.t("The market is open. Sell a little of something you have plenty of, or buy what you lack. Every deal moves the price, so do not be greedy all at once.")


func _militia_text() -> String:
	if _raid_on():
		return Say.t("Somebody has heard about your market. Never mind the timing. <<Click|Select>> your Town Hall and train two squads of Militia, now would be good.")
	return Say.t("One unpleasant matter. A village with a market is a village worth robbing. <<Click|Select>> your Town Hall and train two squads of Militia. They are bakers with clubs, but they are your bakers.")


func _raid_text() -> String:
	if not _raid_on():
		return Say.t("Good. There is a band of ruffians in the hills who will want to meet them. Your Town Hall shoots arrows, so stay close to it. <<Drag a box around your squads to select them.|Tap {pad_box} to select every soldier in view, or hold it to draw a box around them.>>")
	return Say.t("There they are! Select your Militia and <<right-click|press {pad_order} on>> the raiders. Fight near the Town Hall, which has archers in the attic.")


# --- What she points at -------------------------------------------------------------

func _built(kind: String) -> bool:
	return Array(Game.my_buildings(kind) as PackedInt32Array).any(func(id: int) -> bool: return str((Game.building(id)["state"] as Dictionary)["type"]) != "constructing")


## Whatever covers the build bar has to go first.
func _way_out() -> Variant:
	for i in range(hud._windows.size() - 1, -1, -1):
		var w: Win = hud._windows[i]
		if w is HudWin or w is TrialRules:
			for c in w.get_children():
				if c is Button:
					return c
	return null


## The drawer, then the card, then the ground.
func _build(kind: String) -> Variant:
	if not hud._build.visible:
		return _way_out()
	if hud._mode == "place:" + kind:
		return _site(kind)
	var bar := hud._build
	var category := str(Db.building(kind)["category"])
	if bar.open_category == category and bar._cards.has(kind) and bar._tray.visible:
		return bar._cards[kind]
	# With a gamepad there is no bar until it is called for.
	return bar._tabs[category] if (bar._tabs[category] as Control).is_visible_in_tree() else null


## A good place for a building. Looked up again only once in a while, and when what was found is taken.
func _site(kind: String) -> Variant:
	var now := Time.get_ticks_msec()
	var s: Dictionary = _sites.get(kind, {})
	if s.is_empty() or now - int(s["at"]) > 1500 or int(s["n"]) != Game.my_buildings("").size():
		s = {"at": now, "n": Game.my_buildings("").size(), "tile": hud.view.suggest_site(kind)}
		_sites[kind] = s
	var tile: Vector2i = s["tile"]
	var side := int(Db.building(kind)["size"])
	return Rect2i(tile, Vector2i(side, side)) if tile.x >= 0 else null


func _plan() -> Variant:
	return _tech("carpentry" if _studies("agriculture") else "agriculture")


func _market() -> Variant:
	return _build("market") if _known("trade") else _look_for_neighbour()


## The button that undoes a fixed crew, on the card of the building that has one.
func _auto() -> Variant:
	for id: int in Game.my_buildings(""):
		var b := Game.building(id) as Dictionary
		if not b.get("detail") is Dictionary or (b["detail"] as Dictionary)["workers_wanted"] == null:
			continue
		if _sel("building").has(id) and hud._left.visible:
			return hud._selection._building._auto
		var side := int(Db.building(str(b["kind"]))["size"])
		return Rect2i(b["at"] as Vector2i, Vector2i(side, side)) if hud._build.visible else _way_out()
	return null


func _farm() -> Variant:
	if not _studies("agriculture"):
		return _tech("agriculture")
	if not _known("agriculture"):
		return hud._research if hud._left.visible else _way_out()
	return _build("farm")


func _building_rect(kind: String) -> Variant:
	if not hud._build.visible:
		return _way_out()
	var all: PackedInt32Array = Game.my_buildings(kind)
	if all.is_empty():
		return null
	var b: Dictionary = Game.building(all[0])
	var side := int(Db.building(kind)["size"])
	return Rect2i(b["at"] as Vector2i, Vector2i(side, side))


## Part of the card of a selected building, or a building to select.
func _card(part: String, kind: String) -> Variant:
	if _selected_workplace() and hud._left.visible:
		return hud._selection._building.get(part)
	return _building_rect(kind)


func _chip(r: String) -> Variant:
	return (_top()._chips as Dictionary)[r]


func _top() -> TopBar:
	for c in hud._root.get_children():
		if c is TopBar:
			return c
	return null


func _calendar() -> Variant:
	return _top()._calendar


## One of the small buttons above the minimap, by its icon.
func _small_button(icon_id: String) -> Variant:
	for row in hud._right.get_children():
		for b in row.get_children():
			if b is Button and (b as Button).icon == Ui.icon(icon_id):
				return b if (b as Control).is_visible_in_tree() else _way_out()
	return null


func _tech(id: String) -> Variant:
	if hud._panel_id != "tech":
		return hud._shortcuts["tech"] if hud._right.visible else _way_out()
	return ((hud._windows[0] as TechPanel)._nodes as Dictionary).get(id)


## Something that can be studied now, useful things first.
func _any_tech() -> Variant:
	var open: Array[String] = ["pottery", "storytelling", "mining", "wayfinding", "archery"]
	for id in open:
		if not _known(id):
			return _tech(id)
	return _tech("animal_husbandry")


func _scout() -> Variant:
	if not hud._left.visible:
		return _way_out()
	return _unit_rect(Game.my_units("scout") as PackedInt32Array)


func _unit_rect(ids: PackedInt32Array) -> Variant:
	if ids.is_empty():
		return null
	var at: Vector2 = Game.unit(ids[0]).get("pos", Vector2.ZERO)
	# With room to walk: what we hear of a squad is always a little old.
	return Rect2i(Vector2i((at - Vector2(1.0, 1.5)).round()), Vector2i(2, 2))


func _explore() -> Variant:
	return hud._selection._units._explore if _selected_unit("scout") and hud._left.visible else _scout()


func _law() -> Variant:
	if hud._panel_id != "realm":
		return hud._shortcuts["realm"] if hud._right.visible else _way_out()
	var panel := hud._windows[0] as RealmPanel
	if panel._first != "laws":
		return panel._tabs.button("laws")
	for g in panel._page.find_children("*", "GridContainer", true, false):
		for b in g.get_children():
			if b is Button and not (b as Button).disabled:
				return b
	return null


## The hut that is closest to becoming something better.
func _best_home() -> Variant:
	var best: Variant = null
	var least := 99
	for id: int in Game.my_buildings("house"):
		var b: Dictionary = Game.building(id)
		if not b.get("detail") is Dictionary:
			continue
		var missing := ((b["detail"] as Dictionary)["missing"] as Array).size() * 10 - int((b["detail"] as Dictionary)["residents"])
		if missing < least:
			least = missing
			best = Rect2i(b["at"] as Vector2i, Vector2i(2, 2))
	return best


func _look_for_neighbour() -> Variant:
	if Game.my_units("scout").is_empty():
		return _train("scout")
	return null if _exploring() else _explore()


func _pact_button() -> Variant:
	if hud._panel_id != "diplomacy":
		return hud._shortcuts["diplomacy"] if hud._right.visible else _way_out()
	for b: Button in hud._windows[0].body.find_children("*", "Button", true, false):
		if b.text == Say.known(str((DiplomacyPanel.DEALS["trade_pact"] as Array)[0])):
			return b
	return null


func _sell() -> Variant:
	if not _has("market"):
		return _market()
	if not _built("market"):
		return _building_rect("market")
	if hud._panel_id != "market":
		return hud._shortcuts["market"] if hud._right.visible else _way_out()
	var rows: Dictionary = (hud._windows[0] as MarketPanel)._rows
	var stock: Dictionary = Db.own()["stock"]
	var best := "wood"
	for r: String in rows:
		if float(stock[r]) > float(stock[best]):
			best = r
	return (rows[best] as Dictionary)["sell"]


func _train(unit: String) -> Variant:
	var hall: PackedInt32Array = Game.my_buildings("town_center")
	if hall.is_empty():
		return null
	if _sel("building").has(hall[0]) and hud._left.visible:
		for b in hud._selection._building._train_row.get_children():
			if str(b.get_meta("unit", "")) == unit:
				return b
	return _building_rect("town_center")


func _train_militia() -> Variant:
	return _train("militia")


func _raiders() -> Variant:
	return _unit_rect(hud.view.foes_in_sight() as PackedInt32Array) if _raid_on() else null
