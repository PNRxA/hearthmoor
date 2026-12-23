class_name FolkPage
extends VBoxContainer
## The people a realm talks about: its notables, those the ruler follows, who is speaking to whom, and who is missed.

var _hud: Hud
var _count: Label
var _famous: VBoxContainer
var _pins: VBoxContainer
var _bonds: VBoxContainer
var _stones: VBoxContainer
var _key := ""


func _init(hud: Hud) -> void:
	_hud = hud
	size_flags_vertical = Control.SIZE_EXPAND_FILL
	add_theme_constant_override("separation", 8)
	_count = Ui.para("")
	add_child(_count)
	_famous = Ui.vbox(6)
	_pins = Ui.vbox(6)
	_bonds = Ui.vbox(4)
	_stones = Ui.vbox(6)
	var left := Ui.vbox(6, [Ui.label("The talk of the town", "Head"), Ui.scroll(_famous)])
	left.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	left.size_flags_stretch_ratio = 1.25
	var right := Ui.vbox(6, [Ui.label("Lives you follow", "Head"), _pins, Ui.label("Who is speaking to whom", "Head"), _bonds,
		Ui.label("In stone", "Head"), _stones])
	var cols := Ui.hbox(16, [left, Ui.scroll(right)])
	cols.size_flags_vertical = Control.SIZE_EXPAND_FILL
	add_child(cols)
	Game.folk_updated.connect(refresh)


func refresh() -> void:
	var f := Folk.own()
	var key := str([f["notables"], f["pins"], f["bonds"], f["stones"], f["children"], f["elders"], f["couples"], f["away"]])
	if key == _key:
		return
	_key = key
	_count.text = "%s, %s, %s, and %d away with the squads. Everyone here has a birthday every season, which makes for a good deal of cake." % [
		_some(f["children"], "1 child", "%d children"), _some(f["elders"], "1 elder", "%d elders"), _some(f["couples"], "1 couple", "%d couples"),
		int(f["away"])]
	HudWin.clear(_famous)
	for n: Dictionary in f["notables"]:
		_famous.add_child(_card(n))
	if (f["notables"] as Array).is_empty():
		_famous.add_child(Ui.para("Nobody has made a name yet. Give them time, tools and something to find."))
	HudWin.clear(_pins)
	for n: Dictionary in f["pins"]:
		_pins.add_child(_card(n))
	if (f["pins"] as Array).is_empty():
		_pins.add_child(Ui.para("Nobody yet. <<Click|Pick>> anyone in the street and choose Follow to hear how they get on.".replace("<<Click|Pick>>", Ui.keyed("<<Click|Pick>>"))))
	HudWin.clear(_bonds)
	for b: Dictionary in f["bonds"]:
		var line := Rich.new().wrap()
		line.set_rich(Folk.bond_line(b))
		_bonds.add_child(line)
	if (f["bonds"] as Array).is_empty():
		_bonds.add_child(Ui.para("Everybody, so far. It cannot last."))
	HudWin.clear(_stones)
	for s: Dictionary in f["stones"]:
		if bool(s["ours"]):
			_stones.add_child(_stone(s))
	if _stones.get_child_count() == 0:
		_stones.add_child(Ui.para("No graves and no statues. Everyone worth remembering is still here to be asked."))


static func _some(n: int, one: String, many: String) -> String:
	return one if n == 1 else many % n


func _card(n: Dictionary) -> Control:
	var b := Ui.button("", "", func() -> void:
		Folk.show(_hud, int(n["id"]))
		Folk.fly_to(_hud, n), "CardButton")
	b.accessibility_name = str(n["name"])
	b.set_meta("nav_id", "person %d" % int(n["id"]))
	var titles := ", ".join((n["fame"] as Array).map(func(f: String) -> String: return Db.label("fame", f)))
	var name := Ui.label("%s, %d" % [n["name"], int(n["age"])], "Head")
	name.clip_text = true
	var words := Ui.vbox(0, [name])
	if not titles.is_empty():
		words.add_child(Ui.para(titles, "Amber"))
	words.add_child(Ui.para(str(n["latest"])))
	words.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	words.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var row := Ui.hbox(10, [Folk.portrait(int(n["face"]), 64.0), words])
	row.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 10)
	b.add_child(row)
	# As high as what is written on it, whatever the width.
	var grow := func() -> void: b.custom_minimum_size.y = maxf(92.0, row.get_combined_minimum_size().y + 22.0)
	row.minimum_size_changed.connect(grow)
	grow.call_deferred()
	var tip := "%s\n%s" % [n["name"], Folk.fame_tips(n)]
	if not titles.is_empty():
		Ui.tip(b, tip)
	return b


func _stone(s: Dictionary) -> Control:
	var words := Ui.vbox(0, [Ui.para("%s, %d" % [s["name"], int(s["age"])], ""), Ui.para("\"%s\"" % s["words"])])
	words.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var go := Ui.button("", "search", func() -> void:
		_hud.close_panels()
		_hud.view.focus_tile(s["at"] as Vector2i), "SmallButton")
	go.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	Ui.tip(go, "Visit")
	return Ui.hbox(8, [Ui.img(Ui.icon("statue" if bool(s["statue"]) else "tomb"), 32), words, go])
