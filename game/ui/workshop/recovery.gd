class_name Recovery
extends RefCounted
## Copies of a map or scenario that is not saved yet, in case the program dies. They are written while somebody works, gone once the
## work is saved or given up, and offered when the workshop opens the next time.

const PATH := "user://recovery.cfg"
const KINDS: Array[String] = ["map", "scenario"]

## What this run of the program has written, by kind: the state of the work at that time. A copy that is not in here is from a run that
## did not end well.
static var _ours: Dictionary = {}


## Kinds of work that would be lost if the program ended now.
static func unsaved() -> Array[String]:
	return KINDS.filter(_is_unsaved)


static func _is_unsaved(kind: String) -> bool:
	if kind == "scenario":
		return not ScenarioEditor.saved
	return Workshop.has_map() and not bool(Workshop.map_state()["saved"])


## `the map "Two Rivers"`, of what lies on the desk.
static func called(kind: String) -> String:
	return _call(kind, str(ScenarioEditor.form.get("name", "")) if kind == "scenario" else str(Workshop.map_state()["name"]))


static func _call(kind: String, name: String) -> String:
	if kind == "scenario":
		return Say.t("Scenario \"{name}\"", {name = name}) if not name.is_empty() else Say.t("Scenario without a name")
	return Say.t("Map \"{name}\"", {name = name}) if not name.is_empty() else Say.t("Map without a name")


## Brings the copies up to date: writes down what is not saved, and forgets what is.
static func keep() -> void:
	for kind in KINDS:
		if not _is_unsaved(kind):
			if _ours.has(kind):
				drop(kind)
			continue
		var state: int = ScenarioEditor.form.hash() if kind == "scenario" else Workshop.revision()
		if _ours.get(kind) == state:
			continue
		var file := _read()
		file.set_value(kind, "name", called(kind))
		if kind == "scenario":
			file.set_value(kind, "id", ScenarioEditor.id)
			file.set_value(kind, "work", ScenarioEditor.form)
		else:
			var id: Variant = Workshop.map_state()["id"]
			file.set_value(kind, "id", "" if id == null else str(id))
			file.set_value(kind, "work", Workshop.map_text())
		if _write(file):
			_ours[kind] = state


## Saves everything that is not. Returns "" or what went wrong.
static func save_all() -> String:
	var trouble: PackedStringArray = []
	for kind in unsaved():
		var made: Dictionary = Workshop.save_scenario(ScenarioEditor.id, ScenarioEditor.form) if kind == "scenario" else Workshop.save_map()
		if not str(made.get("error", "")).is_empty():
			trouble.append(str(made["error"]))
		elif kind == "scenario":
			ScenarioEditor.id = str(made["id"])
			ScenarioEditor.saved = true
	keep()
	return "\n".join(trouble)


## Copies that an earlier run has left behind.
static func found() -> Array[String]:
	var file := _read()
	return KINDS.filter(func(kind: String) -> bool: return file.has_section_key(kind, "work") and not _ours.has(kind))


static func name_of(kind: String) -> String:
	return str(_read().get_value(kind, "name", _call(kind, "")))


## Lays a copy out again, as work that is not saved. Returns "" or what is wrong with it.
static func restore(kind: String) -> String:
	var file := _read()
	var id := str(file.get_value(kind, "id", ""))
	var work: Variant = file.get_value(kind, "work", null)
	if kind == "map":
		var trouble: String = Workshop.lay_out_text(str(work), id)
		if not trouble.is_empty():
			return trouble
	elif work is Dictionary:
		ScenarioEditor.lay_out(id, work as Dictionary)
		ScenarioEditor.saved = false
	else:
		return Say.t("The copy cannot be read.")
	keep()
	return ""


static func drop(kind: String) -> void:
	_ours.erase(kind)
	var file := _read()
	if not file.has_section(kind):
		return
	file.erase_section(kind)
	if file.get_sections().is_empty():
		DirAccess.remove_absolute(PATH)
	else:
		_write(file)


static func drop_all() -> void:
	for kind in KINDS:
		drop(kind)


static func _read() -> ConfigFile:
	var file := ConfigFile.new()
	if FileAccess.file_exists(PATH):
		file.load(PATH)
	return file


## In one go, so that dying in the middle of it leaves the copy before.
static func _write(file: ConfigFile) -> bool:
	return file.save(PATH + ".new") == OK and DirAccess.rename_absolute(PATH + ".new", PATH) == OK
