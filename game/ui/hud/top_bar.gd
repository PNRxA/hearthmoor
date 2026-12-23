class_name TopBar
extends PanelContainer
## Resources, people and the calendar across the top of the screen.

const PRIMARY: Array[String] = ["gold", "food", "wood", "stone"]
const HEIGHT := 56.0

var _hud: Hud
var _chips: Dictionary = {}
var _seen: Dictionary = {}
var _goods: GridContainer
var _more: Chip
var _hidden_goods: Array[String] = []
var _people: Chip
var _happy: Chip
var _health: Chip
var _calendar: Calendar
var _crest: Crest
var _row: HBoxContainer


func _init(hud: Hud) -> void:
	_hud = hud


func _ready() -> void:
	add_theme_stylebox_override("panel", ThemeBuilder._pad(Ui.panel("dark"), 8, 7, 8, 8))
	set_anchors_and_offsets_preset(Control.PRESET_TOP_WIDE)
	_row = Ui.hbox(4)
	add_child(_row)
	_crest = Crest.new(32)
	_crest.mouse_filter = Control.MOUSE_FILTER_PASS
	_crest.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	_crest.gui_input.connect(func(e: InputEvent) -> void:
		if e is InputEventMouseButton and (e as InputEventMouseButton).pressed:
			_hud.toggle_panel("realm"))
	Pad.clickable(_crest, func() -> void: _hud.toggle_panel("realm"))
	Ui.tip(_crest, _crest_tip)
	_row.add_child(_crest)
	for r in PRIMARY:
		var c := _chip("resource/" + r, Tips.resource.bind(r), false, "market")
		_chips[r] = c
		_row.add_child(c)
	_goods = GridContainer.new()
	_goods.add_theme_constant_override("h_separation", 2)
	_goods.add_theme_constant_override("v_separation", 0)
	_goods.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_row.add_child(_goods)
	for d: Dictionary in Db.list("resources"):
		var id := str(d["id"])
		if not PRIMARY.has(id):
			var c := _chip("resource/" + id, Tips.resource.bind(id), true, "market")
			c.visible = false
			_chips[id] = c
			_goods.add_child(c)
	_more = _chip("storage", _more_tip, true, "market")
	_more.visible = false
	_row.add_child(_more)
	_row.add_child(Ui.spacer())
	_people = _chip("population", _people_tip, false, "realm")
	_happy = _chip("happy", _happy_tip, false, "realm")
	_health = _chip("health", _health_tip, false, "realm")
	for c: Chip in [_people, _happy, _health]:
		_row.add_child(c)
	_calendar = Calendar.new(_hud)
	_row.add_child(_calendar)
	Game.own_updated.connect(refresh)
	Game.civs_updated.connect(_refresh_crest)
	Ui.scale_changed.connect(_fit_goods)
	refresh()
	_refresh_crest()
	_fit_goods()


func _chip(icon_id: String, tip: Callable, small: bool, panel: String) -> Chip:
	var c := Chip.new(icon_id, small)
	c.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	c.clicked.connect(func() -> void: _hud.toggle_panel(panel))
	Ui.tip(c, tip)
	return c


func refresh() -> void:
	var own := Db.own()
	if own.is_empty():
		return
	var stock: Dictionary = own["stock"]
	var rates: Dictionary = own["rates"]
	var cap := maxf(1.0, float(own["storage"]))
	var changed := false
	for r: String in stock:
		var chip: Chip = _chips.get(r)
		if chip == null:
			continue
		var v := float(stock[r])
		var rate := float(rates.get(r, 0.0))
		var icon_id := "resource/" + r
		if not chip.small:
			var low := v < 1.0 or (rate < 0.0 and v / -rate < 2.0)
			var rate_color := Ui.GOOD if rate > 0.04 else (Ui.BAD if rate < -0.04 else Ui.MUTED)
			chip.set_data(icon_id, Ui.num(v), Ui.signed(rate), Ui.BAD if low else Ui.CREAM, rate_color, -1.0 if r == "gold" else v / cap)
			continue
		if not _seen.has(r) and (v > 0.5 or absf(rate) > 0.04):
			_seen[r] = true
			changed = true
		var c := Ui.AMBER if v >= cap - 0.5 else (Ui.BAD if rate < -0.04 else Ui.CREAM)
		chip.set_data(icon_id, Ui.num(v), "", c)
	if changed:
		_fit_goods()
	var pop := int(own["population"])
	var homes := int(own["housing"])
	var growth := float(own["growth"])
	_people.set_data("population", str(pop), "/ %d" % homes, Ui.AMBER if pop >= homes else Ui.CREAM,
		Ui.BAD if growth < 0.0 else Ui.MUTED, float(pop) / maxf(1.0, homes))
	var h := float(own["happiness"])
	_happy.set_data(mood_icon(h), "%d%%" % roundi(h), mood_word(h), level_color(h), Ui.MUTED)
	var f := float(own["health"])
	# translators: how healthy people are, between well and ill
	_health.set_data("health", "%d%%" % roundi(f), Say.t("Healthy") if f >= 60.0 else (Say.t("Fair") if f >= 40.0 else Say.t("Sickly")), level_color(f), Ui.MUTED)


