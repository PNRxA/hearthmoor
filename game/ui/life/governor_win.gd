class_name GovernorWin
extends Win
## Three people who would like to govern a town.

var _cards: HBoxContainer
var _left: Meter
var _note: Label
var _key := ""
var _hire: Array[Button] = []
static var _longest := 0.0


func _init() -> void:
	super(Say.t("Three at the Gate"), Vector2(900, 540))


func build() -> void:
	var intro := Ui.para(Say.t("Each would like to run a town for you. Whoever you choose brings their good side and their other side. The rest will find work elsewhere."))
	intro.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_cards = Ui.hbox(10)
	_cards.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_left = Meter.new(16, "gold")
	_note = Ui.para("", "Bad")
	_note.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	# On a low screen the faces matter more than the introduction.
	intro.visible = Ui.screen().y >= 560.0
	for c: Control in [intro, _cards, _note, _left]:
		body.add_child(c)
	Game.own_updated.connect(refresh)
	refresh()


func refresh() -> void:
	var l := Life.own()
	var all: Array = l.get("candidates", [])
	if all.is_empty():
		if _built and not _key.is_empty():
			_key = ""
			close.call_deferred()
		return
	var left := float(l["candidates_ticks"])
	_longest = maxf(_longest, left)
	_left.set_value(left / _longest)
	_left.caption = Say.t("They will wait another {time}", {time = Ui.ticks(left)})
	var full := (l["governors"] as Array).size() >= int(l["seats"])
	_note.visible = full
	_note.text = Say.t("Every chair is taken. Found another town, or say goodbye to somebody in the Realm window.")
	var fee := int(l["fee"])
	for b in _hire:
		b.disabled = full or not Game.can_afford({"gold": fee})
	# The same three keep their cards, whatever happens to the treasury.
	var key := "%s|%d" % [all.map(func(g: Dictionary) -> String: return str(g["name"])), fee]
	if key == _key:
		return
	if _key.is_empty():
		_longest = left
	_key = key
	HudWin.clear(_cards)
	_hire.clear()
	for g: Dictionary in all:
		_cards.add_child(_card(g, fee, full))


func _card(g: Dictionary, fee: int, full: bool) -> Control:
	var trait_id := str(g["trait"])
	var about := Db.entry("governor_traits", trait_id)
	var name := Ui.label(str(g["name"]), "Head")
	name.clip_text = true
	name.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	var kind := Ui.hbox(6, [Ui.img(Ui.icon("trait/" + trait_id), 16), Ui.label(str(about["name"]), "Gold"), Life.studs(int(g["level"]), 5)])
	kind.alignment = BoxContainer.ALIGNMENT_CENTER
	var face := Life.portrait(int(g["face"]), 96.0 if Ui.screen().y >= 560.0 else 48.0)
	face.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	var desc := Ui.para(str(about["desc"]), "")
	desc.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	var quirk := Ui.para(str(g["quirk"]))
	quirk.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	var does := Rich.new().wrap()
	does.set_rich("[center]%s[/center]" % Life.reach(g))
	var hire := Ui.button(Say.t("Take on for {n}", {n = int(fee)}), "resource/gold", func() -> void:
		Game.command("hire_governor", {"choice": int(g["id"])})
		close())
	hire.disabled = full or not Game.can_afford({"gold": fee})
	hire.add_theme_constant_override("icon_max_width", 16)
	_hire.append(hire)
	var v := Ui.vbox(5, [name, kind, face, desc, quirk, Ui.spacer(), does, hire])
	var box := Ui.box("CardPanel", v)
	box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	box.size_flags_stretch_ratio = 1.0
	box.custom_minimum_size.x = 100
	return box
