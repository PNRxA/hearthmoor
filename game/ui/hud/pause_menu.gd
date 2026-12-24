class_name PauseMenu
extends Win
## Esc menu. The HUD lets solo games stand still while it is open.

signal leave

var _hud: Hud
## How we are connected to a world that we joined with a code.
var _way: Label


func _init(hud: Hud) -> void:
	super("Hearthmoor", Vector2(360, 460))
	_hud = hud


func build() -> void:
	var v := Ui.vbox(8)
	v.size_flags_vertical = Control.SIZE_EXPAND_FILL
	v.alignment = BoxContainer.ALIGNMENT_CENTER
	v.add_child(_entry(Say.t("Back to the realm"), "play", close, "PrimaryButton"))
	v.add_child(_entry(Say.t("Settings"), "settings", func() -> void: _hud.open_window(SettingsWin.new())))
	v.add_child(_entry(Say.t("How to play"), "help", func() -> void:
		close()
		_hud.toggle_panel("help")))
	if Game.is_hosting() and not _hud.trial_run:
		v.add_child(_invite())
		_offer_online(v)
	elif str((Game.connection() as Dictionary)["way"]) == "code":
		_way = Ui.para("", "Info")
		_way.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		Ui.tip(_way, Say.t("The way to the host\nMost computers can talk to each other directly. Where that is not possible, or somebody hides their IP address, everything goes through a relay, which takes longer."))
		v.add_child(_way)
		_show_way()
		var clock := Timer.new()
		clock.autostart = true
		clock.timeout.connect(_show_way)
		add_child(clock)
	v.add_child(_entry(Say.t("Back to the workshop") if _hud.trial_run else Say.t("Leave to title"), "exit", func() -> void: leave.emit()))
	var solo: bool = Game.is_host() and Game.players().size() <= 1
	var text := Say.t("A steward will look after your realm until you return.")
	if _hud.trial_run:
		text = Say.t("This is only a trial. Nothing that happens here is kept.")
	elif solo:
		text = Say.t("Your world is saved when you leave.")
	elif Game.is_hosting():
		text = Say.t("Leaving closes this world for everyone. It is saved for next time.")
	var note := Ui.para(text)
	note.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	v.add_child(note)
	body.add_child(Ui.scroll(v))


## Opens the running game to friends. Once it is open, copies the address they need.
func _invite() -> Button:
	var b := _entry(Say.t("Open to friends"), "players", Callable())
	var show_address := func() -> void:
		var address: String = Game.host_address()
		b.text = Say.t("Copy: {address}", {address = address})
		b.icon = Ui.icon("copy")
		Ui.tip(b, Say.t("Invite friends\nThey choose Join Game and type {address}", {address = address}))
	if Game.is_open():
		show_address.call()
	else:
		Ui.tip(b, Say.t("Open to friends\nLets others on your network join this world while you play. The world no longer pauses while they are here."))
	b.pressed.connect(func() -> void:
		if Game.is_open():
			DisplayServer.clipboard_set(Game.host_address())
			b.text = Say.t("Copied!")
		elif not str(Game.open_to_friends()).is_empty():
			show_address.call())
	return b


func _offer_online(v: Control) -> void:
	var trouble: String = Game.online_trouble()
	var b := _entry(Say.t("Host online"), "players", func() -> void: _hud.open_window(OnlineWin.new()))
	v.add_child(b)
	if trouble.is_empty():
		Ui.tip(b, Say.t("Host online\nFriends anywhere can join this world with a code."))
		if str((Game.online() as Dictionary)["status"]) != "off":
			b.text = Say.t("Code and guests")
		return
	b.disabled = true
	Ui.tip(b, Say.t("Host online") + "\n" + trouble)


func _show_way() -> void:
	var c: Dictionary = Game.connection()
	var hidden := OnlineWin.host_hides()
	_way.text = OnlineWin.way_text(str(c["route"]), int(c["ping_ms"])) + ("" if hidden.is_empty() else "\n" + hidden)


func _entry(text: String, icon_id: String, action: Callable, variation := "") -> Button:
	var b := Ui.button(text, icon_id, action, variation)
	b.alignment = HORIZONTAL_ALIGNMENT_LEFT
	return b
