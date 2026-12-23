class_name TaleWin
extends Win
## An expedition as it is told afterwards.

var _pages: Array
var _haul: String


func _init(quest: String, pages: Array, haul: String) -> void:
	_pages = pages
	_haul = haul
	super(Db.label("quests", quest), Vector2(680, 520))


func build() -> void:
	var v := Heroes.story(_pages)
	if _pages.is_empty():
		v.add_child(Ui.para("They turned back before anything happened.", ""))
	v.add_child(HSeparator.new())
	v.add_child(Ui.para("They brought home: %s" % _haul if not _haul.is_empty() else "They brought home nothing but the story.", "Amber"))
	body.add_child(Ui.scroll(v))
