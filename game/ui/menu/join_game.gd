class_name JoinGame
extends Win
## The way into somebody else's world: with a code that they have sent, or by the address of a server.

const LABEL := 76.0
## As long as a code can get with spaces and dashes in it.
const CODE_LENGTH := 12

var _menu: MainMenu
var _tabs: Segments
var _pages: Dictionary = {}
var _code: LineEdit
var _hide: CheckBox
## Under it, when it is not ours to choose.
var _hidden: Label
var _address: LineEdit
var _password: LineEdit
var _ruler: LineEdit
## What is in the fields for the code and the password at first.
var _first_code := ""
var _first_password := ""


func _init(menu: MainMenu, code := "", password := "") -> void:
	super(Say.t("Join Game"), Vector2(780, 470))
	_menu = menu
	_first_code = code
	_first_password = password


func build() -> void:
	# Side by side, or one below the other where large letters leave no room for that.
	var cols := BoxContainer.new()
	cols.vertical = Ui.screen().x < Ui.em(640.0)
	cols.add_theme_constant_override("separation", 16)
	var left := Ui.vbox(8)
	left.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var trouble: String = Game.online_trouble()
	_tabs = Segments.new(4)
	var with_code := _tabs.add("code", Say.t("With a code"), "", Say.t("With a code\nA friend who hosts their world online has sent you one."), "TabButton")
	_tabs.add("address", Say.t("By address"), "", Say.t("By address\nFor servers that are always there, and for worlds that are open in your own network."), "TabButton")
	_tabs.picked.connect(func(id: String) -> void:
		Settings.put("join_by", id)
		_turn(id))
	left.add_child(_tabs)
	left.add_child(_code_page())
	left.add_child(_address_page(trouble))
	_password = Form.line(_first_password, Say.t("If it has one"))
	_password.secret = true
	left.add_child(Form.row(Say.t("Password"), _password, LABEL))
	_ruler = Form.line(Settings.text("name"), Say.t("Your name"), 24)
	left.add_child(Form.row(Say.t("Ruler"), _ruler, LABEL))
	for e: LineEdit in [_code, _address, _password, _ruler]:
		e.text_submitted.connect(func(_t: String) -> void: _join())
	cols.add_child(left)
	var right := Ui.vbox(6)
	right.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	right.size_flags_stretch_ratio = 1.42
	right.add_child(Ui.label(Say.t("Your people, if you found a realm"), "Muted"))
	var picker := CulturePicker.new()
	picker.size_flags_vertical = Control.SIZE_EXPAND_FILL
	right.add_child(picker)
	cols.add_child(right)
	body.add_child(Ui.scroll(cols))
	var go := Ui.button(Say.t("Join"), "", _join, "PrimaryButton")
	go.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	go.custom_minimum_size.x = 180
	body.add_child(go)
	if not trouble.is_empty():
		with_code.disabled = true
		Ui.tip(with_code, Say.t("With a code") + "\n" + trouble)
	# Like the last time. Before there were codes, only the servers tell.
	var by_address := Settings.text("join_by") == "address"
	if Settings.text("join_by").is_empty():
		by_address = not Settings.recent_servers.is_empty() and not Settings.recent_servers[0].has("code")
	_turn("address" if not trouble.is_empty() or by_address and _first_code.is_empty() else "code")


func _code_page() -> Control:
	var v := Ui.vbox(8)
	_pages["code"] = v
	# Empty, or what is pasted would be stuck to what is there. Old codes are in the list below. There is room for the whole message in
	# which a friend has sent theirs.
	_code = Form.line(_first_code, Say.t("Like 7K3M-QX9D"), 1000)
	_code.set_meta("latin", true)
	_code.secret = Settings.on("hide_codes")
	_code.text_changed.connect(_on_code_typed)
	v.add_child(Form.row(Say.t("Code"), _code, LABEL))
	_hide = OnlineWin.hide_mine()
	_hidden = Ui.para("", "Muted")
	_hidden.visible = false
	v.add_child(Ui.vbox(0, [_hide, _hidden]))
	_list(v, _recent(true))
	return v


