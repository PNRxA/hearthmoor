class_name WorldRules
extends VBoxContainer
## The finer choices for a new world. Everything starts as the usual game.

const PROTECTION: Array[int] = [0, 5, 10, 15, 20, 30, 45, 60, 90, 120]

var _age := Segments.new()
var _mood := Segments.new()
var _raiders := Segments.new()
var _pace := Segments.new()
var _wild := Segments.new()
var _truce: Stepper
var _minutes := 15
var _note: Label


func _init() -> void:
	add_theme_constant_override("separation", 8)
	for d: Dictionary in Db.list("ages"):
		var tip := "%s\n%s" % [d["name"], Say.t("Everybody starts from nothing.") if str(d["id"]) == "hearth" else Say.t("Everybody starts with what it takes to get here, and a village to match.")]
		_wide(_age.add(str(d["id"]), "", "age/" + str(d["id"]), tip, "TightButton"))
	for d: Dictionary in Db.list("temperaments"):
		_wide(_mood.add(str(d["id"]), str(d["name"]), "", "%s\n%s" % [d["name"], d["desc"]], "SmallButton"))
	_wide(_raiders.add("none", Say.c("raiders", "None"), "", Say.t("None\nThe wilds are only wild."), "SmallButton"))
	for d: Dictionary in Db.list("raider_mights"):
		_wide(_raiders.add(str(d["id"]), str(d["name"]), "", "%s\n%s" % [d["name"], d["desc"]], "SmallButton"))
	for d: Dictionary in Db.list("paces"):
		_wide(_pace.add(str(d["id"]), str(d["name"]), "", "%s\n%s" % [d["name"], d["desc"]], "SmallButton"))
	for d: Dictionary in Db.list("wildnesses"):
		_wide(_wild.add(str(d["id"]), str(d["name"]), "", "%s\n%s" % [d["name"], d["desc"]], "SmallButton"))
	_truce = Stepper.new(76)
	_truce.stepped.connect(_set_truce)
	_note = Ui.para("")
	for s: Segments in [_age, _mood, _raiders, _pace, _wild]:
		s.picked.connect(func(_id: String) -> void: _describe(s))
	add_child(Form.row(Say.t("Start in"), _age, 58))
	add_child(Form.row(Say.t("Rivals"), _mood, 58))
	add_child(Form.row(Say.t("Raiders"), _raiders, 58))
	# translators: how fast a world goes
	add_child(Form.row(Say.t("Pace"), _pace, 58))
	add_child(Form.row(Say.t("Nature"), _wild, 58))
	var row := Form.row(Say.t("Truce"), _truce, 58)
	Ui.tip(row, Say.t("Truce\nHow long no realm and no raider may touch a newcomer."))
	add_child(row)
	add_child(_note)
	reset()


func reset() -> void:
	_age.select("hearth")
	_mood.select("mixed")
	_raiders.select("usual")
	_pace.select("normal")
	_wild.select("normal")
	_minutes = 15
	_set_truce(0)
	_note.text = Say.t("This is the usual game.")


static func _wide(b: Button) -> void:
	b.size_flags_horizontal = Control.SIZE_EXPAND_FILL


func _set_truce(dir: int) -> void:
	var at := clampi(PROTECTION.find(_minutes) + dir, 0, PROTECTION.size() - 1)
	_minutes = PROTECTION[at]
	_truce.set_text(Say.t("{n} min", {n = int(_minutes)}) if _minutes > 0 else Say.c("truce", "None"))
	_truce.minus.disabled = at == 0
	_truce.plus.disabled = at == PROTECTION.size() - 1


## Says in words what was just picked, for those who do not wait for tooltips.
func _describe(s: Segments) -> void:
	if s == _age:
		_note.text = Say.t("Everybody starts in this age: {age}.", {age = Db.label("ages", s.selected)})
	elif s == _raiders and s.selected == "none":
		_note.text = Say.t("The wilds are only wild.")
	else:
		var list := "temperaments" if s == _mood else ("raider_mights" if s == _raiders else ("wildnesses" if s == _wild else "paces"))
		_note.text = str(Db.entry(list, s.selected)["desc"])


## The part of `start_solo`'s options that is chosen here.
func opts() -> Dictionary:
	var raiders := _raiders.selected != "none"
	return {"start_age": _age.selected, "temperament": _mood.selected, "raiders": raiders,
		"raider_might": _raiders.selected if raiders else "usual", "pace": _pace.selected, "wildness": _wild.selected,
		"protection": _minutes}
