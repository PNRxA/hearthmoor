class_name ThemeBuilder
## Builds the one Theme from the `ui` atlas nine-patches, with flat fallbacks.

const FONT_BODY := "res://assets/fonts/HearthmoorBody.ttf"
const FONT_HEADING := "res://assets/fonts/HearthmoorHeading.ttf"
const FONT_DISPLAY := "res://assets/fonts/HearthmoorDisplay.ttf"
## For the thousands of signs of Chinese and Japanese, which write many of the same ones differently.
const FONT_CHINESE := "res://assets/fonts/HearthmoorSC.ttf"
const FONT_JAPANESE := "res://assets/fonts/HearthmoorJP.ttf"

## Panel name: content margins (l, t, r, b), then flat fallback colours (fill, border).
const PANELS := {
	"wood": [20, 18, 20, 20, "5c3a37", "9c5b2f"],
	"parchment": [18, 14, 18, 16, "f2e8cd", "97684a"],
	"dark": [12, 10, 12, 11, "3a2430", "1f1b2e"],
	"inset": [8, 6, 8, 6, "3a2430", "1f1b2e"],
	"parchment_inset": [8, 6, 8, 6, "e0d0b2", "c2ad98"],
	"tooltip": [12, 9, 12, 11, "1f1b2e", "9c5b2f"],
	"card": [9, 6, 9, 7, "e0d0b2", "6a5a62"],
	"card_hover": [9, 6, 9, 7, "f2e8cd", "f0b93f"],
	"card_selected": [9, 6, 9, 7, "fcf8e8", "f0b93f"],
	"card_locked": [9, 6, 9, 7, "97837c", "6a5a62"],
	"slot": [6, 5, 6, 6, "5c3a37", "1f1b2e"],
	"slot_hover": [6, 5, 6, 6, "82533f", "f0b93f"],
	"button": [14, 6, 14, 10, "82533f", "1f1b2e"],
	"button_hover": [14, 6, 14, 10, "a8734a", "f0b93f"],
	"button_pressed": [14, 10, 14, 6, "5c3a37", "1f1b2e"],
	"button_toggled": [14, 10, 14, 6, "a8734a", "f0b93f"],
	"button_disabled": [14, 6, 14, 10, "6b7085", "1f1b2e"],
	"button_primary": [18, 6, 18, 10, "b8414a", "f0b93f"],
	"button_primary_hover": [18, 6, 18, 10, "dd6a5c", "fbdf6b"],
	"button_primary_pressed": [18, 10, 18, 6, "82283f", "f0b93f"],
	"button_primary_disabled": [18, 6, 18, 10, "6b7085", "1f1b2e"],
	"tab": [14, 9, 14, 7, "5c3a37", "1f1b2e"],
	"tab_active": [14, 9, 14, 7, "f2e8cd", "1f1b2e"],
	"input": [10, 6, 10, 6, "f2e8cd", "1f1b2e"],
	"input_focus": [10, 6, 10, 6, "fcf8e8", "f0b93f"],
	"bar_bg": [2, 2, 2, 2, "1f1b2e", "1f1b2e"],
	"title_ribbon": [44, 4, 44, 10, "b8414a", "1f1b2e"],
	"minimap_frame": [10, 10, 10, 10, "00000000", "9c5b2f"],
}
const NOTICE_MARGINS := [20, 8, 12, 10, "3a2430", "f0b93f"]
## The fonts of `for_headings`, by the font they are made of.
static var _larger: Dictionary[Font, FontFile] = {}


