class_name LanguagePicker
extends GridContainer
## One button for each language, with the name it gives itself, so that everybody can read their own.

const PROJECT := "github.com/PNRxA/hearthmoor"


func _init() -> void:
	columns = 3 if Settings.num("text_size") < 1.4 else 2
	add_theme_constant_override("h_separation", 4)
	add_theme_constant_override("v_separation", 4)
	size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var all := Say.languages()
	_choice(Say.SYSTEM, Say.t("Same as this computer"), Say.t("Same as this computer\nIf the game does not speak its language yet, it speaks English."))
	for code: String in all:
		_choice(code, str(all[code]), "")


## The title over it. The globe is for whoever cannot read the word.
static func heading() -> Control:
	return Ui.hbox(8, [Ui.img(Ui.icon("language"), 32), Ui.label(Say.t("Language"), "Head")])


## What to know about the language in use, or null if there is nothing: most are a machine's work until somebody has read them.
static func remark() -> Control:
	if Say.checked():
		return null
	# translators: {address} is that of the project's page
	return Ui.para(Say.t("A machine has translated this language, and nobody who grew up with it has checked it yet. Corrections are very welcome: {address}", {address = PROJECT}))


func _choice(code: String, name: String, tip: String) -> void:
	var b := Ui.button(name, "", Settings.put.bind("language", code), "ToggleButton")
	b.toggle_mode = true
	b.set_meta("nav_id", "language " + code)
	b.set_pressed_no_signal(Settings.text("language") == code)
	b.pressed.connect(func() -> void:
		for c: Button in get_children():
			c.set_pressed_no_signal(c == b))
	b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	if not code.is_empty():
		b.language = code.replace("-", "_")
	if not tip.is_empty():
		Ui.tip(b, tip)
	add_child(b)