static func mood_icon(h: float) -> String:
	return "happy" if h >= 60.0 else ("neutral" if h >= 40.0 else ("unhappy" if h >= 20.0 else "angry"))


static func mood_word(h: float) -> String:
	# translators: how happy people are
	return Say.t("Joyful") if h >= 80.0 else (Say.t("Content") if h >= 60.0 else (Say.t("Uneasy") if h >= 40.0 else (Say.t("Unhappy") if h >= 20.0 else Say.t("Furious"))))


static func level_color(v: float) -> Color:
	return Ui.GOOD if v >= 60.0 else (Ui.AMBER if v >= 40.0 else Ui.BAD)


## Shows as many lesser goods as fit in two rows and folds the rest into one chip.
func _fit_goods() -> void:
	var ids: Array[String] = []
	for r: String in _seen:
		ids.append(r)
	var order := Db.list("resources").map(func(d: Dictionary) -> String: return str(d["id"]))
	ids.sort_custom(func(a: String, b: String) -> bool: return order.find(a) < order.find(b))
	var tight := Ui.screen().x < 1000.0
	_calendar.set_compact(tight)
	_crest.visible = not tight
	var used := 0.0
	for c: Control in _row.get_children():
		if c != _goods and c != _more and c.visible:
			used += c.get_combined_minimum_size().x + 4.0
	var free := Ui.screen().x - 24.0 - used
	var columns := clampi(int((free - 8.0) / 60.0), 0, 6)
	if ids.size() > columns * 2 and columns > 0:
		columns = clampi(int((free - 8.0 - 52.0) / 60.0), 0, 6)
	_hidden_goods.clear()
	for i in ids.size():
		var fits := i < columns * 2
		(_chips[ids[i]] as Control).visible = fits
		if not fits:
			_hidden_goods.append(ids[i])
	_goods.columns = maxi(1, mini(columns, ceili(mini(ids.size(), columns * 2) / 2.0)))
	_goods.visible = columns > 0 and not ids.is_empty()
	_more.visible = not _hidden_goods.is_empty()
	_more.set_data("storage", "+%d" % _hidden_goods.size())


func _more_tip() -> String:
	var own := Db.own()
	var lines: Array[String] = [Say.t("Other goods")]
	for r in _hidden_goods:
		lines.append("[i resource/%s] %s  %s  %s" % [r, Db.label("resources", r), Ui.num(float((own["stock"] as Dictionary)[r])),
			Ui.delta(float((own["rates"] as Dictionary)[r]))])
	return "\n".join(lines)


func _refresh_crest() -> void:
	var me := _hud.civ(Game.my_civ())
	if not me.is_empty():
		_crest.set_civ(str(me["culture"]), int(me["color"]))


func _crest_tip() -> String:
	var me := _hud.civ(Game.my_civ())
	return "" if me.is_empty() else "%s\n%s\n%s" % [Ui.plain(str(me["name"])), Say.many([Db.label("cultures", str(me["culture"])),
		Db.label("ages", str(me["age"]))]), Ui.colored(Ui.keyed(Say.t("Open the realm ({panel_realm})")), Ui.MUTED)]


func _people_tip() -> String:
	var own := Db.own()
	var idle := int(own["population"]) - int(own["employed"]) - int(own["builders"])
	var t := Say.t("Population\nPeople: {people}, beds: {beds}\n{growth} per minute", {people = int(own["population"]), beds = int(own["housing"]), growth = Ui.delta(float(own["growth"]))})
	t += "\n---\n[i workers] %s\n[i builders] %s\n[i housing] %s" % [Say.t("Jobs filled: {n} of {jobs}", {n = int(own["employed"]), jobs = int(own["jobs"])}), Say.n(int(own["builders"]), "{n} builder", "{n} builders"), Say.t("Free hands: {n}", {n = maxi(0, idle)})]
	if int(own["population"]) >= int(own["housing"]):
		t += "\n---\n" + Ui.colored(Say.t("Homes are full. Build houses or improve the ones you have."), Ui.AMBER)
	return t


func _happy_tip() -> String:
	return "%s\n%s\n---\n%s" % [Say.t("Happiness: {n}%", {n = roundi(float(Db.own()["happiness"]))}), Ui.colored(Say.t("Happy people work harder and newcomers arrive faster."), Ui.MUTED), Tips.factors(Db.own()["happiness_factors"] as Array)]


func _health_tip() -> String:
	return "%s\n%s\n---\n%s" % [Say.t("Health: {n}%", {n = roundi(float(Db.own()["health"]))}), Ui.colored(Say.t("Healthy towns grow faster and shrug off sickness."), Ui.MUTED), Tips.factors(Db.own()["health_factors"] as Array)]
