class_name EditorPad
extends ViewPad
## A gamepad in the map editor. The buttons are those of the game, with a meaning of their own here.

const SIZES: Array[int] = [1, 2, 3, 5, 7, 9, 12, 15]
## One tile further.
const NUDGES: Dictionary[String, Vector2i] = {"focus_hud": Vector2i.DOWN, "next_alert": Vector2i.UP, "next_idle": Vector2i.RIGHT, "prev_idle": Vector2i.LEFT}

var _editor: MapEditor


func _init(editor: MapEditor) -> void:
	super(editor.view)
	_editor = editor


func _on_pad() -> void:
	super()
	_editor.layout()


func lost_pad() -> void:
	_editor.toast(Say.t("The gamepad is gone"), false)


func hud_scope() -> Control:
	return _editor._root


func enter_hud(at: Control = null) -> void:
	Pad.nav.in_hud = true
	Pad.nav.look_again()
	Pad.nav.keep()
	for c in Pad.nav.stops(at if at != null else _editor.tools):
		# At the tool in our hand, or whatever comes first.
		if at != null or c is Button and (c as Button).button_pressed:
			Pad.nav.focus(c)
			return


func _process(delta: float) -> void:
	super(delta)
	# Nothing is painted from inside a window.
	if Pad.on and Pad.nav.scope() != null and _painting:
		_paint(false)


var _painting := false


func _paint(yes: bool) -> void:
	_painting = yes
	view.pad_press(yes)


func act(action: String, pressed: bool) -> void:
	if wheel != null:
		_act_wheel(action, pressed)
		return
	if pressed and _painting and action != "pad_select" and not action in NUDGES:
		# Letting go of the brush would go to the wheel.
		_paint(false)
	match action:
		"pad_select":
			_paint(pressed)
		"pad_order" when pressed:
			_editor.pick_up(Vector2i((view.pad_tile() as Vector2).floor()))
		"pad_build" when pressed:
			enter_hud()
		"pad_wheel" when pressed:
			_open_wheel(action, Say.t("Tools"), _tools())
		"pad_box" when pressed:
			_open_wheel(action, Say.t("Brush"), _sizes())
		"pad_windows" when pressed:
			_open_wheel(action, Say.t("Map"), _commands())
		"pad_menu" when pressed:
			_editor.back()
			Pad.nav.look_again()
		"pad_prev_town" when pressed:
			_editor.undo()
		"pad_next_town" when pressed:
			_editor.redo()
		"home" when pressed:
			_editor.fly_home()
		"overlay" when pressed:
			enter_hud(_editor._checks)
		_ when NUDGES.has(action):
			if pressed:
				view.pad_nudge(NUDGES[action])


func _tools() -> Array[Dictionary]:
	var out: Array[Dictionary] = []
	for t in ToolPanel.TOOLS:
		var id := str(t[0])
		var button: Button = _editor.tools._tools[id]
		out.append(_entry(button.icon, str(t[1]), _editor.tools.choose.bind(id), false, _editor.tools.tool == id))
	return out


func _sizes() -> Array[Dictionary]:
	var out: Array[Dictionary] = []
	for n in SIZES:
		var note := Say.n(n, "{n} tile across", "{n} tiles across")
		out.append(_entry("ping" if _editor.tools.round_brush else "grid", str(n), _editor.tools.set_brush.bind(n), false, _editor.tools.size_now == n, note))
	return out


func _commands() -> Array[Dictionary]:
	return [
		_entry("play", Say.t("Try it out"), _editor.try_out), _entry("save", Say.t("Save"), _editor.save, bool(_editor._state["saved"])),
		_entry("check", Say.t("Look at the checks"), enter_hud.bind(_editor._checks)), _entry("workshop/left_right", Say.t("Mirror"), enter_hud.bind(_editor.tools._mirror)),
		_entry("edit", Say.t("Name and description"), _editor.describe), _entry("rotate", Say.t("Make the land anew"), _editor.scramble),
		_entry("help", Say.t("How to draw a map"), func() -> void: _editor._open(EditorHelp.new())), _entry("menu", Say.t("Menu"), _editor.open_menu),
	]


func hints() -> Array[Array]:
	if wheel != null:
		return wheel.hints()
	var press := Say.t("Paint") if _editor.tools.tool in ["ground", "raise", "lower", "growth", "clear"] else Say.t("Put it here")
	if _editor.tools.tool == "river":
		press = Say.t("Hold, move and let go")
	elif _editor.tools.tool == "fill":
		press = Say.t("Fill from here")
	return [["pad_select", press], ["pad_order", Say.t("Take what is here")], ["pad_wheel", Say.t("Tools")], ["pad_box", Say.t("Brush")], ["pad_build", Say.t("All choices")],
		["pad_prev_town", Say.t("Undo")], ["pad_next_town", Say.t("Do it again")], ["pad_windows", Say.t("More")], ["overlay", Say.t("Checks")], [MapPad.NUDGE, Say.t("One tile")]]
