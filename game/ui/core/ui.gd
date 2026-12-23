extends Node
## Look and feel shared by every screen: colours, atlas lookups, theme, small builders. Autoload `Ui`.

const INK := Color("1f1b2e")
const CREAM := Color("fcf8e8")
## From here on it depends on the player's eyes, see `_mix`. Do not put these into constants.
var MUTED := Color("c2ad98")
var DIM := Color("97837c")
var GOLD := Color("fbdf6b")
var AMBER := Color("f0b93f")
var GOOD := Color("b4d468")
var BAD := Color("f29c83")
var RED := Color("dd6a5c")
var INFO := Color("86b2d4")
## The same meanings on light cards and parchment.
var INK_MUTED := Color("64403a")
var INK_GOOD := Color("2a5540")
var INK_BAD := Color("a12f34")
var PURPLE := Color("cdb6f1")

## What differs from the colours above, by the "palette" setting. Good and bad also differ in brightness.
const PALETTES := {
	"usual": {},
	"red_green": {"GOOD": "8fd0ff", "BAD": "ffa24a", "RED": "e8742c", "AMBER": "fbe9a0", "INFO": "c5bdf5", "INK_GOOD": "1d4a8c", "INK_BAD": "9a4208"},
	"blue_yellow": {"GOOD": "74dcc4", "BAD": "ff9a90", "RED": "e8504a", "AMBER": "f4e6d2", "INFO": "a9d6dc", "INK_GOOD": "0f5550", "INK_BAD": "a4202c"},
}
const CONTRAST := {"MUTED": "ece2d2", "DIM": "d8ccbc", "INK_MUTED": "2e1c28", "INK_GOOD": "10402a", "INK_BAD": "7c1420"}

var NOTICE_COLORS := {}
var RELATION_COLORS := {}
# translate "how two realms stand"
const RELATION_NAMES := {"war": "At war", "neutral": "Neutral", "non_aggression": "Non-aggression", "allied": "Allied"}
## What a button is called that has no words, unless its tooltip says it better.
# translate "a button with a picture, for screen readers"
const ICON_NAMES := {
	"agent": "Agents", "close": "Close", "copy": "Copy", "cross": "Remove", "demolish": "Demolish", "dilemma": "A question", "disband": "Disband", "edit": "Change",
	"expedition": "Expedition", "eye": "Show", "governor": "Governor", "menu": "Menu", "rally": "Rally point", "repair": "Repair", "rotate": "Do it again", "search": "Find",
	"stop": "Stop", "town": "Town", "trash": "Delete", "workshop/redo": "Redo", "workshop/undo": "Undo",
}
const AGE_ROMAN := ["I", "II", "III", "IV", "V"]

signal scale_changed
## Fonts, colours or contrast are different now. The theme follows by itself, whatever else was made with them should be made anew.
signal theme_changed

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
	_mix()
	_load_banners()
	theme = ThemeBuilder.build()
	page_theme = ThemeBuilder.build_page()
	get_tree().root.theme = theme
	get_viewport().size_changed.connect(_fit_roots)
	Settings.changed.connect(func(key: String) -> void:
		if key == "ui_scale":
			_fit_roots()
		elif key == "language":
			hide_tip()
			Db.forget()
			_restyle()
		elif key in ["text_size", "plain_font", "high_contrast", "palette"]:
			_restyle())
	Game.book_changed.connect(func() -> void:
		for key: String in _cache.keys():
			if key.begins_with("placeholder:"):
				_cache.erase(key))
	_tip = TipLayer.new()
	layer_root(120).add_child(_tip)
	_set_cursors()


## Sets the colours that depend on the settings.
func _mix() -> void:
	const USUAL := {"MUTED": "c2ad98", "DIM": "97837c", "AMBER": "f0b93f", "GOOD": "b4d468", "BAD": "f29c83", "RED": "dd6a5c", "INFO": "86b2d4",
		"INK_MUTED": "64403a", "INK_GOOD": "2a5540", "INK_BAD": "a12f34"}
	var now := USUAL.duplicate()
	if Settings.on("high_contrast"):
		now.merge(CONTRAST, true)
	now.merge(PALETTES.get(Settings.text("palette"), {}) as Dictionary, true)
	for name: String in now:
		set(name, Color(now[name] as String))
	NOTICE_COLORS = {"info": INFO, "good": GOOD, "warning": AMBER, "danger": BAD, "epic": GOLD}
	RELATION_COLORS = {"war": RED, "neutral": MUTED, "non_aggression": INFO, "allied": GOOD}


