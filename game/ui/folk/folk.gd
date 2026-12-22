class_name Folk
extends RefCounted
## Small builders shared by everything about the people of a town.

static var _heads: Dictionary = {}

const TIES := {"partner": "Married to", "parent": "Child of", "child": "Parent of", "sibling": "Grew up with", "housemate": "Shares a roof with"}


static func own() -> Dictionary:
	return Game.folk()


## A framed face. `n` is the `face` of anybody in `Game.folk()` and its siblings.
static func portrait(n: int, px := 96.0) -> Control:
	return Life.portrait(100 + n, px)


## Only the head, for small pictures: one art pixel is one pixel.
static func head(n: int) -> Texture2D:
	var all := Ui.sprite("ui", "portrait/folk_%d" % n) as AtlasTexture
	if all == null:
		return null
	if not _heads.has(n):
		var t := AtlasTexture.new()
		t.atlas = all.atlas
		t.region = Rect2(all.region.position + Vector2(16, 10), Vector2(64, 64))
		_heads[n] = t
	return _heads[n]


## A face to click on. `person` needs `id`, `name`, `face` and `age`.
static func face(hud: Hud, person: Dictionary, tip: String) -> Button:
	var b := Ui.button("", "", func() -> void: show(hud, int(person["id"])), "SlotButton")
	b.icon = head(int(person["face"]))
	b.expand_icon = true
	b.custom_minimum_size = Vector2(38, 38)
	for state: String in ["normal", "hover", "pressed"]:
		b.add_theme_stylebox_override(state, ThemeBuilder._pad(Ui.panel("slot" if state == "normal" else "slot_hover"), 3, 3, 3, 3))
	b.accessibility_name = "%s, %d" % [person["name"], int(person["age"])]
	b.set_meta("nav_id", "person %d" % int(person["id"]))
	Ui.tip(b, tip)
	return b


## Brings up the card of somebody, and closes whatever window was in front of it.
static func show(hud: Hud, id: int) -> void:
	hud.close_panels()
	hud.view.select_person(id)


static func fame_line(list: Array) -> String:
	var parts: Array[String] = []
	for f: String in list:
		parts.append("[i fame/%s] %s" % [f, Ui.colored(Db.label("fame", f), Ui.GOLD)])
	return "\n".join(parts)


## What one title is about, and what it does for the realm.
static func fame_tip(id: String) -> String:
	var f := Db.entry("fame", id)
	var t := "%s\n%s" % [f["name"], Ui.colored(str(f["desc"]), Ui.MUTED)]
	for e: String in f["effects"]:
		t += "\n" + Ui.colored(e, Ui.GOOD)
	return t


static func bond_line(b: Dictionary) -> String:
	var both: Array = b["families"]
	var line := "[i feud] The %s and %s families are not speaking, over %s." if bool(b["feud"]) else "[i friends] The %s and %s families are close, thanks to %s."
	return line % [both[0], both[1], b["cause"]]