## Plain boxes for high contrast: near black or white with a clear edge. `[fill, border, width]` by the start of the name.
const PLAIN := {
	"parchment": ["fffdf4", "1f1b2e", 2], "card_hover": ["fff0b0", "1f1b2e", 4], "card_selected": ["fff0b0", "1f1b2e", 4],
	"card_locked": ["cfcfd6", "5a5866", 2], "card": ["ffffff", "1f1b2e", 2], "input": ["ffffff", "1f1b2e", 2], "slot_hover": ["3f3a66", "ffffff", 4],
	"button_primary_disabled": ["4a4858", "8a8898", 2], "button_primary_hover": ["b01e38", "ffffff", 4], "button_primary": ["8c1228", "ffffff", 2],
	"button_disabled": ["3a3846", "8a8898", 2], "button_hover": ["3f3a66", "ffffff", 4], "button_toggled": ["fff0b0", "ffffff", 4],
	"button_pressed": ["fff0b0", "ffffff", 4],
	"button": ["1f1b2e", "ffffff", 2], "tab_active": ["fffdf4", "1f1b2e", 2], "tab": ["1f1b2e", "c8c4d8", 2], "title_ribbon": ["8c1228", "ffffff", 2],
	"wood": ["2a2438", "ffffff", 2], "bar_bg": ["0c0a14", "ffffff", 1],
}


static func _plain(name: String, fb: Array) -> StyleBox:
	if name.begins_with("bar_fill") or name in ["focus", "highlight", "minimap_frame"] or name.contains("scroll") or name.contains("slider") or name.contains("divider"):
		return null
	var look: Array = ["12101c", "e8e4f6", 2]
	for start: String in PLAIN:
		if name.begins_with(start):
			look = PLAIN[start]
			break
	if name.begins_with("notice"):
		look = ["12101c", (Ui.NOTICE_COLORS.get(name.trim_prefix("notice_"), Color.WHITE) as Color).to_html(false), 3]
	var flat_box := flat(Color(look[0] as String))
	flat_box.border_color = Color(look[1] as String)
	flat_box.set_border_width_all(int(look[2]))
	if name.begins_with("notice"):
		flat_box.border_width_left = 10
	flat_box.content_margin_left = float(fb[0])
	flat_box.content_margin_top = float(fb[1])
	flat_box.content_margin_right = float(fb[2])
	flat_box.content_margin_bottom = float(fb[3])
	return flat_box


static func box(name: String) -> StyleBox:
	var f := Ui.frame("ui", "panel/" + name)
	var fb: Array = PANELS.get(name, NOTICE_MARGINS if name.begins_with("notice") else [2, 2, 2, 2, "3a2430", "1f1b2e"])
	var out: StyleBox
	if Settings.on("high_contrast"):
		var plain := _plain(name, fb)
		if plain != null:
			return plain
	if f.is_empty():
		var flat := StyleBoxFlat.new()
		flat.bg_color = Color(fb[4] as String)
		flat.border_color = Color(fb[5] as String)
		flat.set_border_width_all(2)
		flat.anti_aliasing = false
		out = flat
	else:
		var t := StyleBoxTexture.new()
		t.texture = Ui._atlas("ui")["tex"]
		t.region_rect = Rect2(float(f["x"]), float(f["y"]), float(f["w"]), float(f["h"]))
		t.texture_margin_left = float(f.get("l", 8))
		t.texture_margin_top = float(f.get("t", 8))
		t.texture_margin_right = float(f.get("r", 8))
		t.texture_margin_bottom = float(f.get("b", 8))
		if f.get("tile", false):
			t.axis_stretch_horizontal = StyleBoxTexture.AXIS_STRETCH_MODE_TILE
			t.axis_stretch_vertical = StyleBoxTexture.AXIS_STRETCH_MODE_TILE
		out = t
	out.content_margin_left = float(fb[0])
	out.content_margin_top = float(fb[1])
	out.content_margin_right = float(fb[2])
	out.content_margin_bottom = float(fb[3])
	return out


static func _pad(b: StyleBox, l: float, t: float, r: float, bottom: float) -> StyleBox:
	var out := b.duplicate() as StyleBox
	out.content_margin_left = l
	out.content_margin_top = t
	out.content_margin_right = r
	out.content_margin_bottom = bottom
	return out


