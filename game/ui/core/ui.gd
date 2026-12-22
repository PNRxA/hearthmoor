extends Node
## Look and feel shared by every screen: colours, atlas lookups, theme, small builders. Autoload `Ui`.

const INK := Color("1f1b2e")
const CREAM := Color("fcf8e8")
const MUTED := Color("c2ad98")
const DIM := Color("97837c")
const GOLD := Color("fbdf6b")
const AMBER := Color("f0b93f")
const GOOD := Color("b4d468")
const BAD := Color("f29c83")
const RED := Color("dd6a5c")
const INFO := Color("86b2d4")
## The same meanings on light cards and parchment.
const INK_MUTED := Color("64403a")
const INK_GOOD := Color("2a5540")
const INK_BAD := Color("a12f34")
const PURPLE := Color("cdb6f1")

const NOTICE_COLORS := {"info": INFO, "good": GOOD, "warning": AMBER, "danger": BAD, "epic": GOLD}
const RELATION_NAMES := {"war": "At war", "neutral": "Neutral", "non_aggression": "Non-aggression", "allied": "Allied"}
const RELATION_COLORS := {"war": RED, "neutral": MUTED, "non_aggression": INFO, "allied": GOOD}
const AGE_ROMAN := ["I", "II", "III", "IV", "V"]

signal scale_changed

var theme: Theme
## Overrides for dark text on parchment pages.
var page_theme: Theme
var _atlases: Dictionary = {}
var _cache: Dictionary = {}
var _banners: Array[PackedColorArray] = []
var _team := PackedColorArray()
var _roots: Array[Control] = []
var _tip: TipLayer


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	_load_banners()
	theme = ThemeBuilder.build()
	page_theme = ThemeBuilder.build_page()
	get_tree().root.theme = theme
	get_viewport().size_changed.connect(_fit_roots)
	Settings.changed.connect(func(key: String) -> void:
		if key == "ui_scale":
			_fit_roots())
	_tip = TipLayer.new()
	layer_root(120).add_child(_tip)
	_set_cursors()


func _exit_tree() -> void:
	for shape: Input.CursorShape in [Input.CURSOR_ARROW, Input.CURSOR_POINTING_HAND]:
		Input.set_custom_mouse_cursor(null, shape)
	_cache.clear()
	_atlases.clear()


# --- Layers ---------------------------------------------------------------

## A full-screen control on its own canvas layer that follows the UI scale setting.
func layer_root(layer: int, parent: Node = self) -> Control:
	var canvas := CanvasLayer.new()
	canvas.layer = layer
	parent.add_child(canvas)
	var root := Control.new()
	root.mouse_filter = Control.MOUSE_FILTER_IGNORE
	root.theme = theme
	canvas.add_child(root)
	_roots.append(root)
	root.tree_exiting.connect(func() -> void: _roots.erase(root))
	_fit(root)
	return root


## The size of the screen in UI units.
func screen() -> Vector2:
	return get_viewport().get_visible_rect().size / Settings.num("ui_scale")


func _fit_roots() -> void:
	for r in _roots:
		_fit(r)
	scale_changed.emit()


func _fit(root: Control) -> void:
	var s := Settings.num("ui_scale")
	(root.get_parent() as CanvasLayer).scale = Vector2(s, s)
	root.size = screen()
	# Rasterise text at its final size so that it stays sharp at any UI scale.
	var vp := get_viewport()
	var final := vp.get_stretch_transform().get_scale().x * s
	vp.oversampling_override = 0.0 if is_equal_approx(s, 1.0) else final
	# Pixel fonts are only clean without smoothing at whole multiples of their grid.
	var whole := is_equal_approx(final, roundf(final))
	for path: String in [ThemeBuilder.FONT_BODY, ThemeBuilder.FONT_HEADING, ThemeBuilder.FONT_DISPLAY]:
		var f := ThemeBuilder.font(path) as FontFile
		if f != null:
			f.antialiasing = TextServer.FONT_ANTIALIASING_NONE if whole else TextServer.FONT_ANTIALIASING_GRAY


# --- Art ------------------------------------------------------------------

