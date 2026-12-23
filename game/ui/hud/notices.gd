class_name Notices
extends VBoxContainer
## News of the realm. Newest on top, click to fly there, fades by itself. Repeats are counted, not stacked.
## A long story shows only how it begins. It stays until somebody has opened or put it away.

const LIFE := {"info": 9.0, "good": 9.0, "warning": 13.0, "danger": 18.0, "epic": 18.0}
const ICONS := {"info": "info", "good": "good", "warning": "warning", "danger": "danger", "epic": "epic"}
const WIDTH := 280.0
## Letters that can be read before a notice fades.
const LONG := 160

## Rows that fit between the shortcuts and the minimap.
var limit := 6
var _hud: Hud


func _init(hud: Hud) -> void:
	_hud = hud


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_theme_constant_override("separation", 4)
	custom_minimum_size.x = WIDTH
	Game.notice.connect(push)


func push(kind: String, text: String, tile: Vector2i, _which := "") -> void:
	if kind == "epic" and not Db.list("ages").any(func(a: Dictionary) -> bool: return text.contains(str(a["name"]))):
		_hud.banner.show_event(text, "")
	elif kind == "epic":
		# Ages get their own banner when they are ours.
		Sound.play("notice_good")
	else:
		Sound.play("notice_" + kind)
	for c: Control in get_children():
		if str(c.get_meta("text")) == text and str(c.get_meta("kind")) == kind and not c.has_meta("leaving"):
			var n := int(c.get_meta("count")) + 1
			c.set_meta("count", n)
			c.set_meta("tile", tile)
			(c.get_meta("times") as Label).text = "x%d" % n
			move_child(c, 0)
			Ui.flash(c)
			_age(c, kind)
			return
	var row := _make(kind, text, tile)
	add_child(row)
	move_child(row, 0)
	row.modulate.a = 0.0
	row.create_tween().tween_property(row, "modulate:a", 1.0, 0.15)
	_age(row, kind)
	_prune()


## The oldest go first, but whatever somebody still has to read goes after all others. The saga in the chronicle keeps it even then.
func _prune() -> void:
	var rows := get_children().filter(func(c: Node) -> bool: return not c.is_queued_for_deletion())
	var older := rows.slice(1)
	var by_worth := rows.slice(0, 1) + older.filter(_is_long) + older.filter(func(c: Node) -> bool: return not _is_long(c))
	for c: Node in by_worth.slice(limit):
		# At once, or a flood of news would look through all of them each time until the frame ends.
		remove_child(c)
		c.queue_free()


static func _is_long(row: Node) -> bool:
	return str(row.get_meta("text")).length() > LONG


## The beginning of a long text, up to the end of a word.
static func _begin(text: String) -> String:
	var all := text.replace("\n", " ")
	return all.left(maxi(LONG - 40, all.rfind(" ", LONG - 20))).strip_edges() + "…"


## The news on screen, the latest first, for a new interface over the same world.
func keepsake() -> Array[Array]:
	var out: Array[Array] = []
	for c: Control in get_children():
		if not c.is_queued_for_deletion() and not c.has_meta("leaving"):
			out.append([c.get_meta("kind"), c.get_meta("text"), c.get_meta("tile"), c.get_meta("count")])
	return out


func recall(news: Array[Array]) -> void:
	for n in news.slice(0, limit):
		var row := _make(str(n[0]), str(n[1]), n[2] as Vector2i)
		row.set_meta("count", n[3])
		(row.get_meta("times") as Label).text = "x%d" % int(n[3]) if int(n[3]) > 1 else ""
		add_child(row)
		_age(row, str(n[0]))


## Where the news on screen happened, the latest first: `[[tile, row], ...]`.
func places() -> Array[Array]:
	var out: Array[Array] = []
	for c: Control in get_children():
		var at: Vector2i = c.get_meta("tile")
		if at.x >= 0 and not c.is_queued_for_deletion():
			out.append([at, c])
	return out


func _make(kind: String, text: String, tile: Vector2i) -> Control:
	var p := PanelContainer.new()
	p.add_theme_stylebox_override("panel", Ui.panel("notice_" + kind))
	var long := text.length() > LONG
	var label := Ui.para(_begin(text) if long else text, "")
	if long:
		label.accessibility_name = text
	label.accessibility_live = AccessibilityServer.LIVE_ASSERTIVE if kind == "danger" else AccessibilityServer.LIVE_POLITE
	var times := Ui.label("", "Gold")
	var words := Ui.vbox(2, [label])
	words.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	if long:
		words.add_child(Ui.label(Say.t("Read all of it"), "Gold"))
	p.add_child(Ui.hbox(8, [Ui.img(Ui.icon(str(ICONS.get(kind, "info"))), 16), words, times]))
	p.set_meta("text", text)
	p.set_meta("kind", kind)
	p.set_meta("count", 1)
	p.set_meta("tile", tile)
	p.set_meta("times", times)
	if tile.x >= 0 or long:
		p.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	var fly := func() -> void:
		var at: Vector2i = p.get_meta("tile")
		if long:
			_read(p)
		elif at.x >= 0:
			_hud._pad.leave_hud()
			_hud.view.focus_tile(at)
		else:
			p.queue_free()
	Pad.clickable(p, fly)
	Pad.second(p, Say.t("Put away"), p.queue_free)
	p.gui_input.connect(func(e: InputEvent) -> void:
		var b := e as InputEventMouseButton
		if b == null or not b.pressed:
			return
		var at: Vector2i = p.get_meta("tile")
		if long and b.button_index == MOUSE_BUTTON_LEFT:
			Sound.play("ui_click")
			_read(p)
			return
		if b.button_index == MOUSE_BUTTON_LEFT and at.x >= 0:
			_hud.view.focus_tile(at)
			Sound.play("ui_click")
		if b.button_index == MOUSE_BUTTON_RIGHT or at.x < 0:
			p.queue_free())
	return p


func _read(row: Control) -> void:
	_hud._pad.leave_hud()
	_hud.open_window(ReadWin.new(_hud, str(row.get_meta("text")), row.get_meta("tile") as Vector2i))
	row.queue_free()


func _age(row: Control, kind: String) -> void:
	if row.has_meta("fade"):
		(row.get_meta("fade") as Tween).kill()
	row.modulate.a = 1.0
	if _is_long(row):
		return
	var t := row.create_tween()
	t.tween_interval(float(LIFE.get(kind, 9.0)))
	t.tween_callback(func() -> void: row.set_meta("leaving", true))
	t.tween_property(row, "modulate:a", 0.0, 0.8)
	t.tween_callback(row.queue_free)
	row.set_meta("fade", t)