## One of our own fonts, or a plain one for players who find pixels hard to read.
static func font(path: String) -> Font:
	if Settings.on("plain_font"):
		return ThemeDB.fallback_font
	return load(path) as Font if ResourceLoader.exists(path) else ThemeDB.fallback_font


## Tells the fonts where to look for letters they do not have. Always, because languages are listed by their own names and players may be
## called anything.
static func _link_fonts() -> void:
	var chinese := load(FONT_CHINESE) as Font
	var japanese := load(FONT_JAPANESE) as Font
	var large: Array[Font] = [chinese, japanese]
	if Say.language().begins_with("ja"):
		large.reverse()
	var larger: Array[Font] = []
	for f in large:
		larger.append(for_headings(f))
	(load(FONT_BODY) as Font).fallbacks = large
	(load(FONT_HEADING) as Font).fallbacks = larger
	var all: Array[Font] = [load(FONT_HEADING) as Font]
	(load(FONT_DISPLAY) as Font).fallbacks = all
	ThemeDB.fallback_font.fallbacks = large


## The same font for headings. One of its pixels is one of size 16, and in size 24 it would be one and a half. This one takes two, by
## counting fewer units for the size of a letter: the number of them stands in the table called "head".
static func for_headings(f: Font) -> FontFile:
	if not _larger.has(f):
		var made := f.duplicate() as FontFile
		var data := made.data
		for table in range(12, 12 + 16 * (data[4] * 256 + data[5]), 16):
			if data.slice(table, table + 4).get_string_from_ascii() == "head":
				var at := (data[table + 8] << 24 | data[table + 9] << 16 | data[table + 10] << 8 | data[table + 11]) + 18
				var units := (data[at] * 256 + data[at + 1]) * 3 / 4
				data[at] = units >> 8
				data[at + 1] = units & 255
		made.data = data
		_larger[f] = made
	return _larger[f]


## The font for great titles is a blackletter, and has only Latin letters. Other languages get twice the size of the headings.
static func _title_font() -> Array:
	# The font itself, without those that help it out.
	var blackletter := (load(FONT_DISPLAY) as Font).get_rids()[0]
	for letter in str(Say.languages().get(Say.language(), "")):
		if not TextServerManager.get_primary_interface().font_has_char(blackletter, letter.unicode_at(0)):
			return [FONT_HEADING, 48]
	return [FONT_DISPLAY, 40]


static func build() -> Theme:
	_link_fonts()
	var t := Theme.new()
	t.default_font = font(FONT_BODY)
	t.default_font_size = Ui.font_px(16)
	_labels(t)
	_panels(t)
	_buttons(t)
	_fields(t)
	_bars(t)
	return t


## Colours for text that sits on parchment. Used as the theme of the page itself.
static func build_page() -> Theme:
	var t := Theme.new()
	var colors := {
		"Label": Ui.INK, "Muted": Ui.INK_MUTED, "Dim": Color("97684a"), "Gold": Color("7a4420"), "Good": Ui.INK_GOOD, "Bad": Ui.INK_BAD,
		"Info": Color("2f4077"), "Amber": Color("8c4a24"), "Head": Ui.INK, "Title": Color("82283f"), "Big": Ui.INK,
	}
	for v: String in colors:
		if v != "Label":
			t.set_type_variation(v, "Label")
		t.set_color("font_color", v, colors[v] as Color)
		t.set_color("font_shadow_color", v, Color.TRANSPARENT)
	t.set_color("default_color", "RichTextLabel", Ui.INK)
	t.set_color("font_color", "CheckBox", Ui.INK)
	t.set_color("font_pressed_color", "CheckBox", Ui.INK)
	t.set_color("font_focus_color", "CheckBox", Ui.INK)
	t.set_color("font_hover_color", "CheckBox", Color("82283f"))
	t.set_color("font_hover_pressed_color", "CheckBox", Color("82283f"))
	return t


