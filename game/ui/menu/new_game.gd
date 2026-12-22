class_name NewGame
extends Win
## Everything needed to found a solo world, with sensible defaults already filled in.

const SIZES := {"small": 160, "medium": 256, "large": 384}

var _menu: MainMenu
var _ruler: LineEdit
var _world: LineEdit
var _seed: LineEdit
var _size: Segments
var _rivals: Stepper
var _rival_count := 5
var _raiders: CheckBox
var _open: CheckBox


func _init(menu: MainMenu) -> void:
	super("New Solo Game", Vector2(780, 460))
	_menu = menu


func build() -> void:
	var cols := Ui.hbox(16)
	cols.size_flags_vertical = Control.SIZE_EXPAND_FILL
	var left := Ui.vbox(6)
	left.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	left.size_flags_stretch_ratio = 1.42
	left.add_child(Ui.label("Choose your people", "Head"))
	var picker := CulturePicker.new()
	picker.size_flags_vertical = Control.SIZE_EXPAND_FILL
	left.add_child(picker)
	cols.add_child(left)
	var right := Ui.vbox(8)
	right.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	right.add_child(Ui.label("Shape the world", "Head"))
	_ruler = Form.line(Settings.text("name"), "Your name", 24)
	right.add_child(Form.row("Ruler", _ruler))
	_world = Form.line(_world_name(), "World name", 32)
	right.add_child(Form.row("World", _world))
	_seed = Form.line("", "Random", 18)
	var dice := Ui.button("", "rotate", func() -> void: _seed.text = str(randi() % 1000000), "IconButton")
	Ui.tip(dice, "Roll a seed\nThe same seed always grows the same land.")
	right.add_child(Form.row("Seed", Ui.hbox(4, [_seed, dice])))
	_size = Segments.new()
	for id: String in SIZES:
		var b := _size.add(id, id.capitalize(), "", "%s\n%d by %d tiles" % [id.capitalize(), SIZES[id], SIZES[id]])
		b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_size.select("medium")
	right.add_child(Form.row("Map", _size))
	_rivals = Stepper.new(40)
	_rivals.stepped.connect(_set_rivals)
	_set_rivals(0)
	right.add_child(Form.row("Rivals", _rivals))
	_raiders = Form.check("Raiders roam the wilds", true)
	Ui.tip(_raiders, "Raiders\nBands from hidden camps test your walls now and then.")
	right.add_child(_raiders)
	_open = Form.check("Open to friends", false)
	Ui.tip(_open, "Open to friends\nOthers can drop in over your network while you play. You can share the address from the pause menu.")
	right.add_child(_open)
	cols.add_child(right)
	body.add_child(Ui.scroll(cols))
	var go := Ui.button("Found your realm", "", _start, "PrimaryButton")
	go.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	body.add_child(go)


func _set_rivals(dir: int) -> void:
	_rival_count = clampi(_rival_count + dir, 0, 10)
	_rivals.set_text(str(_rival_count))
	_rivals.minus.disabled = _rival_count == 0
	_rivals.plus.disabled = _rival_count == 10


func _world_name() -> String:
	var taken: Array[Dictionary] = Game.list_saves().map(func(s: Dictionary) -> String: return str(s["name"]))
	var names: Array = []
	for c: Dictionary in Db.list("cultures"):
		names.append_array(c["town_names"] as Array)
	names.shuffle()
	for n: Variant in names:
		if not taken.has(str(n)):
			return str(n)
	return "World %d" % (randi() % 1000)


func _start() -> void:
	var ruler := _ruler.text.strip_edges()
	if not ruler.is_empty():
		Settings.put("name", ruler)
	var world := _world.text.strip_edges()
	if world.is_empty():
		world = _world_name()
	var taken: Array[Dictionary] = Game.list_saves().any(func(s: Dictionary) -> bool: return str(s["name"]) == world)
	if taken:
		_world.grab_focus()
		_world.select_all()
		Ui.flash(_world, Color(1.6, 0.8, 0.8))
		Sound.play("ui_error")
		set_title("That name is taken")
		return
	var text := _seed.text.strip_edges()
	var number := randi() if text.is_empty() else (text.to_int() if text.is_valid_int() else absi(text.hash()))
	_menu.start_solo.emit(world, {
		"seed": number, "size": int(SIZES[_size.selected]), "ai_civs": _rival_count,
		"raiders": _raiders.button_pressed, "open": _open.button_pressed,
	})
