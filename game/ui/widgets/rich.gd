class_name Rich
extends RichTextLabel
## BBCode text with inline icons: `[i resource/wood]`. Do not put an icon inside another tag.

static var _icon_tag := RegEx.create_from_string("\\[i ([a-z0-9_/]+)\\]")

var _source := ""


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
	clear()
	var at := 0
	for m in _icon_tag.search_all(source):
		append_text(source.substr(at, m.get_start() - at))
		add_image(Ui.icon(m.get_string(1)), 16, 16, Color.WHITE, INLINE_ALIGNMENT_CENTER)
		at = m.get_end()
	append_text(source.substr(at))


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