static func _labels(t: Theme) -> void:
	t.set_color("font_color", "Label", Ui.CREAM)
	t.set_constant("line_spacing", "Label", 0)
	t.set_color("default_color", "RichTextLabel", Ui.CREAM)
	t.set_constant("line_separation", "RichTextLabel", 0)
	var colors := {
		"Muted": Ui.MUTED, "Dim": Ui.DIM, "Gold": Ui.GOLD, "Good": Ui.GOOD, "Bad": Ui.BAD, "Info": Ui.INFO, "Amber": Ui.AMBER,
		"Ink": Ui.INK, "InkMuted": Ui.INK_MUTED, "InkGood": Ui.INK_GOOD, "InkBad": Ui.INK_BAD,
	}
	for v: String in colors:
		t.set_type_variation(v, "Label")
		t.set_color("font_color", v, colors[v] as Color)
	var great := _title_font()
	var fonts := {"Head": [FONT_HEADING, 24], "InkHead": [FONT_HEADING, 24], "Title": great, "Huge": [great[0], int(great[1]) * 2],
		"Big": [FONT_BODY, 32]}
	for v: String in fonts:
		var spec: Array = fonts[v]
		t.set_type_variation(v, "Label")
		t.set_font("font", v, font(spec[0] as String))
		t.set_font_size("font_size", v, Ui.font_px(int(spec[1])))
	t.set_color("font_color", "InkHead", Ui.INK)
	t.set_color("font_color", "Title", Ui.GOLD)
	t.set_color("font_color", "Huge", Ui.GOLD)
	t.set_type_variation("Shadowed", "Label")
	for v: String in ["Title", "Huge", "Shadowed", "Head", "Big"]:
		t.set_color("font_shadow_color", v, Ui.INK)
		t.set_constant("shadow_offset_x", v, 4 if v == "Huge" else 2)
		t.set_constant("shadow_offset_y", v, 4 if v == "Huge" else 2)
	t.set_color("font_outline_color", "Shadowed", Ui.INK)
	t.set_constant("outline_size", "Shadowed", 4)


static func _panels(t: Theme) -> void:
	t.set_stylebox("panel", "PanelContainer", Ui.panel("dark"))
	var kinds := {
		"WindowPanel": "wood", "PagePanel": "parchment", "TipPanel": "tooltip", "InsetPanel": "inset", "CardPanel": "card",
		"PageInsetPanel": "parchment_inset", "CardOnPanel": "card_selected", "CardOffPanel": "card_locked", "SlotPanel": "slot",
		"RibbonPanel": "title_ribbon", "MapPanel": "minimap_frame",
	}
	for v: String in kinds:
		t.set_type_variation(v, "PanelContainer")
		t.set_stylebox("panel", v, Ui.panel(kinds[v] as String))
	# What gamepad buttons do, along the bottom of the screen.
	t.set_type_variation("HintPanel", "PanelContainer")
	t.set_stylebox("panel", "HintPanel", _pad(Ui.panel("dark"), 10, 3, 12, 4))
	t.set_type_variation("BarePanel", "PanelContainer")
	t.set_stylebox("panel", "BarePanel", StyleBoxEmpty.new())


static func _button_set(t: Theme, v: String, normal: String, hover: String, pressed: String, toggled: String, off: String) -> void:
	t.set_stylebox("normal", v, Ui.panel(normal))
	t.set_stylebox("hover", v, Ui.panel(hover))
	t.set_stylebox("pressed", v, Ui.panel(pressed))
	t.set_stylebox("hover_pressed", v, Ui.panel(toggled))
	t.set_stylebox("disabled", v, Ui.panel(off))
	# The frame around the focus is drawn by `FocusFrame`.
	t.set_stylebox("focus", v, StyleBoxEmpty.new())


static func _font_colors(t: Theme, v: String, normal: Color, hot: Color, off: Color) -> void:
	for c: String in ["font_color", "font_focus_color"]:
		t.set_color(c, v, normal)
	for c: String in ["font_hover_color", "font_pressed_color", "font_hover_pressed_color"]:
		t.set_color(c, v, hot)
	t.set_color("font_disabled_color", v, off)


