class_name VocabList
extends VBoxContainer
## Conditions or outcomes: a card for each word that is used, and a list of the others to add.

var _words: Array[Array]
var _box: Dictionary
var _change: Callable
var _inner: bool


## `inner` is for what happens by chance, where there cannot be another chance.
func _init(words: Array[Array], box: Dictionary, change: Callable, inner := false) -> void:
	add_theme_constant_override("separation", 4)
	size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_words = words
	_box = box
	_change = change
	_inner = inner
	_fill()


func _fill() -> void:
	HudWin.clear(self)
	var left: Array[Array] = [["", Say.t("Add something"), "plus"]]
	for spec in _words:
		var key := str(spec[0])
		if _box.has(key):
			add_child(_card(spec))
		elif not (_inner and key == "chance") and Vocab.fresh(spec) != null:
			left.append([key, Vocab.title(spec), ""])
	var add := Vocab.option(left, "", _add)
	add.accessibility_name = Say.t("Add something")
	add.set_meta("nav_id", "add")
	add_child(add)


func _card(spec: Array) -> Control:
	var f := Vocab.field(spec, _box, _change)
	f.accessibility_name = Vocab.title(spec)
	var off := Ui.button("", "close", _remove.bind(str(spec[0])), "SmallButton")
	off.add_theme_constant_override("icon_max_width", 16)
	off.accessibility_name = Say.t("Take away: {what}", {what = Vocab.title(spec)})
	off.remove_meta("nav_late")
	off.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	var name := Ui.para(Vocab.title(spec), "")
	var small := str(spec[2]) in ["num", "flag"]
	if small:
		return Ui.box("CardPanel", Ui.hbox(6, [name, f, off]))
	return Ui.box("CardPanel", Ui.vbox(4, [Ui.hbox(6, [name, off]), f]))


func _add(key: String) -> void:
	for spec in _words:
		if spec[0] == key:
			_box[key] = Vocab.fresh(spec)
			_change.call()
			_fill.call_deferred()


func _remove(key: String) -> void:
	_box.erase(key)
	_change.call()
	_fill.call_deferred()
