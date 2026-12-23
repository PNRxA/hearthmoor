class_name FaithPage
extends HBoxContainer
## What our people believe, town by town, how we treat the others, and how far each faith of the world has come.
##
## Shares and followers creep all the time. They move bars and numbers; the rows themselves stay where they are.

var _hud: Hud
var _head: HBoxContainer
var _head_key := "-"
var _found: Button
var _why: Label
var _stance: Segments
var _stance_note: Label
var _letters: Rich
var _towns: VBoxContainer
## By town: `{box, name, icon, bar, note}`.
var _rows: Dictionary = {}
var _world: VBoxContainer
var _world_key := "-"
## By faith: the label with its towns and followers.
var _counts: Dictionary = {}


func _init(hud: Hud) -> void:
	_hud = hud
	size_flags_vertical = Control.SIZE_EXPAND_FILL
	add_theme_constant_override("separation", 14)
	_head = Ui.hbox(10)
	_found = Ui.button(Say.t("Found a faith"), "faith", func() -> void: _hud.open_window(FaithWin.new()))
	_found.add_theme_constant_override("icon_max_width", 16)
	_found.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	Ui.tip(_found, Say.t("Found a faith\nPick a name for it and two things it asks of people. It spreads from your shrines by itself, along roads and trade routes, and followers abroad write home."))
	_why = Ui.para("", "Bad")
	_why.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	_stance = Segments.new()
	for s: Dictionary in Db.list("faith_stances"):
		_stance.add(str(s["id"]), str(s["name"]), "faith_stance/" + str(s["id"]), _stance_tip.bind(s), "SmallButton")
	_stance.picked.connect(_pick_stance)
	_stance_note = Ui.para("")
	_stance_note.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	_letters = Rich.new().wrap()
	_towns = Ui.vbox(4)
	var hint := Ui.para(Say.t("People drift towards what they hear most: from their own shrines and temples, from neighbours, traders and pilgrims."))
	hint.visible = Ui.screen().y >= 560.0
	var here := Ui.vbox(8, [Ui.box("PageInsetPanel", _head), Ui.hbox(10, [_found, _why]), Ui.hbox(10, [_stance, _stance_note]), _letters,
		Ui.para(Say.t("What each town believes"), "Head"), hint, _towns])
	_world = Ui.vbox(6)
	var abroad := Ui.para(Say.t("Faiths of the world"), "Head")
	if Ui.screen().x < Ui.em(640.0):
		# One below the other, or one of them would leave the window.
		add_child(Ui.scroll(Ui.vbox(10, [here, abroad, _world])))
		return
	# Scrolls as a whole, since on a low screen the towns would have no room left.
	var left := Ui.scroll(here)
	left.size_flags_stretch_ratio = 1.2
	add_child(left)
	var right := Ui.vbox(6, [abroad, Ui.scroll(_world)])
	right.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	add_child(right)


func refresh() -> void:
	var f := Creed.own()
	if f.is_empty():
		return
	_refresh_head(f)
	var mine: bool = f["founded"] != null
	var full := (f["creeds"] as Array).size() >= Db.list("faiths").size()
	_found.visible = not mine and not full
	_found.disabled = not Creed.can_found()
	var why := str(f["refusal"])
	if why.is_empty() and _found.disabled:
		why = Say.t("The ceremony costs {n} gold", {n = int(f["fee"])})
	_why.get_parent().visible = _found.visible
	_why.text = why
	_stance.select(str(f["stance"]))
	var wait := int(f["stance_wait"])
	for s: Dictionary in Db.list("faith_stances"):
		_stance.button(str(s["id"])).disabled = wait > 0 and str(s["id"]) != str(f["stance"])
	_stance_note.text = Say.t("Minds can change again in {time}.", {time = Ui.ticks(wait)}) if wait > 0 else Say.t("How we treat those who believe something else.")
	_letters.visible = int(f["abroad"]) > 0
	if _letters.visible:
		_letters.set_rich(Say.n(int(f["abroad"]), "{n} follower in another realm writes home, per minute: [i resource/gold] {gold} [i culture] {culture}", "{n} followers in other realms write home, per minute: [i resource/gold] {gold} [i culture] {culture}", {gold = Ui.colored(Ui.signed(float(f["letter_gold"])), Ui.INK_GOOD), culture = Ui.colored(Ui.signed(float(f["letter_culture"])), Ui.INK_GOOD)}))
	_refresh_towns(f["towns"] as Array)
	_refresh_world(f["creeds"] as Array)


