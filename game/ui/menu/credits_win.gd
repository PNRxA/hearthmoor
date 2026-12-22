class_name CreditsWin
extends Win


func _init() -> void:
	super("Credits", Vector2(560, 430))


func build() -> void:
	var v := Ui.vbox(4)
	var made := "Drawn and composed in code, one pixel and one note at a time."
	if FileAccess.file_exists(Sound.STUDIO + "manifest.json"):
		made = "The art and some of the sound are made in code, one pixel and one note at a time. Most music and many sounds were generated with ElevenLabs. Those have a licence of their own and are not covered by the MIT licence."
	for pair: Array in [
		["Hearthmoor", "Head"], ["A shared world that carries on while you are away.", "Muted"], ["", ""],
		["Made with", "Head"], ["Godot Engine, by its many contributors", ""], ["godot-rust (gdext)", ""], ["Rust and Tokio", ""], ["", ""],
		["Typefaces", "Head"], ["Jersey 10, Jersey 15 and Jacquard 24", ""], ["by the Soft Type Project Authors", ""],
		["Used under the SIL Open Font License", "Muted"], ["", ""],
		["Art, music and sound", "Head"], [made, "Muted"], ["", ""],
		["Thank you for playing.", "Gold"],
	]:
		var l := Ui.para(str(pair[0]), str(pair[1]))
		l.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		v.add_child(l)
	body.add_child(Ui.scroll(v))
