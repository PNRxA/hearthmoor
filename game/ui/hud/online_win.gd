class_name OnlineWin
extends Win
## Our world on the internet: the code that friends type, who has come in with it, and the way back out.

## What everybody should know before they host, wherever they do it.
# translate
const PRIVACY := "You and your guests can find out each other's IP address, and the game may ask your router to open a port (UPnP), so that you can connect directly. If you do not want that, hide your address."
## In place of a code that is covered.
const COVER := "\u2022\u2022\u2022\u2022-\u2022\u2022\u2022\u2022"
## Seconds between two looks at how it is going.
const EVERY := 0.5

## Says how hosting is going, see `online` of the bridge. Tests put their own in its place.
var ask := func() -> Dictionary: return Game.online()
var _state: Label
var _code_row: Control
var _code: Label
var _copy: Button
var _cover: Button
var _privacy: Label
var _open: CheckBox
var _message: Label
var _shut: Button
var _guests: VBoxContainer
var _guests_head: Label
var _hide: Control
var _go: Button
var _stop: Button
## The parts of each guest's row, by id.
var _rows: Dictionary = {}
## As the host last wanted it, for as long as the game runs. The setting for those who stream decides at first, and covers the code
## again whenever the window is opened.
static var _covered := false
## Somebody has been here since the window was opened.
var _had_guests := false
## Which guest the host is being asked about, before they are removed.
var _sure := ""


func _init() -> void:
	super(Say.t("Host online"), Vector2(560, 470))
	_covered = _covered or Settings.on("hide_codes")


func build() -> void:
	var v := Ui.vbox(8)
	_state = Ui.para("", "Ink")
	_state.accessibility_live = AccessibilityServer.LIVE_POLITE
	v.add_child(_state)
	# Every letter counts, so not the one for titles.
	_code = Ui.label("", "InkHead")
	_code.add_theme_font_size_override("font_size", Ui.font_px(48))
	_code.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_code.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_copy = Ui.button(Say.t("Copy"), "copy", _copy_code, "PrimaryButton")
	_copy.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	Ui.tip(_copy, Say.t("Copy the code\nSend it to your friends. They choose Join Game and type it."))
	_cover = Ui.button(Say.t("Hide"), "", func() -> void:
		_covered = not _covered
		_refresh())
	_cover.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	Ui.tip(_cover, Say.t("Cover the code\nFor when others can see your screen. You can still copy it. In the settings you can have it covered from the start."))
	_code_row = Ui.box("CardPanel", Ui.hbox(8, [_code, _cover, _copy]))
	v.add_child(_code_row)
	_privacy = Ui.para("", "Muted")
	v.add_child(_privacy)
	_message = Ui.para("", "Bad")
	_message.accessibility_live = AccessibilityServer.LIVE_POLITE
	v.add_child(_message)
	_shut = Ui.button(Say.t("Let nobody else in"), "", func() -> void:
		Game.set_online_open(false)
		_say("")
		_refresh())
	_shut.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	v.add_child(_shut)
	_open = Form.check(Say.t("Let new guests in"), true)
	Ui.tip(_open, Say.t("Let new guests in\nWhile this is off, the code lets nobody in. Whoever is here already stays."))
	_open.toggled.connect(func(on: bool) -> void: Game.set_online_open(on))
	v.add_child(_open)
	_guests_head = Ui.label(Say.t("Guests"), "Head")
	v.add_child(_guests_head)
	_guests = Ui.vbox(4)
	v.add_child(_guests)
	_hide = hide_choice()
	v.add_child(_hide)
	body.add_child(Ui.scroll(v))
	_go = Ui.button(Say.t("Host online"), "players", _start, "PrimaryButton")
	_stop = Ui.button(Say.t("Stop hosting online"), "", func() -> void:
		Game.stop_online()
		_say("")
		_refresh())
	Ui.tip(_stop, Say.t("Stop hosting online\nGuests who came with the code have to leave. You play on."))
	for b: Button in [_go, _stop]:
		b.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
		body.add_child(b)
	_say("")
	_refresh()
	var clock := Timer.new()
	clock.wait_time = EVERY
	clock.autostart = true
	clock.timeout.connect(_refresh)
	add_child(clock)


