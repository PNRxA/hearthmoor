class_name ScrambleWin
extends Win
## Makes the whole map anew by chance, to go on from there.

var _land := Segments.new()
var _seed: LineEdit


func _init() -> void:
	super(Say.t("Make the land anew"), Vector2(520, 290))


func build() -> void:
	var map: Dictionary = Workshop.map_state()
	if mini(int(map["w"]), int(map["h"])) < NewMapWin.BY_CHANCE:
		body.add_child(Ui.para(Say.t("This map is too small for that. The game can only make land by chance that is at least 128 tiles wide and high.")))
		body.add_child(Ui.spacer())
		var back := Ui.button(Say.t("Back"), "", close, "PrimaryButton")
		back.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
		body.add_child(back)
		return
	body.add_child(Ui.para(Say.t("Everything on the map makes way for a new land, with woods, deposits, starting places and sites. You can undo it.")))
	for d: Dictionary in Db.list("maps"):
		_land.add(str(d["id"]), "", "map/" + str(d["id"]), "%s\n%s" % [d["name"], d["desc"]]).size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_land.select("continent")
	body.add_child(Form.row(Say.c("what kind of land a world has", "Land"), _land))
	_seed = Form.line(str(randi() % 1000000), Say.t("Random"), 18)
	var dice := Ui.button("", "rotate", func() -> void: _seed.text = str(randi() % 1000000), "IconButton")
	Ui.tip(dice, Say.t("Roll a seed\nThe same seed always grows the same land."))
	_seed.accessibility_name = Say.t("Seed")
	body.add_child(Form.row(Say.t("Seed"), Ui.hbox(4, [_seed, dice])))
	body.add_child(Ui.spacer())
	var go := Ui.button(Say.t("Make it"), "", func() -> void:
		var text := _seed.text.strip_edges()
		Workshop.scramble(randi() if text.is_empty() else (text.to_int() if text.is_valid_int() else absi(text.hash())), _land.selected)
		close(), "PrimaryButton")
	go.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	body.add_child(go)
