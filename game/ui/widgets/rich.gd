class_name Rich
extends RichTextLabel
## BBCode text with inline icons: `[i resource/wood]`. Icons may stand inside `[color]`, but no other tag.

static var _icon_tag := RegEx.create_from_string("\\[i ([a-z0-9_/]+)\\]")

var _source := ""
## How large icons are, if not as large as the text.
var icon_px := 0


func _init() -> void:
	bbcode_enabled = true
	fit_content = true
	scroll_active = false
	autowrap_mode = TextServer.AUTOWRAP_OFF
	mouse_filter = Control.MOUSE_FILTER_IGNORE


## Replaces the text. Cheap when nothing changed.
func set_rich(source: String) -> void:
	if source == _source:
		return
	_source = source
	source = source.replace(Ui.NOT_A_KEY, "")
	clear()
	var at := 0
	var color := ""
	var px := icon_px if icon_px > 0 else roundi(Ui.em(16.0))
	for m in _icon_tag.search_all(source):
		color = _append(source.substr(at, m.get_start() - at), color)
		add_image(Ui.icon(m.get_string(1)), px, px, Color.WHITE, INLINE_ALIGNMENT_CENTER)
		at = m.get_end()
	_append(source.substr(at), color)


## Appends a part of the text, in the colour that the part before it left open. Returns the one that this part leaves open.
func _append(part: String, color: String) -> String:
	append_text(color + part)
	var open := part.rfind("[color=")
	if open > part.rfind("[/color]"):
		return part.substr(open, part.find("]", open) - open + 1)
	return "" if part.contains("[/color]") else color


## Wraps at the container's width instead of growing sideways.
func wrap() -> Rich:
	autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	size_flags_horizontal = Control.SIZE_EXPAND_FILL
	return self


## Fills `box` with one paragraph per `---` separated part of `source`, reusing what is there.
## With a `max_width`, paragraphs only wrap once they are wider than that. `heading` colours the first line.
static func fill_blocks(box: VBoxContainer, source: String, max_width := 0.0, heading := false) -> void:
	if heading:
		var cut := source.find("\n")
		var head := source if cut < 0 else source.left(cut)
		if not head.contains("[i "):
			source = Ui.colored(head, Ui.GOLD) + ("" if cut < 0 else source.substr(cut))
	var parts := source.split("\n---\n", false)
	while box.get_child_count() < parts.size():
		box.add_child(Rich.new())
	for i in box.get_child_count():
		var r: Rich = box.get_child(i)
		r.visible = i < parts.size()
		if not r.visible:
			continue
		r.custom_minimum_size.x = 0.0
		r.autowrap_mode = TextServer.AUTOWRAP_OFF if max_width > 0.0 else TextServer.AUTOWRAP_WORD_SMART
		r.set_rich(parts[i])
		if max_width > 0.0 and r.get_content_width() > max_width:
			r.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
			r.custom_minimum_size.x = max_width
