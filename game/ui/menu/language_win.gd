class_name LanguageWin
extends Win
## Only the choice of a language, for whoever cannot find their way through the settings yet.


func _init() -> void:
	super(Say.t("Language"), Vector2(560, 400))


func build() -> void:
	body.add_child(LanguagePicker.heading())
	var remark := LanguagePicker.remark()
	if remark != null:
		body.add_child(remark)
	body.add_child(Ui.scroll(LanguagePicker.new()))
	Settings.changed.connect(_on_setting)


func _on_setting(key: String) -> void:
	if key != "language":
		return
	Settings.changed.disconnect(_on_setting)
	Pad.nav.keep()
	set_title(Say.t("Language"))
	for c in body.get_children():
		body.remove_child(c)
		c.queue_free()
	build()