static func _buttons(t: Theme) -> void:
	for v: String in ["PrimaryButton", "CardButton", "SlotButton", "TabButton", "SmallButton", "IconButton", "TightButton", "SpeedButton", "ToggleButton", "GhostButton", "PickedButton", "ToggledButton"]:
		t.set_type_variation(v, "Button")
	_button_set(t, "Button", "button", "button_hover", "button_pressed", "button_toggled", "button_disabled")
	_font_colors(t, "Button", Ui.CREAM, Color.WHITE, Color("b3bac2"))
	t.set_color("icon_disabled_color", "Button", Color(0.75, 0.75, 0.8, 0.6))
	t.set_constant("h_separation", "Button", 6)
	if Settings.on("high_contrast"):
		for v: String in ["Button", "SmallButton", "TightButton", "ToggleButton", "IconButton"]:
			t.set_color("font_disabled_color", v, Color("dcdae6"))
		# What is chosen is light, so its text turns dark.
		for v: String in ["Button", "SmallButton", "IconButton", "TightButton", "SpeedButton", "ToggleButton", "PickedButton"]:
			for c: String in ["font_pressed_color", "font_hover_pressed_color"]:
				t.set_color(c, v, Ui.INK)
		for v: String in ["PrimaryButton", "SlotButton", "ToggledButton"]:
			for c: String in ["font_pressed_color", "font_hover_pressed_color"]:
				t.set_color(c, v, Color.WHITE)
		t.set_color("font_color", "PickedButton", Ui.INK)
		t.set_color("font_focus_color", "PickedButton", Ui.INK)
	_button_set(t, "PrimaryButton", "button_primary", "button_primary_hover", "button_primary_pressed", "button_primary_pressed",
		"button_primary_disabled")
	t.set_font("font", "PrimaryButton", font(FONT_HEADING))
	t.set_font_size("font_size", "PrimaryButton", Ui.font_px(24))
	_button_set(t, "CardButton", "card", "card_hover", "card_selected", "card_selected", "card_locked")
	_font_colors(t, "CardButton", Ui.INK, Ui.INK, Ui.INK_MUTED)
	_button_set(t, "SlotButton", "slot", "slot_hover", "slot_hover", "slot_hover", "slot")
	# Keys of the on-screen keyboard: the one the player is on, and one that is held.
	_button_set(t, "PickedButton", "button_toggled", "button_toggled", "button_pressed", "button_toggled", "slot")
	_button_set(t, "ToggledButton", "slot_hover", "slot_hover", "slot_hover", "slot_hover", "slot")
	_button_set(t, "TabButton", "tab", "tab", "tab_active", "tab_active", "tab")
	_font_colors(t, "TabButton", Ui.MUTED, Ui.CREAM, Ui.DIM)
	for c: String in ["font_pressed_color", "font_hover_pressed_color"]:
		t.set_color(c, "TabButton", Ui.INK)
	t.set_constant("icon_max_width", "SmallButton", 16)
	t.set_constant("icon_max_width", "SpeedButton", 16)
	t.set_stylebox("pressed", "ToggleButton", Ui.panel("button_toggled"))
	for state: String in ["normal", "hover", "pressed", "hover_pressed", "disabled"]:
		var b := t.get_stylebox(state, "Button")
		var dy := 3.0 if state.contains("pressed") else 0.0
		t.set_stylebox(state, "SmallButton", _pad(b, 9, 3 + dy, 9, 6 - dy))
		t.set_stylebox(state, "IconButton", _pad(b, 6, 4 + dy, 6, 7 - dy))
		t.set_stylebox(state, "TightButton", _pad(b, 2, 2 + dy, 2, 5 - dy))
		t.set_stylebox(state, "SpeedButton", _pad(t.get_stylebox("pressed" if state == "disabled" else state, "Button"), 6, 5 + dy, 6, 8 - dy))
	t.set_stylebox("pressed", "SpeedButton", _pad(Ui.panel("button_toggled"), 6, 8, 6, 5))
	for state: String in ["normal", "hover", "pressed", "hover_pressed", "disabled", "focus"]:
		t.set_stylebox(state, "GhostButton", StyleBoxEmpty.new())
	_font_colors(t, "GhostButton", Ui.CREAM, Ui.GOLD, Ui.DIM)


