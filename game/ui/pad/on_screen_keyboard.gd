class_name OnScreenKeyboard
extends PanelContainer
## Letters for people who hold a gamepad. Types into a text field, which keeps the focus all the while.
## A field with the meta "lines" takes several lines, and says with it which sign stands for a new one.

const ROWS: Array[String] = ["1234567890", "qwertyuiop", "asdfghjkl'", "zxcvbnm,.-", ":/_!?&@#()"]
## The same for languages with more letters, in the order of their real keyboards. At most 12 keys in a row and 6 rows, for small screens.
const LAYOUTS: Dictionary[String, Array] = {
	"de": ["1234567890'", "qwertzuiopü", "asdfghjklöä", "yxcvbnmß,.-", ":/_!?&@#()"],
	"es": ["1234567890'", "qwertyuiop", "asdfghjklñ", "zxcvbnm,.-", "áéíóúü¿¡ªº", ":/_!?&@#()"],
	"fr": ["1234567890'-", "azertyuiopéè", "qsdfghjklmùà", "wxcvbnçœæ,.", "âêëîïôûüÿ", ":/_!?&@#()"],
	"pl": ["1234567890", "qwertyuiop", "asdfghjkl'", "zxcvbnm,.-", "ąćęłńóśźż", ":/_!?&@#()"],
	"pt": ["1234567890'", "qwertyuiop", "asdfghjklç", "zxcvbnm,.-", "áâãàéêíóôõúü", ":/_!?&@#()"],
	"ru": ["1234567890'-", "йцукенгшщзхъ", "фывапролджэё", "ячсмитьбю,.", ":/_!?&@#()"],
}
## Languages with an alphabet of their own, by its first letters. A key changes to `ROWS` and back, for codes and addresses.
const ALPHABETS := {"ru": "АБВ"}
const LATIN := "ABC"
# translate "key on the keyboard on screen"
const WIDE: Array[Array] = [["Shift", 2], ["Space", 4], ["Delete", 2], ["Done", 2]]
## With a field that takes several lines.
# translate "key on the keyboard on screen"
const WIDE_LINES: Array[Array] = [["Shift", 2], ["Space", 2], ["New line", 2], ["Delete", 2], ["Done", 2]]
const CELL := Vector2(44, 38)

var _line: LineEdit
var _root: Control
var _box: VBoxContainer
var _shown: Label
var _keys: Array[Array] = []
var _at := Vector2i(0, 1)
var _shift := false
## The language whose letters these are, or "" for plain Latin ones.
var _letters := ""
## What the field said before, for those who change their mind.
var _was := ""


## Whether somebody is typing into this field already.
static func serves(line: LineEdit) -> bool:
	var k := Pad.nav.scope() as OnScreenKeyboard
	return k != null and k._line == line


static func open(line: LineEdit) -> void:
	var k := OnScreenKeyboard.new(line)
	k._root = Ui.layer_root(106, Pad)
	k._root.add_child(k)


## The language of the layout for this one, or "" if plain letters are all it has. "pt-BR" may have its own or share that of "pt".
static func letters_of(code: String) -> String:
	for c: String in [code, code.get_slice("-", 0)]:
		if LAYOUTS.has(c):
			return c
	return ""


func _init(line: LineEdit) -> void:
	_line = line
	_was = line.text
	_letters = letters_of(Say.language())
	# Codes, addresses and numbers have no other letters.
	if ALPHABETS.has(_letters) and (line.has_meta("latin") or line.max_length in [8, 18]):
		_letters = ""