func _atlas(name: String) -> Dictionary:
	if not _atlases.has(name):
		var png := "res://assets/atlas/%s.png" % name
		var json := "res://assets/atlas/%s.json" % name
		var out := {}
		if ResourceLoader.exists(png) and FileAccess.file_exists(json):
			var data: Variant = JSON.parse_string(FileAccess.get_file_as_string(json))
			if data is Dictionary:
				out = {"tex": load(png), "frames": (data as Dictionary).get("frames", {})}
		_atlases[name] = out
	return _atlases[name]


## Raw metadata of a sprite, or an empty dictionary.
func frame(atlas: String, id: String) -> Dictionary:
	return (_atlas(atlas).get("frames", {}) as Dictionary).get(id, {})


## One animation frame of a sprite, or null.
func sprite(atlas: String, id: String, index := 0) -> Texture2D:
	var key := "%s:%s:%d" % [atlas, id, index]
	if not _cache.has(key):
		var f := frame(atlas, id)
		if f.is_empty():
			_cache[key] = null
		else:
			var t := AtlasTexture.new()
			t.atlas = _atlas(atlas)["tex"]
			t.region = Rect2(float(f["x"]) + float(f["w"]) * index, float(f["y"]), float(f["w"]), float(f["h"]))
			t.filter_clip = true
			_cache[key] = t
	return _cache[key]


## `Ui.icon("resource/wood")`. Falls back to a lettered tile so that nothing is ever invisible.
func icon(id: String) -> Texture2D:
	var t := sprite("ui", "icon/" + id)
	if t != null:
		return t
	var key := "placeholder:" + id
	if not _cache.has(key):
		_cache[key] = _placeholder(id)
	return _cache[key]


func has_icon(id: String) -> bool:
	return not frame("ui", "icon/" + id).is_empty()


func _placeholder(id: String) -> Texture2D:
	var img := Image.create(32, 32, false, Image.FORMAT_RGBA8)
	var c := Color.from_hsv(fposmod(float(id.hash() % 997) / 997.0, 1.0), 0.45, 0.75)
	img.fill_rect(Rect2i(4, 2, 24, 28), INK)
	img.fill_rect(Rect2i(2, 4, 28, 24), INK)
	img.fill_rect(Rect2i(4, 4, 24, 24), c)
	img.fill_rect(Rect2i(4, 4, 24, 2), c.lightened(0.35))
	img.fill_rect(Rect2i(4, 26, 24, 2), c.darkened(0.3))
	return ImageTexture.create_from_image(img)


## A culture's banner shield in a civ's colours, 64 x 64. Null when the art is missing.
func crest(culture: String, color: int) -> Texture2D:
	var key := "crest:%s:%d" % [culture, color]
	if not _cache.has(key):
		var f := frame("ui", "crest/" + culture)
		_cache[key] = null
		if not f.is_empty():
			var img := _pixels("ui", f)
			var swap: Dictionary = {}
			for i in _team.size():
				swap[_team[i].to_rgba32()] = banner(color, i)
			for y in img.get_height():
				for x in img.get_width():
					var c := img.get_pixel(x, y).to_rgba32()
					if swap.has(c):
						img.set_pixel(x, y, swap[c] as Color)
			_cache[key] = ImageTexture.create_from_image(img)
	return _cache[key]


func _pixels(atlas: String, f: Dictionary) -> Image:
	var img := (_atlas(atlas)["tex"] as Texture2D).get_image()
	if img.is_compressed():
		img.decompress()
	img = img.get_region(Rect2i(int(f["x"]), int(f["y"]), int(f["w"]), int(f["h"])))
	img.convert(Image.FORMAT_RGBA8)
	return img


func panel(name: String) -> StyleBox:
	var key := "panel:" + name
	if not _cache.has(key):
		_cache[key] = ThemeBuilder.box(name)
	return _cache[key]


func _load_banners() -> void:
	var data: Variant = JSON.parse_string(FileAccess.get_file_as_string("res://assets/atlas/palette.json"))
	if data is Dictionary:
		for hex: String in (data as Dictionary).get("team", []):
			_team.append(Color(hex))
		for b: Dictionary in (data as Dictionary).get("banners", []):
			var ramp := PackedColorArray()
			for hex: String in b["ramp"]:
				ramp.append(Color(hex))
			_banners.append(ramp)


## Banner colour of a civ, shade 0 (dark) to 3 (light).
func banner(index: int, shade := 2) -> Color:
	return _banners[posmod(index, _banners.size())][shade] if not _banners.is_empty() else AMBER