static func _fields(t: Theme) -> void:
	for kind: String in ["LineEdit", "TextEdit"]:
		t.set_stylebox("normal", kind, Ui.panel("input"))
		t.set_stylebox("read_only", kind, Ui.panel("input"))
		t.set_stylebox("focus", kind, Ui.panel("input_focus"))
		t.set_color("font_color", kind, Ui.INK)
		t.set_color("font_selected_color", kind, Color.WHITE)
		t.set_color("font_placeholder_color", kind, Ui.INK_MUTED if Settings.on("high_contrast") else Color("7d5f55"))
		t.set_color("caret_color", kind, Ui.INK)
		t.set_color("selection_color", kind, Color("3f609c"))
	t.set_stylebox("panel", "ScrollContainer", StyleBoxEmpty.new())


static func flat(c: Color, margin := 0.0) -> StyleBoxFlat:
	var s := StyleBoxFlat.new()
	s.bg_color = c
	s.anti_aliasing = false
	s.set_content_margin_all(margin)
	return s


static func _bars(t: Theme) -> void:
	t.set_stylebox("scroll", "VScrollBar", _pad(box("scroll_track"), 6, 0, 6, 0))
	t.set_stylebox("scroll_focus", "VScrollBar", _pad(box("scroll_track"), 6, 0, 6, 0))
	t.set_stylebox("grabber", "VScrollBar", box("scroll_grab"))
	t.set_stylebox("grabber_highlight", "VScrollBar", box("scroll_grab_hover"))
	t.set_stylebox("grabber_pressed", "VScrollBar", box("scroll_grab_hover"))
	t.set_stylebox("scroll", "HScrollBar", flat(Ui.INK, 4))
	t.set_stylebox("grabber", "HScrollBar", flat(Color("9c5b2f"), 4))
	t.set_stylebox("grabber_highlight", "HScrollBar", flat(Ui.AMBER, 4))
	t.set_stylebox("grabber_pressed", "HScrollBar", flat(Ui.AMBER, 4))
	t.set_stylebox("slider", "HSlider", box("slider_track"))
	t.set_stylebox("grabber_area", "HSlider", StyleBoxEmpty.new())
	t.set_stylebox("grabber_area_highlight", "HSlider", StyleBoxEmpty.new())
	var grab := Ui.sprite("ui", "panel/slider_grab")
	if grab != null:
		for n: String in ["grabber", "grabber_highlight", "grabber_disabled"]:
			t.set_icon(n, "HSlider", grab)
	var off := Ui.sprite("ui", "panel/checkbox_off")
	var on := Ui.sprite("ui", "panel/checkbox_on")
	if off != null and on != null:
		for n: String in ["unchecked", "unchecked_disabled"]:
			t.set_icon(n, "CheckBox", off)
		for n: String in ["checked", "checked_disabled"]:
			t.set_icon(n, "CheckBox", on)
	for state: String in ["normal", "hover", "pressed", "hover_pressed", "disabled", "focus"]:
		t.set_stylebox(state, "CheckBox", StyleBoxEmpty.new())
	_font_colors(t, "CheckBox", Ui.CREAM, Color.WHITE, Ui.DIM)
	t.set_constant("separation", "HSeparator", 10)
	var line := StyleBoxLine.new()
	line.color = Color("82533f", 0.8)
	line.thickness = 2
	t.set_stylebox("separator", "HSeparator", line)