## For those who are about to host. It goes for everybody who comes, which they should know.
static func hide_choice() -> Control:
	var box := hide_box("hide_ip_hosting", Say.t("Hide my IP address (slower)\nPlayers who meet with a code can find out each other's IP address, because their computers talk to each other directly. The game may also ask your router to open a port for that.\nWith this on, you and your guests cannot find out each other's address, and no port is opened: everything goes through a relay instead, which is slower. Your friends need not do anything for that. The server that knows the codes sees all addresses in any case."))
	var too := Ui.para(Say.t("Your friends' addresses are hidden too."), "Muted")
	too.visible = box.button_pressed
	box.toggled.connect(func(on: bool) -> void: too.visible = on)
	return Ui.vbox(0, [box, too])


## For those who are about to join.
static func hide_mine() -> CheckBox:
	return hide_box("hide_ip_joining", Say.t("Hide my IP address (slower)\nPlayers who meet with a code can find out each other's IP address, because their computers talk to each other directly. The game may also ask your router to open a port for that.\nWith this on, the host cannot find out your address, and no port is opened: everything goes through a relay instead, which is slower. You may still find out theirs. If the host hides everyone's address, yours is hidden without this as well. The server that knows the codes sees your address in any case."))


## Hosting and joining have a setting each.
static func hide_box(setting: String, tip: String) -> CheckBox:
	var c := Form.check(Say.t("Hide my IP address (slower)"), Settings.on(setting))
	Ui.tip(c, tip)
	c.toggled.connect(func(on: bool) -> void: Settings.put(setting, on))
	return c


## What guests should know about a world that they are joining or in, or "". It is not a choice of theirs.
static func host_hides() -> String:
	return Say.t("This host hides everyone's IP address.") if bool((Game.connection() as Dictionary)["host_hides"]) else ""


## How a guest and a host reach each other.
static func way_text(route: String, ping: int) -> String:
	match route:
		"direct":
			return Say.t("Connected directly, {ping} ms", {ping = int(ping)})
		"relayed":
			return Say.t("Connected through a relay, {ping} ms", {ping = int(ping)})
	return Say.t("Looking for the way")


## One letter at a time, or a screen reader would try to pronounce it.
static func spelled(code: String) -> String:
	return Say.t("The code is {code}", {code = ", ".join(code.replace("-", "").split(""))})


func _start() -> void:
	var trouble: String = Game.host_online(Settings.on("hide_ip_hosting"))
	_say(trouble)
	_refresh()


func _copy_code() -> void:
	DisplayServer.clipboard_set(str((ask.call() as Dictionary)["code"]))
	_copy.text = Say.t("Copied")
	await get_tree().create_timer(1.5).timeout
	if is_instance_valid(_copy):
		_copy.text = Say.t("Copy")


## Something went wrong, or "". With `offer` there is something to be done about it.
func _say(text: String, offer := false) -> void:
	_message.text = text
	_message.visible = not text.is_empty()
	_shut.visible = offer


func _refresh() -> void:
	var o: Dictionary = ask.call()
	var status := str(o["status"])
	var code := str(o["code"])
	var on := status != "off"
	match status:
		"off":
			_state.text = Say.t("Your world is not online. Host it, and friends anywhere can join you with a code. While they are here, the world does not pause.") + "\n" + Say.known(PRIVACY)
		"starting":
			_state.text = Say.t("Asking for a code for your world.")
		"online":
			_state.text = Say.t("Your world is online. Friends choose Join Game and type this code:")
		"retrying":
			_state.text = str(o["reason"]) + "\n" + Say.t("Your game keeps trying by itself. Guests who are here can play on, but nobody new can come in for now.")
		_:
			_state.text = str(o["reason"])
	_state.theme_type_variation = "Bad" if status == "failed" else ("Amber" if status == "retrying" else "Ink")
	_code_row.visible = on and not code.is_empty()
	var shown := COVER if _covered else code
	if _code.text != shown:
		_code.text = shown
		_code.accessibility_name = Say.t("The code is covered") if _covered else spelled(code)
	# translators: a button that uncovers the code, or covers it
	_cover.text = Say.t("Show") if _covered else Say.t("Hide")
	_cover.accessibility_name = Say.t("Show the code") if _covered else Say.t("Hide the code")
	_privacy.visible = on and status != "failed"
	_privacy.text = Say.t("You and your guests cannot find out each other's IP address. Everything goes through a relay.") if bool(o["hidden"]) else Say.t("You and your guests can find out each other's IP address. To prevent that, stop hosting, choose \"Hide my IP address (slower)\" and host again.")
	_open.visible = on and status != "failed"
	_open.set_pressed_no_signal(bool(o["open"]))
	_hide.visible = not on
	_go.visible = not on or status == "failed"
	_go.text = Say.t("Try again") if on else Say.t("Host online")
	_stop.visible = on
	_guests_head.visible = on
	_guests.visible = on
	_fill(o["guests"] as Array)


