class_name OnlineChoice
extends VBoxContainer
## Whether a world that is about to be opened goes online at once, and what that tells others about us.

var _box: CheckBox


func _init() -> void:
	add_theme_constant_override("separation", 4)
	var trouble: String = Game.online_trouble()
	_box = Form.check(Say.t("Host online"), false)
	_box.disabled = not trouble.is_empty()
	Ui.tip(_box, "%s\n%s" % [Say.t("Host online"), (trouble if _box.disabled else Say.t("Friends anywhere can join you with a code. You get it as soon as the world is there."))])
	add_child(_box)
	# The same words and the same choice as in the window for hosting, before anybody can have learned anything.
	var more := Ui.vbox(4, [Ui.para(Say.known(OnlineWin.PRIVACY)), OnlineWin.hide_box("hide_ip_hosting")])
	more.visible = false
	add_child(more)
	_box.toggled.connect(func(on: bool) -> void:
		more.visible = on
		if on:
			_show_all(more))


func is_on() -> bool:
	return _box.button_pressed


## At the lower end of a window, what has just appeared would be out of sight.
func _show_all(more: Control) -> void:
	await get_tree().process_frame
	var p := get_parent()
	while p != null and not p is ScrollContainer:
		p = p.get_parent()
	if p != null and is_instance_valid(more):
		(p as ScrollContainer).ensure_control_visible(more)