func _ready() -> void:
	theme_type_variation = "TipPanel"
	add_to_group(Navigator.SCOPE)
	set_meta("nav_own", true)
	_box = Ui.vbox(4)
	add_child(_box)
	_shown = Ui.label("", "Ink")
	_shown.clip_text = true
	_shown.custom_minimum_size = Vector2(CELL.x * 10.0, 20)
	_box.add_child(Ui.box("CardOnPanel", _shown))
	_build()
	_line.tree_exiting.connect(_end.bind(false))
	Pad.changed.connect(_on_pad)
	if _line.text.is_empty():
		_shift = _line.max_length != 18
	_line.caret_column = _line.text.length()
	Ui.scale_changed.connect(_place)
	_place()
	_refresh()
	Sound.play("ui_open")


## All keys, for the letters that are chosen.
func _build() -> void:
	for row in _box.get_children().slice(1):
		_box.remove_child(row)
		row.queue_free()
	_keys.clear()
	var rows: Array = LAYOUTS.get(_letters, ROWS)
	var columns := 0
	for r: String in rows:
		columns = maxi(columns, r.length())
	for r: String in rows:
		var row := Ui.hbox(2)
		row.alignment = BoxContainer.ALIGNMENT_CENTER
		var cells: Array[Button] = []
		for ch in r:
			var b := _key(ch, 1)
			row.add_child(b)
			cells.append(b)
		_keys.append(cells)
		_box.add_child(row)
	var last := Ui.hbox(2)
	last.alignment = BoxContainer.ALIGNMENT_CENTER
	var cells: Array[Button] = []
	var other: String = ALPHABETS.get(letters_of(Say.language()), "")
	for w in WIDE_LINES if _line.has_meta("lines") else WIDE:
		# The bar for spaces takes what is left of the width.
		var more := maxi(columns - 10, 0) - (2 if not other.is_empty() else 0) if str(w[0]) == "Space" else 0
		var b := _key(str(w[0]), maxi(int(w[1]) + more, 2))
		b.text = Say.known(b.text, {}, "key on the keyboard on screen")
		last.add_child(b)
		cells.append(b)
		if not other.is_empty() and str(w[0]) == "Shift":
			var turn := Ui.button(other if _letters.is_empty() else LATIN, "", _turn, "SlotButton")
			turn.custom_minimum_size = Vector2(CELL.x * 2 + 2.0, CELL.y)
			last.add_child(turn)
			cells.append(turn)
	_keys.append(cells)
	_box.add_child(last)


## The other alphabet.
func _turn() -> void:
	Sound.play("ui_click")
	_letters = letters_of(Say.language()) if _letters.is_empty() else ""
	_build()
	# On the same key, to turn back at once.
	_at = Vector2i(1, _keys.size() - 1)
	_place()
	_refresh()


func _key(text: String, span: int) -> Button:
	var b := Ui.button(text, "", Callable(), "SlotButton")
	# The letters change with Shift, and the words with the language.
	b.pressed.connect(func() -> void: _press_key(text if text.length() > 1 else b.text))
	b.custom_minimum_size = Vector2(CELL.x * span + 2.0 * (span - 1), CELL.y)
	return b


func _place() -> void:
	reset_size()
	var s := Ui.screen()
	var a := size
	position = Vector2(roundf((s.x - a.x) * 0.5), s.y - a.y - HintBar.room() - 8.0)
	# Rather above the field than on top of it.
	if is_instance_valid(_line) and _line.get_global_rect().intersects(Rect2(position, a)) and _line.get_global_rect().position.y - a.y > 8.0:
		position.y = _line.get_global_rect().position.y - a.y - 8.0


func _on_pad() -> void:
	# Somebody found the real keyboard. The field still has the focus, so they can go on typing.
	if not Pad.on:
		_close()


func pad_hints() -> Array[Array]:
	# translators: what buttons of the gamepad do: write a letter, move over the keys
	var out: Array[Array] = [["nav_accept", Say.t("Type")], ["nav_second", Say.t("Delete")], ["nav_tips", Say.t("Space")], ["pad_menu", Say.t("Done")], ["back", Say.t("Cancel")],
		["nav_prev_window", Say.t("Capitals")], ["nav_prev_tab+nav_next_tab", Say.t("Move")]]
	if not _choice().is_empty():
		out.push_front(["nav_next_window", str((_choice()[0] as Callable).call())])
	return out


