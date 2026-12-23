class_name NewMapWin
extends Win
## How a new map begins: bare, or like a world that the game makes by chance.

## The game makes no land by chance that is smaller.
const BY_CHANCE := 128
const SIDES: Array[int] = [64, 96, 128, 160, 192, 224, 256, 320, 384, 448, 512]

var _done: Callable
var _name: LineEdit
var _seed: LineEdit
var _land := Segments.new()
var _wide: Stepper
var _high: Stepper
var _w := 192
var _h := 192
var _note: Label


func _init(done: Callable) -> void:
	super(Say.t("New map"), Vector2(560, 400))
	_done = done


func build() -> void:
	var v := Ui.vbox(8)
	_name = Form.line("", Say.t("New map"), 40)
	v.add_child(Form.row(Say.t("Name"), _name))
	_wide = Stepper.new(76)
	_wide.stepped.connect(func(dir: int) -> void:
		_w = maxi(_least(), _next(_w, dir))
		_refresh())
	_high = Stepper.new(76)
	_high.stepped.connect(func(dir: int) -> void:
		_h = maxi(_least(), _next(_h, dir))
		_refresh())
	v.add_child(Form.row(Say.t("Width"), _wide))
	v.add_child(Form.row(Say.t("Height"), _high))
	_land.add("", "", "terrain/grass", Say.t("Bare\nGrassland with the sea around it.")).size_flags_horizontal = Control.SIZE_EXPAND_FILL
	for d: Dictionary in Db.list("maps"):
		_land.add(str(d["id"]), "", "map/" + str(d["id"]), "%s\n%s\n%s" % [d["name"], d["desc"], Say.t("Woods, deposits, camps and sites are put down for you.")]).size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_land.picked.connect(func(_id: String) -> void:
		_w = maxi(_least(), _w)
		_h = maxi(_least(), _h)
		_refresh())
	_land.select("continent")
	v.add_child(Form.row(Say.t("Begin with"), _land))
	_seed = Form.line("", Say.t("Random"), 18)
	_seed.accessibility_name = Say.t("Seed")
	var dice := Ui.button("", "rotate", func() -> void: _seed.text = str(randi() % 1000000), "IconButton")
	Ui.tip(dice, Say.t("Roll a seed\nThe same seed always grows the same land."))
	v.add_child(Form.row(Say.t("Seed"), Ui.hbox(4, [_seed, dice])))
	_note = Ui.para("")
	v.add_child(_note)
	body.add_child(Ui.scroll(v))
	var go := Ui.button(Say.t("Begin"), "", _start, "PrimaryButton")
	go.set_meta("nav_after", true)
	go.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	body.add_child(go)
	_refresh()


static func _next(side: int, dir: int) -> int:
	return SIDES[clampi(SIDES.find(side) + dir, 0, SIDES.size() - 1)]


func _least() -> int:
	return SIDES[0] if _land.selected.is_empty() else BY_CHANCE


func _refresh() -> void:
	_wide.set_text(str(_w))
	_high.set_text(str(_h))
	for s: Array in [[_wide, _w], [_high, _h]]:
		(s[0] as Stepper).minus.disabled = int(s[1]) == _least()
		(s[0] as Stepper).plus.disabled = int(s[1]) == SIDES[-1]
	_seed.editable = not _land.selected.is_empty()
	var tiles := _w * _h
	if tiles <= 128 * 128:
		_note.text = Say.t("A small world for two to four realms.") if _least() == SIDES[0] else Say.t("A small world for two to four realms. Only bare maps can be smaller than 128 tiles.")
	elif tiles <= 256 * 256:
		_note.text = Say.t("Room for about six realms.")
	else:
		_note.text = Say.t("A large world for eight realms and more. It takes longer to cross, and more of your computer.")


func _start() -> void:
	var text := _seed.text.strip_edges()
	var number := randi() if text.is_empty() else (text.to_int() if text.is_valid_int() else absi(text.hash()))
	Workshop.new_map({"w": _w, "h": _h, "seed": number, "kind": _land.selected, "name": _name.text.strip_edges(), "author": Settings.text("name")})
	_done.call()
