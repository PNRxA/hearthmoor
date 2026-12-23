class_name TaleWin
extends Win
## An expedition as it is told afterwards.

var _pages: Array
var _haul: String
## Nobody came back from it.
var _lost: bool


func _init(quest: String, pages: Array, haul: String, lost := false) -> void:
	_pages = pages
	_haul = haul
	_lost = lost
	super(Db.label("quests", quest), Vector2(680, 520))


func build() -> void:
	var v := Heroes.story(_pages)
	if _pages.is_empty():
		v.add_child(Ui.para(Say.t("They turned back before anything happened."), ""))
	v.add_child(HSeparator.new())
	if _lost:
		v.add_child(Ui.para(Say.t("Nobody came home from this expedition."), "Bad"))
	else:
		v.add_child(Ui.para(Say.t("They brought home: {things}", {things = _haul}) if not _haul.is_empty() else Say.t("They brought home nothing but the story."), "Amber"))
	body.add_child(Ui.scroll(v))
