extends SceneTree
## Prints the licence of Godot and of everything inside it, for scripts/export.sh.
## Run outside the game's project: godot --headless --script <this file> -- <file to append to>


func _initialize() -> void:
	var args := OS.get_cmdline_user_args()
	var out := FileAccess.open(args[0], FileAccess.READ_WRITE) if args.size() == 1 else null
	if out == null:
		printerr("godot.gd needs a file to append to")
		quit(1)
		return
	out.seek_end()
	var rule := "\n\n%s\n\n" % "=".repeat(80)
	out.store_string(rule + "Godot Engine\nSource: https://github.com/godotengine/godot\n\n")
	out.store_string(Engine.get_license_text().strip_edges())
	out.store_string(rule + "Godot Engine contains these components. The texts of their licences follow.\n")
	for part: Dictionary in Engine.get_copyright_info():
		out.store_string("\n%s\n" % part["name"])
		for piece: Dictionary in part["parts"]:
			for holder: String in piece["copyright"]:
				out.store_string("    Copyright (c) %s\n" % holder)
			out.store_string("    Licence: %s\n" % piece["license"])
	var texts := Engine.get_license_info()
	for id: String in texts:
		out.store_string("%s%s\n\n%s" % [rule, id, str(texts[id]).strip_edges()])
	out.store_string("\n")
	quit(0 if out.get_error() == OK else 1)