## The window stays behind the news about connecting until the lobby is there. A host who hides everyone's address decides that for us as
## well, but for this one time: our own choice stays as it is, and is back if nothing comes of it.
func _process(_delta: float) -> void:
	var text := OnlineWin.host_hides()
	if text == _hidden.text:
		return
	_hidden.text = text
	_hidden.visible = not text.is_empty()
	_hide.disabled = _hidden.visible
	_hide.set_pressed_no_signal(_hidden.visible or Settings.on("hide_ip_joining"))


## Finds the code in a message that has been pasted.
func _on_code_typed(text: String) -> void:
	var at := _code.caret_column
	if text.length() > CODE_LENGTH:
		var found: String = Game.find_code(text)
		if not found.is_empty():
			_code.text = found
			_code.caret_column = found.length()
	else:
		_code.text = text.to_upper()
		_code.caret_column = at


func _address_page(trouble: String) -> Control:
	var v := Ui.vbox(8)
	_pages["address"] = v
	if not trouble.is_empty():
		v.add_child(Ui.para(trouble))
	var last := _recent(false)
	_address = Form.line("" if last.is_empty() else str(last[0]["address"]), Say.t("host or host:port"))
	_address.set_meta("latin", true)
	v.add_child(Form.row(Say.t("Address"), _address, LABEL))
	_list(v, last)
	return v


func _turn(id: String) -> void:
	_tabs.select(id)
	for k: String in _pages:
		(_pages[k] as Control).visible = k == id
	(_code if id == "code" else _address).grab_focus.call_deferred()


func _recent(codes: bool) -> Array[Dictionary]:
	return Settings.recent_servers.filter(func(s: Dictionary) -> bool: return s.has("code") == codes)


func _list(into: Control, servers: Array[Dictionary]) -> void:
	if servers.is_empty():
		return
	into.add_child(Ui.label(Say.t("Recent"), "Muted"))
	for s in servers:
		into.add_child(_row(s))


func _row(s: Dictionary) -> Control:
	var address := str(s.get("address", ""))
	var server := str(s.get("name", ""))
	var text := address if server.is_empty() else "%s  (%s)" % [server, address]
	if s.has("code") and Settings.on("hide_codes"):
		text = Say.t("A server whose code is covered") if server.is_empty() else server
	var b := Ui.button(text, "", func() -> void:
		(_code if s.has("code") else _address).text = address
		_join(), "CardButton")
	b.alignment = HORIZONTAL_ALIGNMENT_LEFT
	Ui.clip(b)
	b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var row := Ui.hbox(4, [b])
	var bin := Ui.button("", "trash", func() -> void:
		Settings.forget_server(address)
		row.queue_free(), "SmallButton")
	Ui.tip(bin, Say.t("Forget this server"))
	row.add_child(bin)
	return row


func _join() -> void:
	var by_code := _tabs.selected == "code"
	var field := _code if by_code else _address
	var where := field.text.strip_edges()
	if where.is_empty():
		field.grab_focus()
		Ui.flash(field, Color(1.6, 0.8, 0.8))
		Sound.play("ui_error")
		return
	Settings.put("join_by", _tabs.selected)
	if not by_code and str(Game.online_trouble()).is_empty() and _is_code(where):
		by_code = true
		where = Game.find_code(where)
	if not _ruler.text.strip_edges().is_empty():
		Settings.put("name", _ruler.text.strip_edges())
	if by_code:
		_menu.join_code.emit(where, _password.text)
	else:
		_menu.join_server.emit(where, _password.text)


## Whether this can only be meant as a code, although it is in the field for an address. Computers have names like "game-host", which
## could be a code as well: a code has a digit, or is in capitals as we write it.
static func _is_code(text: String) -> bool:
	if str(Game.find_code(text)).is_empty():
		return false
	if text.contains(" "):
		return true
	return not text.contains(".") and not text.contains(":") and (text == text.to_upper() or RegEx.create_from_string("[0-9]").search(text) != null)
