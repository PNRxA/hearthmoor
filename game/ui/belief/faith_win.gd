class_name FaithWin
extends Win
## Founding a faith: a name, and two things it asks of people.

var _faiths: Dictionary = {}
var _tenets: Dictionary = {}
var _faith := ""
var _picked: Array[String] = []
var _sum: Rich
var _go: Button


func _init() -> void:
	super("Something to Believe In", Vector2(960, 600))


func build() -> void:
	var low := Ui.screen().y < 560.0
	var names := Ui.vbox(4)
	for f: Dictionary in Db.list("faiths"):
		names.add_child(_faith_card(f, low))
	var left := Ui.vbox(6, [Ui.label("What is it called?", "Head"), Ui.scroll(names)])
	left.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	left.size_flags_stretch_ratio = 0.72
	var grid := GridContainer.new()
	grid.columns = 2
	grid.add_theme_constant_override("h_separation", 6)
	grid.add_theme_constant_override("v_separation", 6)
	for t: Dictionary in Db.list("tenets"):
		grid.add_child(_tenet_card(t))
	var right := Ui.vbox(6, [Ui.label("What does it ask? Pick two", "Head"), Ui.scroll(grid)])
	right.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var cols := Ui.hbox(14, [left, right])
	cols.size_flags_vertical = Control.SIZE_EXPAND_FILL
	body.add_child(cols)
	_sum = Rich.new().wrap()
	_sum.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	_go = Ui.button("", "", _begin, "PrimaryButton")
	body.add_child(Ui.hbox(14, [_sum, _go]))
	Game.own_updated.connect(refresh)
	refresh()


func _faith_card(f: Dictionary, low: bool) -> Button:
	var id := str(f["id"])
	var b := Ui.button("", "", func() -> void:
		_faith = id
		refresh(), "CardButton")
	b.toggle_mode = true
	b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var note := Ui.para("\"%s\"" % f["saying"])
	var v := Ui.vbox(0, [Ui.label(str(f["name"])), note])
	v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	v.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var h := Ui.hbox(8, [Ui.img(Ui.icon("faith/" + id), 32), v])
	h.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 6 if low else 8)
	b.add_child(h)
	TownsPage._grow(b, h)
	Ui.tip(b, "%s\n%s" % [f["name"], Ui.colored(str(f["desc"]), Ui.MUTED)])
	_faiths[id] = {"button": b, "note": note, "saying": "\"%s\"" % f["saying"]}
	return b


func _tenet_card(t: Dictionary) -> Button:
	var id := str(t["id"])
	var b := Ui.button("", "", _pick.bind(id), "CardButton")
	b.toggle_mode = true
	b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	b.size_flags_vertical = Control.SIZE_FILL
	var does := Rich.new().wrap()
	does.set_rich(Creed.does(t))
	var v := Ui.vbox(0, [Ui.label(str(t["name"])), does])
	v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var icon := Ui.img(Ui.icon("tenet/" + id), 32)
	icon.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	var h := Ui.hbox(8, [icon, v])
	h.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 8)
	b.add_child(h)
	TownsPage._grow(b, h)
	Ui.tip(b, Creed.tenet_tip(t))
	_tenets[id] = b
	return b


## A third choice takes the place of the first.
func _pick(id: String) -> void:
	if _picked.has(id):
		_picked.erase(id)
	else:
		_picked.append(id)
		if _picked.size() > 2:
			_picked.pop_front()
	refresh()


func refresh() -> void:
	var f := Creed.own()
	if f.is_empty():
		return
	if f["founded"] != null:
		close.call_deferred()
		return
	for id: String in _faiths:
		var card: Dictionary = _faiths[id]
		var taken := Creed.of(id)
		var b: Button = card["button"]
		if not taken.is_empty() and _faith == id:
			_faith = ""
		b.disabled = not taken.is_empty()
		b.modulate.a = 0.6 if b.disabled else 1.0
		b.set_pressed_no_signal(id == _faith)
		(card["note"] as Label).text = "Already sung elsewhere" if b.disabled else str(card["saying"])
	for id: String in _tenets:
		(_tenets[id] as Button).set_pressed_no_signal(_picked.has(id))
	var fee := int(f["fee"])
	_go.text = "Found it for %d gold" % fee
	var why := str(f["refusal"])
	_go.disabled = _faith.is_empty() or _picked.size() < 2 or not Creed.can_found()
	if not why.is_empty():
		_sum.set_rich(Ui.colored(why, Ui.INK_BAD))
	elif _faith.is_empty() or _picked.size() < 2:
		_sum.set_rich("Towns that keep it live by both. Realms that share a faith warm to each other, and nobody is ever made to join.")
	else:
		_sum.set_rich("[i faith/%s] %s, with [i tenet/%s] %s and [i tenet/%s] %s." % [_faith, Db.label("faiths", _faith),
			_picked[0], Db.label("tenets", _picked[0]), _picked[1], Db.label("tenets", _picked[1])])


func _begin() -> void:
	Game.command("found_faith", {"faith": _faith, "tenets": _picked})
	_go.disabled = true
