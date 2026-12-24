class_name ConnectOverlay
extends Control
## Covers the menu while loading, or sits on top of a running game while the connection is being restored.

signal cancelled

# translate
const TIPS := [
	"Wells and shrines turn huts into cottages. Cottages pay more tax.",
	"A steward keeps your realm running while you are away. It never starts wars.",
	"Farms love meadows and autumn. Fill your stores before winter.",
	"Lumber camps work best with at least fourteen trees in reach.",
	"Culture pushes your borders outward. Monuments are a steady source.",
	"Spears stop cavalry, cavalry catches archers, archers thin out infantry.",
	"<<Hold Shift and click|Use the second button on>> a technology to plan several ahead.",
	"Scouts can explore on their own. Ruins often hide something useful.",
	"Tools make every workplace faster for as long as you have some in store.",
	"A caravan earns more the further it travels.",
	"Trade ships sail from dock to dock. The longer the voyage, the better it pays.",
	"Damaged ships are mended beside a Dock or Shipyard.",
	"Islands are rich in ore and gold. Take settlers there in a Transport Cog.",
	"The Workshop on the title screen is where you draw maps of your own and share them.",
	"Roads let everyone move faster, and bridges cross the shallows.",
	"Harsh taxes fill the treasury and empty the houses.",
	"<<Click a message on the right|Press up on the D-pad>> to fly to where it happened.",
	"<<Press {chat} to chat and Tab to choose who hears you.|Chat is on the wheel of windows. You can choose who hears you.>>",
]

var _title: Label
var _tip: Label
## What the host has decided about addresses.
var _hidden: Label
var _dim: ColorRect
var _backdrop: Backdrop
var _cancel: Button
var _spin: TextureRect
var _timer: Timer
var _fade: Tween
var _over_game := false


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_STOP
	add_to_group(Navigator.SCOPE)
	_dim = ColorRect.new()
	_dim.color = Color(Ui.INK, 0.55)
	_dim.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_dim.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_dim)
	var v := Ui.vbox(8)
	v.custom_minimum_size.x = 420
	_spin = Ui.img(Ui.icon("time"), 32)
	_spin.pivot_offset = Vector2(16, 16)
	_title = Ui.label("", "Head")
	var row := Ui.hbox(10, [_spin, _title])
	row.alignment = BoxContainer.ALIGNMENT_CENTER
	v.add_child(row)
	_tip = Ui.para("", "Muted")
	_tip.custom_minimum_size = Vector2(400, 44)
	_tip.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_tip.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	v.add_child(_tip)
	_hidden = Ui.para("", "Info")
	_hidden.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_hidden.visible = false
	v.add_child(_hidden)
	_cancel = Ui.button(Say.t("Cancel"), "", func() -> void: cancelled.emit())
	_cancel.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	v.add_child(_cancel)
	var p := Ui.box("TipPanel", v)
	p.set_anchors_and_offsets_preset(Control.PRESET_CENTER)
	p.grow_horizontal = Control.GROW_DIRECTION_BOTH
	p.grow_vertical = Control.GROW_DIRECTION_BOTH
	add_child(p)
	_timer = Timer.new()
	_timer.wait_time = 6.0
	_timer.timeout.connect(_next_tip)
	add_child(_timer)
	visible = false


## `reason` is shown first, before the tips take over.
func open(text: String, over_game: bool, reason := "") -> void:
	_title.text = text
	_dim.color.a = 0.35 if over_game else 0.55
	_cancel.text = Say.t("Leave") if over_game else Say.t("Cancel")
	_over_game = over_game
	if visible:
		return
	visible = true
	_next_tip()
	if not reason.is_empty():
		_tip.text = reason
	_timer.start()
	modulate.a = 0.0
	# Most drops mend within a moment, and then nobody needs to see this.
	_fade = create_tween()
	_take_input(not over_game)
	if over_game:
		_fade.tween_interval(0.7)
		_fade.tween_callback(_take_input.bind(true))
	_fade.tween_property(self, "modulate:a", 1.0, 0.2)
	if Settings.on("reduced_motion"):
		return
	var t := _spin.create_tween().set_loops()
	t.tween_property(_spin, "rotation", PI, 0.3).set_delay(0.6)
	t.tween_property(_spin, "rotation", TAU, 0.3).set_delay(0.6)
	t.tween_callback(func() -> void: _spin.rotation = 0.0)
	set_meta("tween", t)


## Whether the host hides everyone's address is known a moment after we have begun to look for them. What the world is made of may
## have to come from the server first.
func _process(_delta: float) -> void:
	if not visible:
		return
	_hidden.text = OnlineWin.host_hides()
	_hidden.visible = not _hidden.text.is_empty()
	var f: Dictionary = Game.fetching()
	if not f.is_empty():
		_title.text = Say.t("Fetching what this world needs")
		_tip.text = Say.t("{name}: {done} of {all}", {name = f["name"], done = LobbyWin.size_text(int(f["got"])), all = LobbyWin.size_text(int(f["of"]))})


## Nobody can press what they cannot see. And what appears over a running game is never answered by a press meant for the map.
func _take_input(yes: bool) -> void:
	_cancel.mouse_filter = Control.MOUSE_FILTER_STOP if yes else Control.MOUSE_FILTER_IGNORE
	if yes:
		remove_meta("nav_off")
		Navigator.unasked(self)
	else:
		set_meta("nav_off", true)
	Pad.nav.look_again()


## Back gives up on a server, but never walks out of a game: that takes the button.
func pad_action(action: String, pressed: bool) -> bool:
	if action != "back":
		return false
	if pressed and not _over_game:
		cancelled.emit()
	return true


func close() -> void:
	if not visible:
		return
	visible = false
	_fade.kill()
	_timer.stop()
	if has_meta("tween"):
		(get_meta("tween") as Tween).kill()
	_spin.rotation = 0.0


func _next_tip() -> void:
	_tip.text = Ui.keyed(Say.known(str(TIPS.pick_random())))