func _refresh_head(f: Dictionary) -> void:
	var ours: Variant = f["ours"]
	var c := Creed.of(str(ours)) if ours != null else {}
	# Several, and none of them with most of the people behind it.
	var many: bool = (f["towns"] as Array).any(func(t: Dictionary) -> bool: return not (t["shares"] as Array).is_empty())
	var key := str([ours, f["founded"], c.get("tenets"), many])
	if key == _head_key:
		return
	_head_key = key
	HudWin.clear(_head)
	if c.is_empty():
		var text := Say.t("People go to the shrine, and are pleasant about it. A faith of your own gives them something to sing. If you wait, traders and pilgrims will bring somebody else's, and that is fine as well.")
		if many:
			text = Say.t("There are several songs here, and none is much louder than the others. Each town still lives by whatever it keeps.")
		var about := Ui.vbox(0, [Ui.label(Say.t("Many songs, no chorus") if many else Say.t("Nobody has agreed on anything yet"), "Head"), Ui.para(text)])
		about.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		_head.add_child(Ui.img(Ui.icon("faith"), 32))
		_head.add_child(about)
		return
	var faith := Db.entry("faiths", str(ours))
	var icon := Ui.img(Ui.icon("faith/" + str(ours)), 64 if Ui.screen().y >= 560.0 else 32)
	icon.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	Ui.tip(icon, func() -> String: return Creed.tip(_hud, str(ours)))
	var from := Say.t("Our own") if f["founded"] == ours else Say.t("Founded by: {realm}", {realm = Creed.who(_hud, c["founder"])})
	var name := Ui.para(str(faith["name"]), "Head")
	name.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var asks := HFlowContainer.new()
	asks.add_theme_constant_override("h_separation", 12)
	for id: String in c["tenets"]:
		var tenet := Db.entry("tenets", id)
		var row := Ui.hbox(4, [Ui.img(Ui.icon("tenet/" + id), 16), Ui.label(str(tenet["name"]), "Gold")])
		Ui.tip(row, Creed.tenet_tip(tenet))
		asks.add_child(row)
	# Large letters need the whole width for the name.
	var title: BoxContainer = Ui.vbox(0) if Settings.num("text_size") > 1.3 else Ui.hbox(8)
	title.add_child(name)
	title.add_child(Ui.label(from, "Muted"))
	var v := Ui.vbox(2, [title, Ui.para(Say.quote(str(faith["saying"]))), asks])
	v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_head.add_child(icon)
	_head.add_child(v)


func _refresh_towns(all: Array) -> void:
	var there: Dictionary = {}
	for i in all.size():
		var t: Dictionary = all[i]
		var id := int(t["town"])
		there[id] = true
		if not _rows.has(id):
			_rows[id] = _town_row(id)
			_towns.add_child((_rows[id] as Dictionary)["box"] as Control)
		var r: Dictionary = _rows[id]
		_towns.move_child(r["box"] as Control, i)
		(r["name"] as Label).text = Life.town_name(id)
		var keeps: Variant = t["keeps"]
		(r["icon"] as TextureRect).texture = Ui.icon("faith/" + str(keeps)) if keeps != null else Ui.icon("faith")
		(r["icon"] as TextureRect).modulate.a = 1.0 if keeps != null else 0.4
		(r["bar"] as ShareBar).set_shares(t["shares"] as Array)
		var shares: Array = t["shares"]
		(r["note"] as Label).text = "%d%%" % int((shares[0] as Dictionary)["share"]) if not shares.is_empty() else "0%"
	for id: int in _rows.keys():
		if not there.has(id):
			var box: Control = (_rows[id] as Dictionary)["box"]
			_towns.remove_child(box)
			box.queue_free()
			_rows.erase(id)


func _town_row(id: int) -> Dictionary:
	var icon := Ui.img(null, 32)
	var name := Ui.label("")
	name.custom_minimum_size.x = 104
	Ui.clip(name)
	var bar := ShareBar.new()
	var note := Ui.label("", "Muted")
	note.custom_minimum_size.x = 34
	note.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	var box := Ui.box("CardPanel", Ui.hbox(8, [icon, name, bar, note]))
	Ui.tip(box, _town_tip.bind(id))
	return {"box": box, "icon": icon, "name": name, "bar": bar, "note": note}


