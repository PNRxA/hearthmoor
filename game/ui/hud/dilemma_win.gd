class_name DilemmaWin
extends Win
## A choice put to the ruler, with a picture. The world keeps turning behind it.

var id := ""
var _left: Meter
var _stacked := false
## The most time seen for the current dilemma, so that reopening it does not refill the bar.
static var _longest := 0.0
static var _longest_id := ""


func _init(dilemma_id: String) -> void:
	id = dilemma_id
	super(Db.label("dilemmas", dilemma_id), Vector2(640, 470))


## Between the side columns where there is room, so that neither is half covered.
func area() -> Rect2:
	var s := Ui.screen()
	if s.x < 1270.0:
		return super()
	var left := SelectionPanel.WIDTH + Hud.EDGE * 2.0
	return Rect2(left, 18, s.x - left - Notices.WIDTH - Hud.EDGE * 2.0, s.y - 26 - HintBar.room())


func build() -> void:
	var d := Db.entry("dilemmas", id)
	var pic := TextureRect.new()
	pic.texture = Ui.sprite("ui", "dilemma/" + id)
	pic.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	pic.stretch_mode = TextureRect.STRETCH_SCALE
	pic.custom_minimum_size = Vector2(192, 128)
	var frame := Ui.box("PageInsetPanel", pic)
	frame.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	var text := Ui.para(str(d.get("text", "")), "")
	var about := str(Life.own().get("about", ""))
	var who := Ui.label("Concerning %s" % about, "Amber")
	who.visible = not about.is_empty()
	text.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	text.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_left = Meter.new(16, "gold")
	var side := Ui.vbox(8, [who, text, _left])
	side.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	body.add_child(Ui.hbox(14, [frame, side]))
	var options := Ui.vbox(6)
	# Hints go below the labels as soon as one pair does not fit on a line.
	var head := ThemeBuilder.font(ThemeBuilder.FONT_HEADING)
	var plain := ThemeBuilder.font(ThemeBuilder.FONT_BODY)
	_stacked = (d.get("options", []) as Array).any(func(o: Dictionary) -> bool:
		return head.get_string_size(str(o["label"]), HORIZONTAL_ALIGNMENT_LEFT, -1, Ui.font_px(24)).x + plain.get_string_size(str(o["hint"]), HORIZONTAL_ALIGNMENT_LEFT, -1, Ui.font_px(16)).x > size.x - 135.0)
	var i := 0
	for o: Dictionary in d.get("options", []):
		options.add_child(_option(i, str(o["label"]), str(o["hint"])))
		i += 1
	body.add_child(options)
	preferred.y = 238.0 + i * 60.0
	fit()
	Game.own_updated.connect(refresh)
	refresh()


func _option(i: int, label: String, hint: String) -> Button:
	var b := Ui.button("", "", func() -> void:
		Game.command("answer_dilemma", {"dilemma": id, "option": i})
		close(), "CardButton")
	b.custom_minimum_size.y = Ui.em(54.0)
	var l := Ui.label(label, "Head")
	l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	l.clip_text = true
	var h: BoxContainer = Ui.vbox(-4, [l, Ui.label(hint, "Muted")]) if _stacked else Ui.hbox(10, [l, Ui.label(hint, "Muted")])
	h.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 12)
	for c: Control in h.get_children():
		c.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	if _stacked:
		h.alignment = BoxContainer.ALIGNMENT_CENTER
		h.offset_top = 2
	b.add_child(h)
	return b


func refresh() -> void:
	var d: Variant = Db.own().get("dilemma")
	if not d is Dictionary or str((d as Dictionary)["dilemma"]) != id:
		return
	var left := float((d as Dictionary)["ticks_left"])
	_longest = maxf(left, _longest) if _longest_id == id else left
	_longest_id = id
	_left.set_value(left / maxf(1.0, _longest))
	_left.caption = "%s to decide" % Ui.ticks(left)