## Rows stay as long as their guest does, so that nobody loses the button they are about to press.
func _fill(guests: Array) -> void:
	var here: Array = guests.map(func(g: Dictionary) -> String: return str(g["id"]))
	_had_guests = _had_guests or not here.is_empty()
	if here.is_empty():
		# Its row is like that of a guest, and stays as long as nobody is here.
		here = ["nobody"]
	for id: String in _rows.keys():
		if not here.has(id):
			(_rows[id][0] as Control).queue_free()
			_rows.erase(id)
	for g: Dictionary in guests:
		var id := str(g["id"])
		if not _rows.has(id):
			_add(id)
		var players: Array = g["players"]
		var row: Array = _rows[id]
		var names := Say.many(players.map(func(p: Dictionary) -> String: return str(p["name"])))
		var who := Say.t("Somebody who is still arriving") if players.is_empty() else names
		var gone := bool(g["gone"])
		(row[1] as Label).text = who if players.is_empty() else "\n".join(players.map(describe.bind(gone)))
		(row[2] as Label).text = Say.t("Has left, but can come back") if gone else way_text(str(g["route"]), int(g["ping_ms"]))
		var bin: Button = row[3]
		bin.text = Say.t("Really remove?") if _sure == id else Say.t("Remove")
		bin.accessibility_name = Say.t("Really remove: {name}", {name = who}) if _sure == id else Say.t("Remove: {name}", {name = who})
	if here[0] == "nobody" and not _rows.has("nobody"):
		_rows["nobody"] = [Ui.para(Say.t("Nobody is here at the moment.") if _had_guests else Say.t("Nobody has come in yet. If a friend cannot join, their game may be older than yours. Then they have to update it."))]
		_guests.add_child(_rows["nobody"][0] as Control)


## Names in a world are unique, and the realm helps to tell who is who.
static func describe(p: Dictionary, gone := false) -> String:
	if str(p["realm"]).is_empty():
		return str(p["name"]) if gone else Say.t("{name}, at the door", {name = p["name"]})
	return Say.t("{name}, ruler of {realm}", {name = p["name"], realm = p["realm"]})


func _add(id: String) -> void:
	var name := Ui.para("")
	var way := Ui.label("", "Muted")
	Ui.clip(way)
	var bin := Ui.button(Say.t("Remove"), "", _remove.bind(id), "SmallButton")
	bin.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	bin.set_meta("nav_id", "remove " + id)
	Ui.tip(bin, Say.t("Remove this guest\nThey have to leave at once, if they are still here, and lose their seat, also on your own throne if you shared it. The code changes so that they cannot come back with it, and their game is not let in again while this world is open. Everybody else stays."))
	var text := Ui.vbox(0, [name, way])
	text.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var row := Ui.box("CardPanel", Ui.hbox(8, [text, bin]))
	_guests.add_child(row)
	_rows[id] = [row, name, way, bin]


func _remove(id: String) -> void:
	if _sure != id:
		_sure = id
		_refresh()
		return
	_sure = ""
	_removed(Game.remove_guest(id))


## Says what has become of it, see `remove_guest` of the bridge.
func _removed(result: Dictionary) -> void:
	var trouble := str(result["trouble"])
	if trouble.is_empty() or not bool(result["removed"]):
		_say(trouble)
	else:
		_say(trouble + "\n" + Say.t("The guest is gone, but the code is still the same, and they could come back with it as somebody new."), bool((ask.call() as Dictionary)["open"]))
	_refresh()
