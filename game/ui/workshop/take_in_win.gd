class_name TakeInWin
extends Win
## Files from other players: those lying in the folder for shared files or among the downloads, or any other.

var _workshop: WorkshopWin


func _init(workshop: WorkshopWin) -> void:
	super(Say.t("Take in a file"), Vector2(620, 420))
	_workshop = workshop


func build() -> void:
	body.add_child(Ui.para(Say.t("Maps, scenarios and mods that somebody shares are files ending in .hearthpack. These lie among your downloads or in the folder for shared files.")))
	var list := Ui.vbox(4)
	var offers: Array[Dictionary] = Workshop.offers()
	for o in offers:
		var b := Ui.button(str(o["name"]), "workshop/mod", _take.bind(str(o["path"])), "CardButton")
		b.alignment = HORIZONTAL_ALIGNMENT_LEFT
		b.clip_text = true
		b.add_theme_constant_override("icon_max_width", 16)
		b.accessibility_description = Say.t("Among your downloads") if str(o["place"]) == "downloads" else Say.t("In the folder for shared files")
		list.add_child(b)
	if offers.is_empty():
		list.add_child(Ui.para(Say.t("There is nothing there right now.")))
	body.add_child(Ui.scroll(list))
	if DisplayServer.has_feature(DisplayServer.FEATURE_NATIVE_DIALOG_FILE):
		var other := Ui.button(Say.t("Look elsewhere"), "search", _look)
		other.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
		body.add_child(other)
	else:
		body.add_child(Ui.para(Say.t("You can also drop a file onto the window of the game.")))


func _take(path: String) -> void:
	close()
	_workshop.take_in(path)


func _look() -> void:
	DisplayServer.file_dialog_show(Say.t("Take in a file"), "", "", false, DisplayServer.FILE_DIALOG_MODE_OPEN_FILE,
		PackedStringArray(["*.hearthpack;" + Say.t("Maps, scenarios and mods for Hearthmoor")]), func(ok: bool, paths: PackedStringArray, _filter: int) -> void:
			if ok and not paths.is_empty() and is_inside_tree():
				_take(paths[0]))
