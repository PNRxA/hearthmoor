class_name PlacementTip
extends PanelContainer
## Follows the cursor while placing: whether the spot is fine, why not, and what it would yield.

var _icon: TextureRect
var _reason: Label
var _detail: Label


var _view: Node2D
## Says nothing where all is well.
var quiet := false


func _init(world_view: Node2D) -> void:
	_view = world_view
	_view.placement_info.connect(_on_info)
	_view.mode_changed.connect(func(mode: String) -> void:
		if mode.is_empty():
			visible = false
			set_process(false))


func _ready() -> void:
	theme_type_variation = "TipPanel"
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_icon = Ui.img(null, 16)
	_reason = Ui.label("")
	_detail = Ui.label("", "Muted")
	add_child(Ui.vbox(0, [Ui.hbox(6, [_icon, _reason]), _detail]))
	visible = false
	set_process(false)


func _on_info(valid: bool, reason: String, detail: String) -> void:
	_icon.texture = Ui.icon("check" if valid else "cross")
	_reason.text = reason if not reason.is_empty() else (Say.t("Good spot") if valid else Say.t("Not here"))
	_reason.theme_type_variation = "Good" if valid else "Bad"
	_detail.text = detail
	_detail.visible = not detail.is_empty()
	visible = not (quiet and valid)
	set_process(visible)
	reset_size()


func _process(_delta: float) -> void:
	# With a gamepad there is no pointer, but the same place on the map.
	var here: Vector2 = _view.pad_screen() / Settings.num("ui_scale") if Pad.on else (get_parent() as Control).get_local_mouse_position()
	var at := here + (Vector2(40, 34) if Pad.on else Vector2(22, 26))
	var s := Ui.screen()
	position = at.min(s - size - Vector2(6, 6)).round()
