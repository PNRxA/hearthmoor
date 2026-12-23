class_name ThingList
extends VBoxContainer
## Goods, buildings or squads with a number each, or technologies without: `box[key]`, which is a dictionary or a list of ids.

var _name: String
var _sort: String
var _box: Dictionary
var _key: String
var _most: int
var _change: Callable
var _numbers: bool


## `most` is the highest number, or for a list of ids how many there may be. `box[key]` may be missing.
func _init(name: String, sort: String, box: Dictionary, key: String, most: int, change: Callable, numbers := true) -> void:
	add_theme_constant_override("separation", 3)
	size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_name = name
	_sort = sort
	_box = box
	_key = key
	_most = most
	_change = change
	_numbers = numbers and not sort == "tech"
	_fill()


func _fill() -> void:
	HudWin.clear(self)
	var all := Vocab.choices(_sort)
	var now: Variant = _box.get(_key)
	var used: Array = [] if now == null else ((now as Dictionary).keys() if _numbers else now as Array)
	for id: Variant in used:
		add_child(_row(str(id), all))
	var left: Array[Array] = [["", Say.t("Add something"), "plus"]]
	left.append_array(all.filter(func(c: Array) -> bool: return not used.has(c[0])))
	if left.size() > 1 and (_numbers or used.size() < _most):
		var add := Vocab.option(left, "", _add)
		add.accessibility_name = Say.t("{what}: add something", {what = _name})
		add.set_meta("nav_id", "add " + _key)
		add_child(add)


func _row(id: String, all: Array[Array]) -> Control:
	var name := id
	var icon := "unknown"
	for c in all:
		if c[0] == id:
			name = str(c[1])
			icon = str(c[2])
	var l := Ui.label(name)
	l.clip_text = true
	l.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	l.custom_minimum_size.x = 60
	var row := Ui.hbox(6, [Ui.img(Ui.icon(icon), 16), l])
	if _numbers:
		var n := NumberField.new(float((_box[_key] as Dictionary)[id]), 1.0, float(_most), func(v: float) -> void:
			(_box[_key] as Dictionary)[id] = v
			_change.call())
		n.accessibility_name = name
		row.add_child(n)
	var off := Ui.button("", "close", _remove.bind(id), "SmallButton")
	off.add_theme_constant_override("icon_max_width", 16)
	off.accessibility_name = Say.t("Take away: {what}", {what = name})
	off.remove_meta("nav_late")
	off.set_meta("nav_id", "off " + id)
	row.add_child(off)
	return row


func _add(id: String) -> void:
	if id.is_empty():
		return
	if _numbers:
		if not _box.has(_key):
			_box[_key] = {}
		(_box[_key] as Dictionary)[id] = mini(_most, 50 if _sort == "resource" else 1)
	else:
		if not _box.has(_key):
			_box[_key] = []
		(_box[_key] as Array).append(id)
	_change.call()
	_fill.call_deferred()


func _remove(id: String) -> void:
	if _numbers:
		(_box[_key] as Dictionary).erase(id)
	else:
		(_box[_key] as Array).erase(id)
	if _box[_key].is_empty():
		_box.erase(_key)
	_change.call()
	_fill.call_deferred()
