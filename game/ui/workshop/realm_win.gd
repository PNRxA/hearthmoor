class_name RealmWin
extends Win
## One of the other realms of a scenario.

var _realm: Dictionary
var _change: Callable
var _name: LineEdit


func _init(realm: Dictionary, change: Callable) -> void:
	super(Say.t("Another realm"), Vector2(640, 480))
	_realm = realm
	_change = change


func build() -> void:
	var v := Ui.vbox(8)
	_name = Form.line(str(_realm.get("name", "")), Say.t("Name of the realm"), 24)
	_name.text_changed.connect(func(t: String) -> void:
		_realm["name"] = t.strip_edges()
		_change.call())
	v.add_child(Form.row(Say.t("Name"), _name, Ui.em(170.0)))
	v.add_child(Form.row(Say.c("a nation with its culture", "People"), Vocab.option(Vocab.choices("culture"), str(_realm.get("culture", "aldermoor")), func(now: String) -> void:
		_realm["culture"] = now
		_change.call()), Ui.em(170.0)))
	v.add_child(Form.row(Say.t("Thinks of you"), NumberField.new(float(_realm.get("opinion", 0)), -100, 100, func(n: float) -> void:
		_realm["opinion"] = n
		_change.call()), Ui.em(170.0)))
	for c in ScenarioEditor.beginnings(_realm, _change):
		v.add_child(c)
	body.add_child(Ui.scroll(v))
	var ok := Ui.button(Say.t("Done"), "", close, "PrimaryButton")
	ok.set_meta("nav_after", true)
	ok.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	body.add_child(ok)


func first_focus() -> Control:
	return _name
