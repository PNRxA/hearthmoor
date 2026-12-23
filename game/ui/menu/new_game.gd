class_name NewGame
extends Win
## Everything needed to found a solo world, with sensible defaults already filled in.

const SIZES := {"small": 160, "medium": 256, "large": 384}
# translate "size of a world"
const SIZE_NAMES := {"small": "Small", "medium": "Medium", "large": "Large"}

var _menu: MainMenu
var _ruler: LineEdit
var _world: LineEdit
var _seed: LineEdit
var _size: Segments
var _rivals: Stepper
var _rival_count := 5
var _land := Segments.new()
var _rules := WorldRules.new()
var _extras := ExtrasPage.new()
var _open: CheckBox
var _online: OnlineChoice


func _init(menu: MainMenu) -> void:
	super(Say.t("New Solo Game"), Vector2(872, 500))
	_menu = menu


func build() -> void:
	# Side by side, or one below the other where large letters leave no room for that.
	var cols := BoxContainer.new()
	cols.vertical = Ui.screen().x < Ui.em(640.0)
	cols.add_theme_constant_override("separation", 16)
	cols.size_flags_vertical = Control.SIZE_EXPAND_FILL
	var left := Ui.vbox(6)
	left.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	left.size_flags_stretch_ratio = 1.42
	left.add_child(Ui.label(Say.t("Choose your people"), "Head"))
	var picker := CulturePicker.new()
	picker.size_flags_vertical = Control.SIZE_EXPAND_FILL
	left.add_child(picker)
	cols.add_child(left)
	var right := Ui.vbox(8)
	right.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var pages := Segments.new(4)
	pages.add("world", Say.t("World"), "", "", "TabButton")
	pages.add("rules", Say.t("Rules"), "", "", "TabButton")
	pages.add("extras", Say.t("Extras"), "", "", "TabButton")
	pages.select("world")
	right.add_child(pages)
	var world := Ui.vbox(8)
	right.add_child(world)
	_rules.visible = false
	right.add_child(_rules)
	_extras.visible = false
	right.add_child(_extras)
	pages.picked.connect(func(id: String) -> void:
		world.visible = id == "world"
		_rules.visible = id == "rules"
		_extras.visible = id == "extras"
		if id == "extras":
			_extras.fill())
	_ruler = Form.line(Settings.text("name"), Say.t("Your name"), 24)
	world.add_child(Form.row(Say.t("Ruler"), _ruler))
	_world = Form.line(_world_name(), Say.t("World name"), 32)
	world.add_child(Form.row(Say.t("World"), _world))
	_seed = Form.line("", Say.t("Random"), 18)
	_seed.accessibility_name = Say.t("Seed")
	var dice := Ui.button("", "rotate", func() -> void: _seed.text = str(randi() % 1000000), "IconButton")
	Ui.tip(dice, Say.t("Roll a seed\nThe same seed always grows the same land."))
	world.add_child(Form.row(Say.t("Seed"), Ui.hbox(4, [_seed, dice])))
	_size = Segments.new()
	for id: String in SIZES:
		var name := Say.known(str(SIZE_NAMES[id]), {}, "size of a world")
		var b := _size.add(id, name, "", name + "\n" + Say.t("{width} by {height} tiles", {width = int(SIZES[id]), height = int(SIZES[id])}))
		b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_size.select("medium")
	var size_row := Form.row(Say.t("Size"), _size)
	world.add_child(size_row)
	for d: Dictionary in Db.list("maps"):
		var b := _land.add(str(d["id"]), "", "map/" + str(d["id"]), "%s\n%s" % [d["name"], d["desc"]])
		b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_land.select("continent")
	var land_row := Form.row(Say.c("what kind of land a world has", "Land"), _land)
	world.add_child(land_row)
	# A map made by hand has both already.
	_extras.map_picked.connect(func(id: String) -> void:
		size_row.visible = id.is_empty()
		land_row.visible = id.is_empty())
	_rivals = Stepper.new(40)
	_rivals.stepped.connect(_set_rivals)
	_set_rivals(0)
	world.add_child(Form.row(Say.t("Rivals"), _rivals))
	_open = Form.check(Say.t("Open to friends"), false)
	Ui.tip(_open, Say.t("Open to friends\nOthers can drop in over your network while you play. You can share the address from the pause menu."))
	world.add_child(_open)
	_online = OnlineChoice.new()
	world.add_child(_online)
	cols.add_child(right)
	body.add_child(Ui.scroll(cols))
	var go := Ui.button(Say.t("Found your realm"), "", _start, "PrimaryButton")
	go.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	body.add_child(go)


func _set_rivals(dir: int) -> void:
	_rival_count = clampi(_rival_count + dir, 0, 10)
	_rivals.set_text(str(_rival_count))
	_rivals.minus.disabled = _rival_count == 0
	_rivals.plus.disabled = _rival_count == 10


func _world_name() -> String:
	var names: Array = []
	for c: Dictionary in Db.list("cultures"):
		names.append_array(c["town_names"] as Array)
	names.shuffle()
	for n: Variant in names:
		if not Game.save_exists(str(n)):
			return str(n)
	return Say.t("World {n}", {n = str(randi() % 1000)})


func _start() -> void:
	var ruler := _ruler.text.strip_edges()
	if not ruler.is_empty():
		Settings.put("name", ruler)
	var world := _world.text.strip_edges()
	if world.is_empty():
		world = _world_name()
	if Game.save_exists(world):
		_world.grab_focus()
		_world.select_all()
		Ui.flash(_world, Color(1.6, 0.8, 0.8))
		Sound.play("ui_error")
		set_title(Say.t("That name is taken"))
		return
	var trouble := _extras.trouble()
	if not trouble.is_empty():
		var note := NoticeWin.new(Say.t("These do not go together"), trouble, [[Say.t("Back"), Callable(), true]] as Array[Array])
		SubWin.put_over(self, note)
		return
	var text := _seed.text.strip_edges()
	var number := randi() if text.is_empty() else (text.to_int() if text.is_valid_int() else absi(text.hash()))
	_menu.start_solo.emit(world, {
		"new": true, "seed": number, "size": int(SIZES[_size.selected]), "ai_civs": _rival_count,
		"map": _land.selected, "open": _open.button_pressed, "online": _online.is_on(),
	}.merged(_rules.opts()).merged(_extras.opts()))
