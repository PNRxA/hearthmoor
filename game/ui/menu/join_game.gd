class_name JoinGame
extends Win
## Address, password and the servers joined before.

var _menu: MainMenu
var _address: LineEdit
var _password: LineEdit
var _ruler: LineEdit


func _init(menu: MainMenu) -> void:
	super("Join Game", Vector2(780, 440))
	_menu = menu


func build() -> void:
	var cols := Ui.hbox(16)
	var left := Ui.vbox(8)
	left.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	left.add_child(Ui.label("Where to?", "Head"))
	var last := str(Settings.recent_servers[0].get("address", "")) if not Settings.recent_servers.is_empty() else ""
	_address = Form.line(last, "host or host:port")
	left.add_child(Form.row("Address", _address, 76))
	_password = Form.line("", "If it has one")
	_password.secret = true
	left.add_child(Form.row("Password", _password, 76))
	_ruler = Form.line(Settings.text("name"), "Your name", 24)
	left.add_child(Form.row("Ruler", _ruler, 76))
	for e: LineEdit in [_address, _password, _ruler]:
		e.text_submitted.connect(func(_t: String) -> void: _join())
	if not Settings.recent_servers.is_empty():
		left.add_child(Ui.label("Recent", "Muted"))
		for s in Settings.recent_servers:
			left.add_child(_recent(s))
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
	_address.grab_focus.call_deferred()


func _recent(s: Dictionary) -> Control:
	var address := str(s.get("address", ""))
	var server := str(s.get("name", ""))
	var b := Ui.button(address if server.is_empty() else "%s  (%s)" % [server, address], "", func() -> void:
		_address.text = address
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
	var address := _address.text.strip_edges()
	if address.is_empty():
		_address.grab_focus()
		Ui.flash(_address, Color(1.6, 0.8, 0.8))
		Sound.play("ui_error")
		return
	if not _ruler.text.strip_edges().is_empty():
		Settings.put("name", _ruler.text.strip_edges())
	_menu.join_server.emit(address, _password.text)