## A field may offer something to choose while typing, as meta "type_choice": `[name of what is chosen, choose the next]`.
func _choice() -> Array:
	return _line.get_meta("type_choice") if is_instance_valid(_line) and _line.has_meta("type_choice") else []


func pad_action(action: String, pressed: bool) -> bool:
	if not pressed:
		return true
	match action:
		"nav_up", "nav_down":
			var from: Button = _keys[_at.y][_at.x]
			var x := from.position.x + from.size.x * 0.5
			_at.y = posmod(_at.y + (1 if action == "nav_down" else -1), _keys.size())
			# The rows are not all alike.
			_at.x = _nearest(x)
		"nav_left":
			_at.x = posmod(_at.x - 1, _keys[_at.y].size())
		"nav_right":
			_at.x = posmod(_at.x + 1, _keys[_at.y].size())
		"nav_accept":
			(_keys[_at.y][_at.x] as Button).pressed.emit()
		"nav_second":
			_press_key("Delete")
		"nav_tips":
			_press_key("Space")
		"nav_prev_window":
			_press_key("Shift")
		"nav_next_window":
			if not _choice().is_empty():
				Sound.play("ui_tab")
				(_choice()[1] as Callable).call()
		"nav_prev_tab":
			_line.caret_column -= 1
		"nav_next_tab":
			_line.caret_column += 1
		"pad_menu":
			_press_key("Done")
		"back":
			if is_instance_valid(_line) and _line.text != _was:
				_line.text = _was
				_line.text_changed.emit(_was)
			_end(false)
	_refresh()
	return true


## The key of this row that is there, `x` from the left.
func _nearest(x: float) -> int:
	var row := _keys[_at.y]
	for i in row.size():
		var b: Button = row[i]
		if x < b.position.x + b.size.x + 2.0:
			return i
	return row.size() - 1


func _press_key(text: String) -> void:
	Sound.play("ui_click")
	match text:
		"Shift":
			_shift = not _shift
		"Space":
			_line.insert_text_at_caret(" ")
		"New line":
			_line.insert_text_at_caret(str(_line.get_meta("lines")))
		"Delete":
			if _line.caret_column > 0:
				_line.delete_char_at_caret()
		"Done":
			_end(true)
			return
		_:
			_line.insert_text_at_caret(text)
			_shift = false
	_line.text_changed.emit(_line.text)
	_refresh()


func _refresh() -> void:
	if not is_instance_valid(_line):
		return
	for row in _keys.slice(0, -1):
		for b: Button in row:
			b.text = b.text.to_upper() if _shift else b.text.to_lower()
	var t := _line.text
	# What is secret on the field stays secret here.
	if _line.secret:
		t = "*".repeat(t.length())
	_shown.text = t.insert(clampi(_line.caret_column, 0, t.length()), "|")
	if not _choice().is_empty():
		_shown.text = Say.pair((_choice()[0] as Callable).call(), _shown.text)
	for y in _keys.size():
		for x in _keys[y].size():
			var b: Button = _keys[y][x]
			var here := Vector2i(x, y) == _at
			b.theme_type_variation = "PickedButton" if here else ("ToggledButton" if _shift and y == _keys.size() - 1 and x == 0 else "SlotButton")


## `done` sends the text off, where the field does something with that.
func _end(done: bool) -> void:
	var line := _line
	_close()
	if not is_instance_valid(line) or line.is_queued_for_deletion() or not line.is_inside_tree():
		return
	if done:
		line.text_submitted.emit(line.text)
	if line.has_meta("type_now") and line.has_focus():
		line.release_focus()


func _close() -> void:
	if is_instance_valid(_root):
		_root.get_parent().queue_free()
		_root = null
	set_meta("nav_off", true)
	Pad.nav.look_again()