func _set_cursors() -> void:
	if DisplayServer.get_name() == "headless":
		return
	var shapes := {"default": Input.CURSOR_ARROW, "pointer": Input.CURSOR_POINTING_HAND}
	for id: String in shapes:
		var f := frame("ui", "cursor/" + id)
		if f.is_empty():
			continue
		var cut := _pixels("ui", f)
		var hot := Vector2(float(f.get("ox", 0)), float(f.get("oy", 0)))
		Input.set_custom_mouse_cursor(ImageTexture.create_from_image(cut), shapes[id] as Input.CursorShape, hot)


# --- Keys -----------------------------------------------------------------

## The key of an action as printed on this keyboard. Letters are bound by place, so that they never collide with the
## camera's keys on other layouts.
func key(action: String) -> String:
	if not InputMap.has_action(action):
		return ""
	for e in InputMap.action_get_events(action):
		var k := e as InputEventKey
		if k == null:
			continue
		var code := k.keycode
		if code == KEY_NONE and DisplayServer.get_name() != "headless":
			code = DisplayServer.keyboard_get_keycode_from_physical(k.physical_keycode)
		return OS.get_keycode_string(code if code != KEY_NONE else k.physical_keycode)
	return ""


## Fills in keys: "Realm ({panel_realm})" becomes "Realm (R)".
func keyed(text: String) -> String:
	for action in InputMap.get_actions():
		var mark := "{%s}" % action
		if text.contains(mark):
			text = text.replace(mark, key(action))
	return text


# --- Builders -------------------------------------------------------------

func label(text: String, variation := "") -> Label:
	var l := Label.new()
	l.text = text
	l.theme_type_variation = variation
	l.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return l


## A label that wraps to the width it is given.
func para(text: String, variation := "Muted") -> Label:
	var l := label(text, variation)
	l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	return l


func img(tex: Texture2D, px := 32.0) -> TextureRect:
	var r := TextureRect.new()
	r.texture = tex
	r.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	r.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	r.custom_minimum_size = Vector2(px, px)
	r.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	r.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return r


func hbox(gap := 8, children: Array[Control] = []) -> HBoxContainer:
	var b := HBoxContainer.new()
	b.add_theme_constant_override("separation", gap)
	b.mouse_filter = Control.MOUSE_FILTER_IGNORE
	for c in children:
		b.add_child(c)
	return b


func vbox(gap := 8, children: Array[Control] = []) -> VBoxContainer:
	var b := VBoxContainer.new()
	b.add_theme_constant_override("separation", gap)
	b.mouse_filter = Control.MOUSE_FILTER_IGNORE
	for c in children:
		b.add_child(c)
	return b


func box(variation: String, child: Control = null) -> PanelContainer:
	var p := PanelContainer.new()
	p.theme_type_variation = variation
	if child != null:
		p.add_child(child)
	return p


## Anchors a control of known size to the middle of its parent.
func center(c: Control) -> void:
	var s := c.get_combined_minimum_size()
	c.set_anchors_preset(Control.PRESET_CENTER)
	c.offset_left = -roundf(s.x * 0.5)
	c.offset_top = -roundf(s.y * 0.5)
	c.offset_right = c.offset_left + s.x
	c.offset_bottom = c.offset_top + s.y


func spacer() -> Control:
	var c := Control.new()
	c.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	c.size_flags_vertical = Control.SIZE_EXPAND_FILL
	c.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return c


func scroll(child: Control) -> ScrollContainer:
	var s := ScrollContainer.new()
	s.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	s.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	s.size_flags_vertical = Control.SIZE_EXPAND_FILL
	child.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	# Keeps content clear of the bar, but only while there is one.
	var pad := MarginContainer.new()
	pad.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	pad.size_flags_vertical = child.size_flags_vertical
	pad.mouse_filter = Control.MOUSE_FILTER_IGNORE
	pad.add_child(child)
	s.add_child(pad)
	var bar := s.get_v_scroll_bar()
	bar.visibility_changed.connect(func() -> void:
		pad.add_theme_constant_override("margin_right", 8 if bar.visible else 0))
	return s