## Who believes what, and where they hear it.
func _town_tip(id: int) -> String:
	for t: Dictionary in Creed.own()["towns"]:
		if int(t["town"]) != id:
			continue
		var keeps: Variant = t["keeps"]
		var out := "%s\n%s" % [Ui.plain(Life.town_name(id)), Say.t("Keeps: {faith}", {faith = Db.label("faiths", str(keeps))}) if keeps != null else Say.t("Keeps no faith in particular")]
		var lines: Array[String] = []
		for s: Dictionary in t["shares"]:
			lines.append("[i faith/%s] %d%%  %s" % [s["faith"], int(s["share"]), Db.label("faiths", str(s["faith"]))])
		if not lines.is_empty():
			out += "\n---\n" + "\n".join(lines)
		var voices: Array[String] = []
		for v: Dictionary in t["voices"]:
			voices.append("[i faith/%s] %s" % [v["faith"], Ui.trim(float(v["voice"]))])
		# translators: instead of a list of faiths
		out += "\n---\n" + Say.t("Heard here: {faiths}", {faiths = "  ".join(voices) if not voices.is_empty() else Say.t("nothing at all")})
		return out + "\n" + Ui.colored(Say.t("Shrines, temples, neighbours, traders and pilgrims make a faith heard. People drift towards what they hear most."), Ui.MUTED)
	return Life.town_name(id)


func _refresh_world(creeds: Array) -> void:
	var key := str(creeds.map(func(c: Dictionary) -> Array: return [c["faith"], c["tenets"], c["founder"], c["keeper"], c["cradle"]]))
	if key != _world_key:
		_world_key = key
		_counts.clear()
		HudWin.clear(_world)
		for c: Dictionary in creeds:
			_world.add_child(_creed(c))
		var left := Db.list("faiths").size() - creeds.size()
		if left > 0:
			_world.add_child(Ui.para(Say.n(left, "{n} is still to be founded. Each one that has been makes the next a little harder.", "{n} are still to be founded. Each one that has been makes the next a little harder.")))
	for c: Dictionary in creeds:
		var l: Rich = _counts[c["faith"]]
		l.set_rich("[i town] %d   [i population] %s" % [int(c["towns"]), Ui.num(float(c["followers"]))])


func _creed(c: Dictionary) -> Control:
	var id := str(c["faith"])
	var mine: bool = int(c["founder"]) == Game.my_civ()
	var count := Rich.new()
	_counts[id] = count
	var name := Ui.para(Db.label("faiths", id), "")
	name.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var by := Ui.label(Say.c("a faith", "Ours") if mine else Creed.who(_hud, c["founder"]), "Good" if mine else "Muted")
	Ui.clip(by)
	by.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var icons := Ui.hbox(2)
	for t: String in c["tenets"]:
		var icon := Ui.img(Ui.icon("tenet/" + t), 16)
		icons.add_child(icon)
	# Large letters need the whole width for the name.
	var large := Settings.num("text_size") > 1.3
	var v := Ui.vbox(0)
	if large:
		v.add_child(name)
		v.add_child(icons)
	else:
		v.add_child(Ui.hbox(6, [name, icons]))
	v.add_child(Ui.hbox(6, [by, count]))
	v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var chip := ColorRect.new()
	chip.color = Creed.color(id)
	chip.custom_minimum_size = Vector2(6, 0)
	chip.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var box := Ui.box("CardOnPanel" if mine else "CardPanel", Ui.hbox(8, [chip, Ui.img(Ui.icon("faith/" + id), 32), v]))
	Ui.tip(box, func() -> String:
		var now := Creed.of(id)
		return Creed.tip(_hud, id) + ("" if now.is_empty() else "\n---\n" + Say.t("Kept by towns: {towns}, and by people: {people}", {towns = int(now["towns"]), people = Ui.num(float(now["followers"]))})))
	return box


func _stance_tip(s: Dictionary) -> String:
	return "%s\n%s\n---\n%s" % [s["name"], Ui.colored(str(s["desc"]), Ui.MUTED), "\n".join(s["rules"] as Array)]


func _pick_stance(id: String) -> void:
	Game.command("set_faith_stance", {"stance": id})
	# Shows what is, not what was clicked. The server may refuse.
	_stance.select(str(Creed.own().get("stance", id)))
