class_name Win
extends Control
## A window: wooden frame, ribbon title, close button and a parchment page. Put content in `body`.

signal closed

const RIBBON_RISE := 12.0

var title := ""
var preferred := Vector2(900, 560)
var closable := true
var body: VBoxContainer
var _ribbon: Label
var _built := false
var _glide: Tween


func _init(window_title := "", window_size := Vector2(900, 560)) -> void:
	title = window_title
	preferred = window_size
	mouse_filter = Control.MOUSE_FILTER_STOP
	add_to_group(Navigator.SCOPE)
	body = Ui.vbox(8)


func _ready() -> void:
	var wood := Panel.new()
	wood.add_theme_stylebox_override("panel", Ui.panel("wood"))
	wood.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	wood.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(wood)
	var page := Ui.box("PagePanel", body)
	page.theme = Ui.page_theme
	page.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 22)
	page.offset_top = 28
	add_child(page)
	var ribbon := Ui.box("RibbonPanel")
	ribbon.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_ribbon = Ui.label(title, "Head")
	_ribbon.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	ribbon.add_child(_ribbon)
	ribbon.set_anchors_and_offsets_preset(Control.PRESET_CENTER_TOP)
	ribbon.grow_horizontal = Control.GROW_DIRECTION_BOTH
	ribbon.offset_top = -RIBBON_RISE
	add_child(ribbon)
	if closable:
		var x := Ui.button("", "close", close, "IconButton")
		x.set_anchors_and_offsets_preset(Control.PRESET_TOP_RIGHT)
		x.grow_horizontal = Control.GROW_DIRECTION_BEGIN
		x.offset_right = 2
		x.offset_top = -4
		Ui.tip(x, Ui.keyed.bind(Say.t("Close") + "\n[color=#c2ad98]{back}[/color]"))
		add_child(x)
	_built = true
	Ui.scale_changed.connect(fit)
	Pad.changed.connect(fit)
	fit()
	build()
	open_anim()


## Override to add content to `body`.
func build() -> void:
	pass


## Room the window may use; HUD panels leave the top bar free.
func area() -> Rect2:
	var s := Ui.screen()
	return Rect2(8, 18, s.x - 16, s.y - 26 - HintBar.room())


func fit() -> void:
	var a := area()
	# Larger letters need more room, as long as there is some.
	size = (preferred * Settings.num("text_size")).min(a.size).round()
	move_to((a.position + (a.size - size) * 0.5).round())


## Goes to its place, also when that changes while it is still on its way there.
func move_to(to: Vector2) -> void:
	if _glide != null and _glide.is_running():
		_glide.kill()
	position = to


func set_title(text: String) -> void:
	title = text
	if _ribbon != null:
		_ribbon.text = text


func open_anim() -> void:
	Sound.play("ui_open")
	accessibility_name = title
	if Settings.on("reduced_motion"):
		return
	var to := position
	modulate.a = 0.0
	position = to + Vector2(0, 14)
	create_tween().set_trans(Tween.TRANS_CUBIC).set_ease(Tween.EASE_OUT).tween_property(self, "modulate:a", 1.0, 0.12)
	_glide = create_tween().set_trans(Tween.TRANS_CUBIC).set_ease(Tween.EASE_OUT)
	_glide.tween_property(self, "position", to, 0.18)


func close() -> void:
	Sound.play("ui_close")
	Ui.hide_tip()
	closed.emit()
