class_name DilemmaWin
extends Win
## A choice put to the ruler, with a picture. The world keeps turning behind it.

## The frame, the ribbon and the edges of the page.
const FRAME := 82.0

var id := ""
var _left: Meter
var _page: VBoxContainer
## The label and the hint of each choice, side by side or one below the other.
var _rows: Array[BoxContainer] = []
## The most time seen for the current dilemma, so that reopening it does not refill the bar.
static var _longest := 0.0
static var _longest_id := ""


func _init(dilemma_id: String) -> void:
	id = dilemma_id
	super(Db.label("dilemmas", dilemma_id), Vector2(640, 470))
	# It cannot be taken back, so a button that was meant for the map never answers it, whoever opened this.
	Navigator.unasked(self)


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
	if pic.texture == null:
		# A story from a mod.
		pic.texture = Ui.sprite("ui", "dilemma/" + str(Game.look_alike(id)))
	pic.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	pic.stretch_mode = TextureRect.STRETCH_SCALE
	pic.custom_minimum_size = Vector2(192, 128)
	var frame := Ui.box("PageInsetPanel", pic)
	frame.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	var text := Ui.para(str(d.get("text", "")), "")
	var about := str(Life.own().get("about", ""))
	var who := Ui.para(Say.t("It is about: {about}", {about = about}), "Amber")
	who.visible = not about.is_empty()
	text.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	text.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_left = Meter.new(16, "gold")
	var side := Ui.vbox(8, [who, text, _left])
	side.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var options := Ui.vbox(6)
	var i := 0
	for o: Dictionary in d.get("options", []):
		options.add_child(_option(i, str(o["label"]), str(o["hint"])))
		i += 1
	_page = Ui.vbox(8, [Ui.hbox(14, [frame, side]), options])
	# On a small screen with large letters some of it has to be scrolled to.
	body.add_child(Ui.scroll(_page))
	_page.minimum_size_changed.connect(func() -> void: fit.call_deferred())
	fit()
	Game.own_updated.connect(refresh)
	refresh()


## As high as what is in it, whatever the letters and the screen are like right now.
func fit() -> void:
	super()
	if _page == null:
		return
	var a := area()
	# Hints go below the labels as soon as one pair does not fit on a line.
	var head := ThemeBuilder.font(ThemeBuilder.FONT_HEADING)
	var plain := ThemeBuilder.font(ThemeBuilder.FONT_BODY)
	var stacked := (Db.entry("dilemmas", id).get("options", []) as Array).any(func(o: Dictionary) -> bool:
		return head.get_string_size(str(o["label"]), HORIZONTAL_ALIGNMENT_LEFT, -1, Ui.font_px(24)).x + plain.get_string_size(str(o["hint"]), HORIZONTAL_ALIGNMENT_LEFT, -1, Ui.font_px(16)).x > size.x - 135.0)
	for row in _rows:
		row.vertical = stacked
		row.add_theme_constant_override("separation", -4 if stacked else 10)
		(row.get_child(0) as Label).autowrap_mode = TextServer.AUTOWRAP_WORD_SMART if stacked else TextServer.AUTOWRAP_OFF
		(row.get_child(1) as Label).autowrap_mode = TextServer.AUTOWRAP_WORD_SMART if stacked else TextServer.AUTOWRAP_OFF
		_grow(row)
	size.y = minf(_page.get_combined_minimum_size().y + FRAME, a.size.y)
	move_to((a.position + (a.size - size) * 0.5).round())


## A button does not make room for what lies on it.
static func _grow(row: BoxContainer) -> void:
	(row.get_parent() as Control).custom_minimum_size.y = maxf(Ui.em(54.0), row.get_combined_minimum_size().y + 14.0)


func _option(i: int, label: String, hint: String) -> Button:
	var b := Ui.button("", "", func() -> void:
		Game.command("answer_dilemma", {"dilemma": id, "option": i})
		close(), "CardButton")
	b.accessibility_name = label
	b.accessibility_description = hint
	var l := Ui.label(label, "Head")
	l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var h := BoxContainer.new()
	h.mouse_filter = Control.MOUSE_FILTER_IGNORE
	h.alignment = BoxContainer.ALIGNMENT_CENTER
	h.add_child(l)
	h.add_child(Ui.label(hint, "Muted"))
	h.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 12)
	h.offset_top = 6
	h.offset_bottom = -8
	for c: Control in h.get_children():
		c.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	b.add_child(h)
	_rows.append(h)
	h.minimum_size_changed.connect(_grow.bind(h))
	return b


func refresh() -> void:
	var d: Variant = Db.own().get("dilemma")
	if not d is Dictionary or str((d as Dictionary)["dilemma"]) != id:
		return
	var left := float((d as Dictionary)["ticks_left"])
	_longest = maxf(left, _longest) if _longest_id == id else left
	_longest_id = id
	_left.set_value(left / maxf(1.0, _longest))
	_left.caption = Say.t("{left} to decide", {left = Ui.ticks(left)})
