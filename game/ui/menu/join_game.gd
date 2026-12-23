class_name JoinGame
extends Win
## The way into somebody else's world: with a code that they have sent, or by the address of a server.

const LABEL := 76.0

var _menu: MainMenu
var _tabs: Segments
var _pages: Dictionary = {}
var _code: LineEdit
var _address: LineEdit
var _password: LineEdit
var _ruler: LineEdit
## What is in the field for the code at first.
var _first_code := ""


func _init(menu: MainMenu, code := "") -> void:
	super("Join Game", Vector2(780, 470))
	_menu = menu
	_first_code = code


func build() -> void:
	# Side by side, or one below the other where large letters leave no room for that.
	var cols := BoxContainer.new()
	cols.vertical = Ui.screen().x < Ui.em(640.0)
	cols.add_theme_constant_override("separation", 16)
	var left := Ui.vbox(8)
	left.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var trouble: String = Game.online_trouble()
	_tabs = Segments.new(4)
	var with_code := _tabs.add("code", "With a code", "", "With a code\nA friend who hosts their world online has sent you one.", "TabButton")
	_tabs.add("address", "By address", "", "By address\nFor servers that are always there, and for worlds that are open in your own network.", "TabButton")
	_tabs.picked.connect(_turn)
	left.add_child(_tabs)
	left.add_child(_code_page())
	left.add_child(_address_page(trouble))
	_password = Form.line("", "If it has one")
	_password.secret = true
	left.add_child(Form.row("Password", _password, LABEL))
	_ruler = Form.line(Settings.text("name"), "Your name", 24)
	left.add_child(Form.row("Ruler", _ruler, LABEL))
	for e: LineEdit in [_code, _address, _password, _ruler]:
		e.text_submitted.connect(func(_t: String) -> void: _join())
	cols.add_child(left)
	var right := Ui.vbox(6)
	right.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	right.size_flags_stretch_ratio = 1.42
	right.add_child(Ui.label("Your people, if you found a realm", "Muted"))
	var picker := CulturePicker.new()
	picker.size_flags_vertical = Control.SIZE_EXPAND_FILL
	right.add_child(picker)
	cols.add_child(right)
	body.add_child(Ui.scroll(cols))
	var go := Ui.button("Join", "", _join, "PrimaryButton")
	go.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	go.custom_minimum_size.x = 180
	body.add_child(go)
	if not trouble.is_empty():
		with_code.disabled = true
		Ui.tip(with_code, "With a code\n%s" % trouble)
	# Like the last time.
	var by_address: bool = not Settings.recent_servers.is_empty() and not Settings.recent_servers[0].has("code")
	_turn("address" if not trouble.is_empty() or by_address and _first_code.is_empty() else "code")


func _code_page() -> Control:
	var v := Ui.vbox(8)
	_pages["code"] = v
	var last := _recent(true)
	_code = Form.line(_first_code if last.is_empty() or not _first_code.is_empty() else str(last[0]["address"]), "Like 7K3M-QX9D", 20)
	_code.text_changed.connect(func(text: String) -> void:
		var at := _code.caret_column
		_code.text = text.to_upper()
		_code.caret_column = at)
	v.add_child(Form.row("Code", _code, LABEL))
	v.add_child(OnlineWin.hide_box())
	_list(v, last)
	return v


func _address_page(trouble: String) -> Control:
	var v := Ui.vbox(8)
	_pages["address"] = v
	if not trouble.is_empty():
		v.add_child(Ui.para(trouble))
	var last := _recent(false)
	_address = Form.line("" if last.is_empty() else str(last[0]["address"]), "host or host:port")
	v.add_child(Form.row("Address", _address, LABEL))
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
	into.add_child(Ui.label("Recent", "Muted"))
	for s in servers:
		into.add_child(_row(s))


func _row(s: Dictionary) -> Control:
	var address := str(s.get("address", ""))
	var server := str(s.get("name", ""))
	var b := Ui.button(address if server.is_empty() else "%s  (%s)" % [server, address], "", func() -> void:
		(_code if s.has("code") else _address).text = address
		_join(), "CardButton")
	b.alignment = HORIZONTAL_ALIGNMENT_LEFT
	b.clip_text = true
	b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var row := Ui.hbox(4, [b])
	var bin := Ui.button("", "trash", func() -> void:
		Settings.forget_server(address)
		row.queue_free(), "SmallButton")
	Ui.tip(bin, "Forget this server")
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
	if not _ruler.text.strip_edges().is_empty():
		Settings.put("name", _ruler.text.strip_edges())
	if by_code:
		_menu.join_code.emit(where, _password.text)
	else:
		_menu.join_server.emit(where, _password.text)
