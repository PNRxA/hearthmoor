class_name HappeningWin
extends Win
## Something that a scenario has in store: when it happens, what is said, and what it does.

var _h: Dictionary
var _change: Callable


func _init(happening: Dictionary, change: Callable) -> void:
	super(Say.t("An event"), Vector2(760, 560))
	_h = happening
	_change = change


func build() -> void:
	var v := Ui.vbox(8)
	v.add_child(Ui.vbox(-2, [Ui.label(Say.t("When"), "Head"), Ui.para(Say.t("It happens as soon as all of this is true."))]))
	v.add_child(VocabList.new(Vocab.TRIGGERS, ScenarioEditor._sub(_h, "when"), _change))
	v.add_child(Ui.vbox(-2, [Ui.label(Say.t("What is said"), "Head"), Ui.para(Say.t("It can also happen without a word."))]))
	var text := LongText.new(Say.t("What is said"), str(_h.get("text", "")), 700)
	text.edited.connect(func(t: String) -> void:
		if t.is_empty():
			_h.erase("text")
		else:
			_h["text"] = t
		_change.call())
	v.add_child(text)
	var bad := Form.check(Say.t("It is bad news"), bool(_h.get("bad_news", false)))
	bad.toggled.connect(func(on: bool) -> void:
		if on:
			_h["bad_news"] = true
		else:
			_h.erase("bad_news")
		_change.call())
	v.add_child(bad)
	v.add_child(Ui.label(Say.t("Then"), "Head"))
	v.add_child(VocabList.new(Vocab.OUTCOMES, ScenarioEditor._sub(_h, "then"), _change))
	v.add_child(Ui.vbox(-2, [Ui.label(Say.t("Again"), "Head"), Ui.para(Say.t("Minutes until it can happen again, or 0 if it happens only once."))]))
	var again := NumberField.new(float(_h.get("again_minutes", 0)), 0, 240, func(n: float) -> void:
		if n > 0.0:
			_h["again_minutes"] = n
		else:
			_h.erase("again_minutes")
		_change.call())
	again.accessibility_name = Say.t("Minutes until it can happen again")
	v.add_child(again)
	body.add_child(Ui.scroll(v))
	var ok := Ui.button(Say.t("Done"), "", close, "PrimaryButton")
	ok.set_meta("nav_after", true)
	ok.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	body.add_child(ok)