## A button with sounds. `icon_id` and `text` are both optional.
func button(text: String, icon_id := "", action := Callable(), variation := "") -> Button:
	var b := Button.new()
	b.text = text
	b.theme_type_variation = variation
	b.focus_mode = Control.FOCUS_NONE
	b.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	if not icon_id.is_empty():
		b.icon = icon(icon_id)
		if text.is_empty():
			b.icon_alignment = HORIZONTAL_ALIGNMENT_CENTER
	if action.is_valid():
		b.pressed.connect(action)
	sounds(b)
	return b


## Changes a button's caption, centring the icon only when there is none.
func set_text(b: Button, text: String) -> void:
	b.text = text
	b.icon_alignment = HORIZONTAL_ALIGNMENT_CENTER if text.is_empty() else HORIZONTAL_ALIGNMENT_LEFT


func sounds(b: BaseButton) -> void:
	b.mouse_entered.connect(func() -> void:
		if not b.disabled:
			Sound.play("ui_hover"))
	b.pressed.connect(func() -> void: Sound.play("ui_click"))


## Attaches a tooltip. `what` is a String or a Callable returning one. The first line is the heading.
func tip(c: Control, what: Variant) -> void:
	if c.mouse_filter == Control.MOUSE_FILTER_IGNORE:
		c.mouse_filter = Control.MOUSE_FILTER_PASS
	if not c.has_meta("tip"):
		c.mouse_entered.connect(func() -> void: _tip.enter(c))
		c.mouse_exited.connect(func() -> void: _tip.leave(c))
		c.tree_exiting.connect(func() -> void: _tip.leave(c))
	c.set_meta("tip", what)


func hide_tip() -> void:
	_tip.clear()


## Fades and slides a control in.
func pop_in(c: Control, from := Vector2(0, 10)) -> void:
	c.modulate.a = 0.0
	var t := c.create_tween().set_parallel().set_trans(Tween.TRANS_CUBIC).set_ease(Tween.EASE_OUT)
	t.tween_property(c, "modulate:a", 1.0, 0.14)
	if c.get_parent() is Container:
		return
	var to := c.position
	c.position = to + from
	t.tween_property(c, "position", to, 0.16)


func flash(c: CanvasItem, color := Color(1.6, 1.4, 1.0)) -> void:
	c.modulate = color
	c.create_tween().tween_property(c, "modulate", Color.WHITE, 0.45)


# --- Text -----------------------------------------------------------------

func num(v: float) -> String:
	var a := absf(v)
	if a >= 100000.0:
		return "%dk" % roundi(v / 1000.0)
	if a >= 10000.0:
		return "%.1fk" % (v / 1000.0)
	var n := str(roundi(a))
	if n.length() > 3:
		n = n.insert(n.length() - 3, ",")
	return ("-" if v < 0.0 and n != "0" else "") + n


## Signed, with a decimal only for small values.
func signed(v: float) -> String:
	if absf(v) < 0.05:
		return "+0"
	var n := "%.1f" % absf(v) if absf(v) < 9.95 else num(absf(v))
	return ("-" if v < 0.0 else "+") + n.trim_suffix(".0")


func trim(v: float) -> String:
	return ("%.2f" % v).trim_suffix("0").trim_suffix("0").trim_suffix(".")


func clock(seconds: float) -> String:
	var s := maxi(0, ceili(seconds))
	return "%d:%02d:%02d" % [s / 3600, s / 60 % 60, s % 60] if s >= 3600 else "%d:%02d" % [s / 60, s % 60]


## A rough duration in words: "40 sec", "3 min".
func about(seconds: float) -> String:
	return "%d sec" % (ceili(seconds / 5.0) * 5) if seconds < 58.0 else "%d min" % roundi(seconds / 60.0)


func ticks(t: float) -> String:
	return clock(t / Db.TICKS_PER_SECOND)


func hex(c: Color) -> String:
	return "#" + c.to_html(false)


func colored(text: String, c: Color) -> String:
	return "[color=%s]%s[/color]" % [hex(c), text]


## Colours a signed value green or red. `light` is for parchment.
func delta(v: float, light := false) -> String:
	if absf(v) < 0.05:
		return colored("+0", INK_MUTED if light else MUTED)
	if v > 0.0:
		return colored(signed(v), INK_GOOD if light else GOOD)
	return colored(signed(v), INK_BAD if light else BAD)


## Player text is shown inside BBCode, so brackets must be made harmless.
func plain(text: String) -> String:
	return text.replace("[", "[lb]")