## Changes the look of everything on screen. The two themes stay the same objects, because everybody holds on to them.
func _restyle() -> void:
	_mix()
	_load_banners()
	_cache.clear()
	theme.clear()
	theme.merge_with(ThemeBuilder.build())
	page_theme.clear()
	page_theme.merge_with(ThemeBuilder.build_page())
	theme_changed.emit()
	_fit_roots()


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
	var drawn := final * Settings.num("text_size")
	var whole := is_equal_approx(drawn, roundf(drawn)) and not Settings.on("plain_font")
	for path: String in [ThemeBuilder.FONT_BODY, ThemeBuilder.FONT_HEADING, ThemeBuilder.FONT_DISPLAY,
			ThemeBuilder.FONT_CHINESE, ThemeBuilder.FONT_JAPANESE]:
		var f := load(path) as FontFile
		if f == null:
			continue
		var all: Array[FontFile] = [f]
		if path in [ThemeBuilder.FONT_CHINESE, ThemeBuilder.FONT_JAPANESE]:
			all.append(ThemeBuilder.for_headings(f))
		for one in all:
			one.antialiasing = TextServer.FONT_ANTIALIASING_NONE if whole else TextServer.FONT_ANTIALIASING_GRAY


## A font size as the player wants it. Everything that draws text by itself asks here.
func font_px(px: int) -> int:
	return roundi(px * Settings.num("text_size") * (0.86 if Settings.on("plain_font") else 1.0))


## A length that has to hold text, such as the height of a card with two lines.
func em(px: float) -> float:
	return roundf(px * Settings.num("text_size"))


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


## `Ui.icon("resource/wood")`. What a mod has added looks like its own picture, or like whatever it was made from. Anything else
## falls back to a plain tile so that nothing is ever invisible.
func icon(id: String) -> Texture2D:
	var t := sprite("ui", "icon/" + id)
	if t != null:
		return t
	var key := "placeholder:" + id
	if not _cache.has(key):
		_cache[key] = _added(id)
		if _cache[key] == null:
			_cache[key] = _placeholder(id)
	return _cache[key]


func has_icon(id: String) -> bool:
	return not frame("ui", "icon/" + id).is_empty()


func _added(id: String) -> Texture2D:
	var kind := id.get_slice("/", 0)
	if not kind in ["building", "unit"]:
		return null
	var own: Texture2D = Game.own_picture(id.get_slice("/", 1))
	return own if own != null else sprite("ui", "icon/%s/%s" % [kind, Game.look_alike(id.get_slice("/", 1))])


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
		_team.clear()
		_banners.clear()
		var kind := "banners" if Settings.text("palette") == "usual" else "banners_safe"
		for hex: String in (data as Dictionary).get("team", []):
			_team.append(Color(hex))
		for b: Dictionary in (data as Dictionary).get(kind, (data as Dictionary)["banners"]):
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
	var keys := Bindings.keys_of(action)
	return Bindings.key_name(keys[0]) if not keys.is_empty() else ""


## Nobody sees this sign. `plain` puts it into what players have written, and there `keyed` finds nothing to fill in.
const NOT_A_KEY := "\u2060"

var _either := RegEx.create_from_string("(?s)<<(.*?)\\|(.*?)>>")
var _action := RegEx.create_from_string("\\{([a-z_0-9]+)\\}")


## Fills in keys, or the buttons of a gamepad while one is in use: "Realm ({panel_realm})" becomes "Realm (R)".
## `<<Click|Point at>>` keeps the first for the mouse and the second for the gamepad. Buttons are icons for `Rich`.
func keyed(text: String) -> String:
	if text.contains("<<"):
		text = _either.sub(text, "$2" if Pad.on else "$1", true)
	if not text.contains("{"):
		return text.replace(NOT_A_KEY, "")
	var out := ""
	var at := 0
	for m in _action.search_all(text):
		out += text.substr(at, m.get_start() - at)
		var id := m.get_string(1)
		out += Pad.mark(id) if InputMap.has_action(id) or id == "cam" else m.get_string()
		at = m.get_end()
	# An action without a button leaves an empty pair of brackets behind.
	return (out + text.substr(at)).replace(" ()", "").replace(NOT_A_KEY, "")


# --- Builders -------------------------------------------------------------

func label(text: String, variation := "") -> Label:
	var l := Label.new()
	l.text = text
	l.theme_type_variation = variation
	l.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return l


