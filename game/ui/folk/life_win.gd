class_name LifeWin
extends Win
## A whole life on one page: everything that has happened to somebody, and everyone it happened with.

var _hud: Hud
var _p: Dictionary


func _init(hud: Hud, person: Dictionary) -> void:
	_hud = hud
	_p = person
	super(str(person["name"]), Vector2(780, 520))


func build() -> void:
	var d: Dictionary = _p["detail"]
	var nature := Db.entry("natures", str(d["nature"]))
	var face := Folk.portrait(int(_p["face"]), 192.0)
	face.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	var side := Ui.vbox(8, [face, Ui.para(Say.many([d["job"], Folk.aged(int(_p["age"]))]), ""),
		Ui.para(str(nature["desc"]))])
	side.custom_minimum_size.x = Ui.em(210.0)
	side.size_flags_horizontal = Control.SIZE_FILL
	for f: String in d["fame"]:
		var row := Ui.hbox(6, [Ui.img(Ui.icon("fame/" + f), 32), Ui.para(Db.label("fame", f), "")])
		Ui.tip(row, Folk.fame_tip(f, f in d.get("helps", d["fame"])))
		side.add_child(row)
	var tale := Ui.vbox(6)
	for t: Dictionary in d["tale"]:
		var date := Ui.label(Timeline.when(int(t["tick"])), "Muted")
		date.custom_minimum_size.x = Ui.em(140.0)
		date.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
		tale.add_child(Ui.hbox(8, [date, Ui.para(str(t["text"]), "")]))
	var kin := Ui.vbox(4)
	for k: Dictionary in d["kin"]:
		if str(k["tie"]) == "housemate":
			continue
		var who := Ui.button("", "", func() -> void:
			close()
			Folk.show(_hud, int(k["id"])), "CardButton")
		who.custom_minimum_size.y = Ui.em(44.0)
		who.accessibility_name = str(k["name"])
		var pic := Ui.img(Folk.head(int(k["face"])), 32)
		var row := Ui.hbox(8, [pic, Ui.label(str(k["name"])), Ui.spacer(), Ui.label(Say.many([Say.known(str(Folk.KIN[k["tie"]]), {}, "a relative, before their age"), int(k["age"])]), "Muted")])
		row.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 8)
		who.add_child(row)
		kin.add_child(who)
	var right := Ui.vbox(8, [Ui.label(Say.t("The story so far"), "Head"), tale])
	if kin.get_child_count() > 0:
		right.add_child(Ui.label(Say.t("Family"), "Head"))
		right.add_child(kin)
	for b: Dictionary in d["bonds"]:
		var line := Rich.new().wrap()
		line.set_rich(Folk.bond_line(b))
		right.add_child(line)
	var cols := Ui.hbox(16, [side, Ui.scroll(right)])
	cols.size_flags_vertical = Control.SIZE_EXPAND_FILL
	body.add_child(cols)
