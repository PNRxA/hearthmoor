class_name CreditsWin
extends Win


func _init() -> void:
	super(Say.t("Credits"), Vector2(560, 430))


func build() -> void:
	var v := Ui.vbox(4)
	var made := Say.t("Drawn and composed in code, one pixel and one note at a time.")
	if FileAccess.file_exists(Sound.STUDIO + "manifest.json"):
		made = Say.t("The art and some of the sound are made in code, one pixel and one note at a time. Most music and many sounds were generated with ElevenLabs. Those have a licence of their own and are not covered by the MIT licence.")
	for pair: Array in [
		["Hearthmoor", "Head"], [Say.t("A shared world that carries on while you are away."), "Muted"], ["", ""],
		[Say.t("Made with"), "Head"], [Say.t("Godot Engine, by its many contributors"), ""], ["godot-rust (gdext)", ""], [Say.t("Rust and Tokio"), ""], ["", ""],
		[Say.t("Typefaces"), "Head"], ["Jersey 10, Jersey 15, Jacquard 24", ""], [Say.t("by the Soft Type Project Authors"), ""],
		["Fusion Pixel", ""], [Say.t("by TakWolf"), ""],
		[Say.t("Used under the SIL Open Font License"), "Muted"], ["", ""],
		[Say.t("Art, music and sound"), "Head"], [made, "Muted"], ["", ""],
		[Say.t("Thank you for playing."), "Gold"],
	]:
		var l := Ui.para(str(pair[0]), str(pair[1]))
		l.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		v.add_child(l)
	body.add_child(Ui.scroll(v))