## Text that may be cut where there is no room for it, and shows that it is.
func clip(c: Control) -> void:
	c.set("clip_text", true)
	c.set("text_overrun_behavior", TextServer.OVERRUN_TRIM_ELLIPSIS)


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
	# Clicks never take the keyboard from anyone. Screen readers and the D-pad get there all the same.
	b.focus_mode = Control.FOCUS_ACCESSIBILITY
	b.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	if not icon_id.is_empty():
		b.icon = icon(icon_id)
		if text.is_empty():
			b.icon_alignment = HORIZONTAL_ALIGNMENT_CENTER
			b.accessibility_name = Say.known(ICON_NAMES[icon_id], {}, "a button with a picture, for screen readers") if ICON_NAMES.has(icon_id) else ""
		if icon_id == "close":
			b.set_meta("nav_late", true)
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
	if what is String:
		_describe(c, str(what))


static var _tags := RegEx.create_from_string("\\[[^\\]]*\\]")


## Text without markup, for screen readers.
static func spoken(rich: String) -> String:
	return _tags.sub(Ui.keyed(rich), "", true).replace("\n---\n", "\n").strip_edges()


## Tells screen readers what a tooltip tells everybody else.
func _describe(c: Control, rich: String) -> void:
	var text := spoken(rich)
	var cut := text.find("\n")
	if not (c is Button and not (c as Button).text.is_empty()):
		c.accessibility_name = text if cut < 0 else text.left(cut)
	c.accessibility_description = "" if cut < 0 else text.substr(cut + 1)


## Opens the tooltip of a control at once, for whoever walks through a window without a mouse.
func show_tip(c: Control) -> void:
	_describe(c, tip_of(c))
	_tip.enter(c)


func tip_of(c: Control) -> String:
	var what: Variant = c.get_meta("tip", "")
	return keyed(str((what as Callable).call()) if what is Callable else str(what))


func hide_tip() -> void:
	_tip.clear()


## Fades and slides a control in.
func pop_in(c: Control, from := Vector2(0, 10)) -> void:
	if Settings.on("reduced_motion"):
		return
	c.modulate.a = 0.0
	var t := c.create_tween().set_parallel().set_trans(Tween.TRANS_CUBIC).set_ease(Tween.EASE_OUT)
	t.tween_property(c, "modulate:a", 1.0, 0.14)
	if c.get_parent() is Container:
		return
	var to := c.position
	c.position = to + from
	t.tween_property(c, "position", to, 0.16)


func flash(c: CanvasItem, color := Color(1.6, 1.4, 1.0)) -> void:
	if Settings.on("reduced_flashing"):
		color = Color(1.15, 1.1, 1.0)
	c.modulate = color
	c.create_tween().tween_property(c, "modulate", Color.WHITE, 0.45)


# --- Text -----------------------------------------------------------------

func num(v: float) -> String:
	var a := absf(v)
	if a >= 10000.0:
		# translators: thousands, as short as can be
		return Say.t("{n}k", {n = Say.num(v / 1000.0, 0 if a >= 100000.0 else 1)})
	return Say.num(roundf(v))


## Signed, with a decimal only for small values.
func signed(v: float) -> String:
	if absf(v) < 0.05:
		return "+0"
	if absf(v) < 9.95:
		var tenth := roundf(v * 10.0) / 10.0
		return Say.signed(tenth, 0 if is_equal_approx(tenth, roundf(tenth)) else 1)
	return ("-" if v < 0.0 else "+") + num(absf(v))


func trim(v: float) -> String:
	for digits: int in 2:
		if is_equal_approx(v, snappedf(v, pow(0.1, digits))):
			return Say.num(v, digits)
	return Say.num(v, 2)


func clock(seconds: float) -> String:
	var s := maxi(0, ceili(seconds))
	return "%d:%02d:%02d" % [s / 3600, s / 60 % 60, s % 60] if s >= 3600 else "%d:%02d" % [s / 60, s % 60]


## A rough duration in words: "40 sec", "3 min".
func about(seconds: float) -> String:
	return Say.t("{n} sec", {n = ceili(seconds / 5.0) * 5}) if seconds < 58.0 else Say.t("{n} min", {n = roundi(seconds / 60.0)})


## "At war", for a relation from `Game.civs()`.
func relation(id: String) -> String:
	return Say.known(str(RELATION_NAMES[id]), {}, "how two realms stand")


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


## A long text from a table, which translators get line by line.
func known_lines(text: String) -> String:
	var out := PackedStringArray()
	for line in text.split("\n"):
		out.append(line if line == "---" else Say.known(line))
	return "\n".join(out)


## Player text is shown inside BBCode, so brackets must be made harmless, and what looks like the name of a key as well.
func plain(text: String) -> String:
	return text.replace("[", "[lb]").replace("{", "{" + NOT_A_KEY).replace("<<", "<%s<" % NOT_A_KEY).replace(">>", ">%s>" % NOT_A_KEY)
